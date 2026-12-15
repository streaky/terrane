//! Stage source operands in evaluation order, adapting them to the selected native ABI.
use terrane_ir_interop::public_bindings::ExpressionMacro;

use super::InvocationSite;
use crate::{
    lowering::{
        emitter::native_arguments::{
            NativeArgumentContext, NativeArgumentLifetime, NativeArgumentMode,
        },
        prelude::*,
    },
    rust_interop::projection::{
        ChainRole, NativeDispatch, NativeInvocation, ProjectedField, ProjectedParameter, Receiver,
        native_binding::OperandStorage,
    },
    semantics::ProjectedCallSpecialization,
};
pub(super) struct OperandAbi<'a> {
    pub(super) native_slots: Option<&'a [usize]>,
    pub(super) projected_function: Option<&'a NativeInvocation>,
    pub(super) projected_parameters: Option<&'a [ProjectedParameter]>,
    pub(super) specialization: Option<&'a ProjectedCallSpecialization>,
    pub(super) contract: Option<&'a FunctionContract>,
    pub(super) struct_fields: Option<&'a [ProjectedField]>,
    pub(super) native_struct_view: Option<bool>,
    pub(super) projected_interface_dispatch: bool,
}
pub(super) struct PreparedInputs {
    pub(super) values: Vec<String>,
    pub(super) shared_argument_setup: String,
    pub(super) native_field_values: Option<Vec<Option<String>>>,
    pub(super) native_field_converted: Vec<bool>,
    pub(super) shared_async_receiver: Option<String>,
    pub(super) guarded_method_receiver: Option<(String, String)>,
    pub(super) native_owned_argument_future: bool,
}
impl Emitter<'_> {
    fn native_macro_expression(
        &mut self,
        node: &SyntaxNode,
        parameter: &ProjectedParameter,
        nested: Option<&crate::semantics::NestedMacroInputs>,
    ) -> String {
        use crate::rust_interop::projection::ProjectedType;
        let mut node = node;
        while node.kind == SyntaxKind::GroupExpression && node.children.len() == 1 {
            node = &node.children[0];
        }
        if node.kind == SyntaxKind::CallExpression
            && let [_, arguments] = node.children.as_slice()
            && let Some(crate::semantics::CheckedNativeCall::Macro(path)) =
                self.unit.checked_native_call_at(node.span)
        {
            let parameters = &nested.expect("checked nested macro inputs")
                [&(node.span.file, node.span.start, node.span.end)];
            let values = arguments
                .children
                .iter()
                .zip(parameters)
                .map(|(argument, parameter)| {
                    self.native_macro_expression(
                        argument.children.last().unwrap_or(argument),
                        parameter,
                        nested,
                    )
                })
                .collect::<Vec<_>>();
            return ExpressionMacro.invoke(path, &values).to_string();
        }
        if matches!(&parameter.ty, ProjectedType::Generic(name) if name == "__MacroTokens") {
            return self.expression(node);
        }
        if node.kind == SyntaxKind::Literal {
            let token = native_macro_literal(self.text(node));
            return match parameter.ty {
                ProjectedType::Int => format!("{token}_i64"),
                ProjectedType::Float => format!("{token}_f64"),
                _ => token,
            };
        }
        if parameter.borrowed {
            let operand = node
                .children
                .last()
                .filter(|_| node.kind == SyntaxKind::UnaryExpression)
                .unwrap_or(node);
            if let Some(value) =
                self.narrowed_storage_name(operand, false, parameter.mutable_borrow)
            {
                return value;
            }
            let value = self.native_receiver_expression(operand, parameter.mutable_borrow);
            return ExpressionMacro
                .borrowed_operand(format_args!("({value})"), parameter.mutable_borrow);
        }
        let value = self.expression(node);
        projected_argument_expression(&value, &parameter.ty, self.package)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "keep operand evaluation, slot assignment and guard scope in the same ordered pass"
    )]
    pub(super) fn prepare_invocation_inputs(
        &mut self,
        site: &InvocationSite<'_>,
        abi: &OperandAbi<'_>,
        argument_values: Vec<&SyntaxNode>,
        argument_first: bool,
        is_macro: bool,
        region_producer: bool,
    ) -> PreparedInputs {
        let InvocationSite {
            node,
            callee,
            arguments,
            ..
        } = *site;
        let OperandAbi {
            native_slots,
            projected_function,
            projected_parameters,
            specialization,
            contract,
            struct_fields,
            native_struct_view,
            projected_interface_dispatch,
        } = *abi;
        let projected_chain_role = projected_function.and_then(|f| f.chain_role);
        let direct_native_arguments = !projected_interface_dispatch
            && (specialization.is_some_and(|specialization| specialization.direct_projected_call)
                || projected_chain_role.is_some()
                || callee.kind == SyntaxKind::MemberExpression
                || native_struct_view == Some(false));
        let projected_chain_root = projected_chain_role == Some(ChainRole::Root);
        let native_struct_construction = struct_fields.is_some();
        let shared_async_method = contract.as_ref().is_some_and(|contract| {
            projected_function.is_none()
                && contract.owner.is_some()
                && !contract.is_static
                && contract.is_async
                && matches!(
                    contract.written_invocation_mode,
                    InvocationMode::Shared | InvocationMode::Mutable
                )
        }) && matches!(callee.children.as_slice(), [receiver, _] if self.receiver_needs_live_guard(receiver));
        let shared_async_receiver = if shared_async_method
            && let [receiver, _] = callee.children.as_slice()
        {
            if self.shared_async_receiver && self.text(receiver) == "this" {
                Some(
                    "let __terrane_shared_call_handle = __terrane_shared_handle.clone(); "
                        .to_owned(),
                )
            } else if let Some(storage) = self.static_storage_name(receiver) {
                Some(format!("let __terrane_shared_call_handle = {storage}; "))
            } else {
                match self.value_type(receiver) {
                    Some(ValueType::SharedReference(_)) => Some(format!(
                        "let __terrane_shared_call_handle = ({}).clone(); ",
                        self.expression(receiver)
                    )),
                    Some(ValueType::Reference(_))
                        if self.reference_uses_shared_storage(receiver) =>
                    {
                        Some(format!(
                            "let __terrane_shared_call_handle = ({}).upgrade().expect(\"reference expired\"); ",
                            self.expression(receiver)
                        ))
                    }
                    _ if self.reference_backed_name(receiver).is_some() => Some(format!(
                        "let __terrane_shared_call_handle = {}.clone(); ",
                        self.raw_storage_name(receiver)
                    )),
                    _ => None,
                }
            }
        } else {
            None
        };

        let guarded_method_receiver = if contract.as_ref().is_some_and(|contract| {
            contract.owner.is_some()
                && !contract.is_static
                && !contract.is_async
                && matches!(
                    contract.written_invocation_mode,
                    InvocationMode::Shared | InvocationMode::Mutable
                )
        }) && let [receiver, _] = callee.children.as_slice()
            && self.receiver_needs_live_guard(receiver)
        {
            if let Some(function) = projected_function
                && (region_producer || function.result.needs_borrowed_leaf_conversion())
            {
                Some(self.projected_receiver_guard(
                    receiver,
                    function.receiver == Some(Receiver::MutableBorrow),
                ))
            } else if projected_function.is_none() {
                let staged = self.stage_receiver(
                    receiver,
                    contract.is_some_and(|contract| {
                        contract.written_invocation_mode == InvocationMode::Mutable
                    }),
                );
                Some((staged.setup, staged.place))
            } else {
                Some(self.live_receiver_parts(receiver))
            }
        } else {
            None
        };
        let mut shared_argument_setup = String::new();
        let mut shared_argument_index = 0;
        let prior_read_guards = self.borrowed_receiver_overrides.len();
        let native_async = projected_function.is_some_and(NativeInvocation::is_async);
        let retained_native_loans = native_async
            || projected_function.is_some_and(|function| function.chain_role.is_some());
        let escaping_native_future = native_async && self.direct_await_operand != Some(node.span);
        let native_owned_argument_future = escaping_native_future
            || (native_async
                && arguments.children.iter().any(|argument| {
                    self.receiver_needs_live_guard(argument.children.last().unwrap_or(argument))
                }));
        if !is_macro
            && (!projected_interface_dispatch
                || contract.as_ref().is_some_and(|contract| {
                    contract.parameters.iter().enumerate().all(|(index, _)| {
                        self.interface_borrowed_parameter(contract, index).is_some()
                    })
                }))
            && guarded_method_receiver.is_none()
            && !retained_native_loans
            && projected_parameters.as_ref().is_some_and(|parameters| {
                parameters.iter().all(|parameter| {
                    matches!(
                        parameter.native_operand_storage(true),
                        OperandStorage::SharedStorage { .. }
                    )
                })
            })
        {
            self.prepare_read_guards(
                arguments
                    .children
                    .iter()
                    .map(|argument| argument.children.last().unwrap_or(argument)),
                &mut shared_argument_setup,
            );
        }
        let mut native_field_values = None;
        let mut native_field_converted = Vec::new();
        // Choose the ABI before emitting operands. Contract/callable paths must
        // not first emit a discarded, destination-free copy of every subtree.
        let mut values;
        if let Some(contract) = contract {
            // Assign slots only after evaluating each supplied value, including
            // its destination conversion. Plain positional calls already have
            // this order; a permutation or an omitted earlier default does not.
            let reorder = native_slots.map_or_else(
                || !is_macro && arguments.children.iter().enumerate().any(|(position, argument)| {
                    matches!(argument.children.as_slice(), [name, .., _]
                        if name.kind == SyntaxKind::Name
                            && contract.parameters.get(position).is_none_or(|parameter| parameter.name != self.text(name)))
                }),
                |slots| !slots.is_empty(),
            );
            let staged_source_receiver = projected_function.is_none()
                && contract.owner.is_some()
                && !contract.is_static
                && callee.kind == SyntaxKind::MemberExpression
                && contract.written_invocation_mode != InvocationMode::Consuming;
            let stage_explicit = reorder
                || staged_source_receiver
                || guarded_method_receiver.is_some()
                || shared_async_method
                || projected_function.is_some_and(|function| {
                    function.dispatch == NativeDispatch::ScopedAwait
                        || (!native_owned_argument_future
                            && self.package.profile.panic != crate::package::PanicProfile::Abort
                            && !function.immediate())
                });
            let mut ordered = vec![None; contract.parameters.len()];
            if native_struct_construction {
                native_field_converted.resize(contract.parameters.len(), false);
            }
            let mut variadic_values = Vec::new();
            let variadic_index = contract
                .parameters
                .iter()
                .position(|parameter| parameter.variadic);
            for (position, argument) in arguments.children.iter().enumerate() {
                let index = if let Some(slots) = native_slots {
                    slots.get(position).copied().unwrap_or(position)
                } else if let [name, .., _] = argument.children.as_slice()
                    && name.kind == SyntaxKind::Name
                {
                    contract
                        .parameters
                        .iter()
                        .position(|parameter| parameter.name == self.text(name))
                        .or_else(|| {
                            struct_fields?
                                .iter()
                                .position(|field| field.name == self.text(name))
                        })
                        .expect("validated named argument")
                } else {
                    variadic_index.map_or(position, |variadic| position.min(variadic))
                };
                let value = argument.children.last().unwrap_or(argument);
                let parameter = &contract.parameters[index];
                if self.borrows_text_parameter(contract, index) {
                    let expression = if let Some(literal) = self.borrowed_string_literal(value) {
                        literal
                    } else if self.read_borrow_is_stable_in(value, node) {
                        let (setup, reference) = self.operand_reference_parts(value, false);
                        shared_argument_setup.push_str(&setup);
                        format!("AsRef::<str>::as_ref({reference})")
                    } else {
                        let expression =
                            self.expression_as(value, ValueType::Scalar(ScalarType::String));
                        let stem =
                            if crate::semantics::interpolatable::borrows_key(self.unit, contract) {
                                "interpolation_key"
                            } else {
                                "borrowed_text"
                            };
                        let name = self.fresh_read_binding_name(stem);
                        write!(shared_argument_setup, "let {name} = {expression}; ").unwrap();
                        format!("AsRef::<str>::as_ref(&{name})")
                    };
                    ordered[index] = Some(expression);
                    continue;
                }
                let projected_parameter =
                    projected_parameters.and_then(|parameters| parameters.get(index));
                let borrowed_facade_parameter = projected_interface_dispatch
                    && self.interface_borrowed_parameter(contract, index).is_some();
                let borrowed_input_abi = !projected_interface_dispatch || borrowed_facade_parameter;
                let specialized_parameter = specialization
                    .and_then(|specialization| specialization.value_parameters.get(index))
                    .and_then(Option::as_ref);
                let fallback_parameter = if specialized_parameter.is_none() {
                    parameter.element_value_type()
                } else {
                    None
                };
                let lowered = self.lower_native_argument(
                    &NativeArgumentContext {
                        contract,
                        parameter_index: index,
                        operand: value,
                        arguments,
                        projected: projected_parameter,
                        semantic_type: specialized_parameter.or(fallback_parameter.as_ref()),
                        substitutions: specialization
                            .map(|specialization| &specialization.substitutions),
                        borrowed_input_abi,
                        direct_native_arguments,
                        guarded_receiver: guarded_method_receiver.is_some(),
                        lifetime: if escaping_native_future {
                            NativeArgumentLifetime::OwnedFuture
                        } else if retained_native_loans {
                            NativeArgumentLifetime::RetainedBorrow
                        } else {
                            NativeArgumentLifetime::Invocation
                        },
                    },
                    &mut shared_argument_setup,
                    &mut shared_argument_index,
                );
                if matches!(lowered.mode, NativeArgumentMode::NativeCallback) {
                    ordered[index] = Some(lowered.expression);
                    continue;
                }
                let borrowed_expression = lowered.mode.borrows_input();
                let snapshot_expression = lowered.mode.owns_lender();
                let has_invocation_callback = lowered.has_invocation_callback;
                let stage_native_input = !borrowed_expression
                    && !has_invocation_callback
                    && guarded_method_receiver.is_none()
                    && !shared_async_method
                    && !self.unclosed_native_graph(value)
                    && !matches!(
                        self.value_type(value),
                        Some(ValueType::InvocationScopedNative {
                            expression_scoped: true,
                            ..
                        })
                    )
                    && (native_struct_construction
                        || projected_function.is_some_and(|function| {
                            function.immediate() && function.chain_role.is_none()
                        }));
                let expression = if stage_native_input {
                    // Source completion/await belongs to the caller, not the
                    // native conversion Result closure or panic catcher.
                    let source = format!("__terrane_conversion_input_{index}");
                    writeln!(
                        shared_argument_setup,
                        "let {source} = {};",
                        lowered.expression
                    )
                    .expect("writing cannot fail");
                    source
                } else {
                    lowered.expression
                };
                let expression = if borrowed_expression
                    && projected_parameter
                        .is_some_and(ProjectedParameter::preserves_borrowed_storage)
                {
                    expression
                } else if let Some(projected) = projected_parameter.filter(|parameter| {
                    !has_invocation_callback
                        && direct_native_arguments
                        && !matches!(
                            parameter.ty,
                            crate::rust_interop::projection::ProjectedType::InvocationScoped { .. }
                        )
                        && (parameter.generic_parameter.is_none()
                            || matches!(
                                parameter.ty,
                                crate::rust_interop::projection::ProjectedType::Callback { .. }
                            ))
                }) {
                    if native_struct_construction {
                        native_field_converted[index] = true;
                    }
                    // Give an optional source carrier its declared ABI before
                    // mapping its payload into native storage. This also types
                    // an absent carrier without depending on closure inference.
                    let expression = if native_struct_construction
                        && let Some(source_type @ ValueType::Optional(_)) =
                            specialized_parameter.or(fallback_parameter.as_ref())
                    {
                        format!(
                            "{{ let __terrane_field_argument: {} = {expression}; __terrane_field_argument }}",
                            rust_value_type(self.package, source_type.clone())
                        )
                    } else {
                        expression
                    };
                    if let Some(crate::rust_interop::projection::ProjectedType::InvocationScoped {
                        name: expected,
                        ..
                    }) = projected.ty.compatible_vector_item()
                        && let Some(ValueType::List(actual)) = self.value_type(value)
                        && let ValueType::InvocationScopedNative { family, .. } =
                            actual.value_type_ref()
                        && expected != &family.name
                    {
                        format!(
                            "{expression}.into_unique_vec().into_iter().map(Into::into).collect::<Vec<_>>()"
                        )
                    } else if projected.ty.compatible_vector_item().is_some() {
                        projected_argument_expression(&expression, &projected.ty, self.package)
                    } else {
                        // A staged source already has a lexical slot. Complete
                        // fallible ABI adaptation there too, before staging
                        // the next operand, not inside the eventual call.
                        let before_next = stage_native_input
                            && arguments.children.len() > 1
                            && !projected.ty.has_identity_representation();
                        if before_next
                            || (projected_function.is_some_and(|function| {
                                function.immediate() && function.fallible()
                            }) && guarded_method_receiver.is_none()
                                && !shared_async_method
                                && matches!(
                                    projected.ty,
                                    crate::rust_interop::projection::ProjectedType::RustInt(_)
                                ))
                        {
                            let converted = projected_argument_expression(
                                &expression,
                                &projected.ty,
                                self.package,
                            );
                            let fallible = self.fallible(format!(
                                "(|| -> Result<_, crate::TerraneForeignError> {{ Ok({converted}) }})()"
                            ), value);
                            let name = format!("__terrane_checked_native_input_{index}");
                            writeln!(shared_argument_setup, "let {name} = {fallible};")
                                .expect("writing cannot fail");
                            name
                        } else if (projected_function.is_some_and(|function| !function.immediate())
                            || guarded_method_receiver.is_some()
                            || shared_async_method)
                            && !projected.ty.has_identity_representation()
                        {
                            // Convert owned inputs before constructing a borrowing
                            // future or acquiring a checked shared receiver guard.
                            let source = format!("__terrane_source_input_{index}");
                            writeln!(shared_argument_setup, "let {source} = {expression};")
                                .expect("writing cannot fail");
                            let converted =
                                projected_argument_expression(&source, &projected.ty, self.package);
                            let converted = format!(
                                "(|| -> Result<_, crate::TerraneForeignError> {{ Ok({converted}) }})()"
                            );
                            self.fallible(converted, value)
                        } else {
                            projected_argument_expression(&expression, &projected.ty, self.package)
                        }
                    }
                } else {
                    expression
                };
                let expression = if let Some(parameter) = projected_parameter.filter(|parameter| {
                    parameter.borrowed
                        && !parameter.mutable_borrow
                        && !borrowed_expression
                        && !projected_interface_dispatch
                        && (specialization
                            .is_some_and(|specialization| specialization.direct_projected_call)
                            || projected_chain_root
                            || callee.kind == SyntaxKind::MemberExpression
                            || matches!(
                                parameter.ty,
                                crate::rust_interop::projection::ProjectedType::Foreign { .. }
                            ))
                }) {
                    match &parameter.ty {
                        crate::rust_interop::projection::ProjectedType::String
                            if parameter.generic_parameter.is_some() =>
                        {
                            format!("({expression}).as_str()")
                        }
                        crate::rust_interop::projection::ProjectedType::Bytes
                            if parameter.generic_parameter.is_some() =>
                        {
                            format!("({expression}).as_slice()")
                        }
                        crate::rust_interop::projection::ProjectedType::Foreign { .. } => self
                            .staged_native_argument_reference(
                                value,
                                false,
                                &mut shared_argument_setup,
                                &mut shared_argument_index,
                            ),
                        _ => format!("&{expression}"),
                    }
                } else {
                    expression
                };
                let expression = if !snapshot_expression
                    && (native_owned_argument_future
                        || !stage_native_input
                            && (stage_explicit
                                || projected_parameter.is_some_and(|parameter| {
                                    parameter.mutable_borrow && parameter.borrows_sequence()
                                }))) {
                    let stem = if native_owned_argument_future {
                        "native_future_argument"
                    } else {
                        "shared_argument"
                    };
                    let name = format!("__terrane_{stem}_{shared_argument_index}");
                    shared_argument_index += 1;
                    write!(shared_argument_setup, "let {name} = {expression}; ").unwrap();
                    name
                } else {
                    expression
                };
                if parameter.variadic {
                    variadic_values.push(expression);
                } else {
                    ordered[index] = Some(expression);
                }
            }
            if let Some(index) = variadic_index {
                ordered[index] = Some(format!(
                    "terrane_collection_support::List::new(vec![{}])",
                    variadic_values.join(", ")
                ));
            }
            self.append_defaults(contract, &mut ordered);
            if guarded_method_receiver.is_some()
                || shared_async_method
                || staged_source_receiver && contract.is_async
            {
                for expression in ordered.iter_mut().flatten() {
                    let name = format!("__terrane_shared_argument_{shared_argument_index}");
                    shared_argument_index += 1;
                    write!(shared_argument_setup, "let {name} = {expression}; ").unwrap();
                    *expression = name;
                }
            }
            if native_struct_construction {
                native_field_values = Some(ordered);
                values = Vec::new();
            } else {
                values = ordered.into_iter().flatten().collect();
            }
        } else if !is_macro
            && let Some(
                ValueType::Function(parameters, _, _)
                | ValueType::AsyncFunction(parameters, _, _, _),
            ) = self.value_type(callee)
        {
            let variadic = parameters
                .last()
                .filter(|parameter| parameter.is_variadic());
            let fixed = parameters.len() - usize::from(variadic.is_some());
            values = arguments
                .children
                .iter()
                .take(fixed)
                .zip(&parameters)
                .map(|(argument, parameter)| {
                    let value = argument.children.last().unwrap_or(argument);
                    let mutable_native_reference = parameter.requires_mutable_reference();
                    if mutable_native_reference {
                        let receiver = if value.kind == SyntaxKind::UnaryExpression
                            && self.unary_operator(value).as_deref() == Some("mutable ref")
                        {
                            value.children.last().unwrap_or(value)
                        } else {
                            value
                        };
                        let native = self.native_receiver_expression(receiver, true);
                        format!("&mut {native}")
                    } else {
                        self.expression_as(value, parameter.value_type())
                    }
                })
                .collect();
            if let Some(parameter) = variadic {
                let tail = arguments
                    .children
                    .iter()
                    .skip(fixed)
                    .map(|argument| {
                        self.expression_as(
                            argument.children.last().unwrap_or(argument),
                            parameter.value_type(),
                        )
                    })
                    .collect::<Vec<_>>();
                values.push(format!(
                    "terrane_collection_support::List::new(vec![{}])",
                    tail.join(", ")
                ));
            }
        } else if is_macro {
            let checked = specialization.expect("checked native macro inputs");
            values = argument_values
                .into_iter()
                .zip(&checked.projected_parameters)
                .map(|(value, parameter)| {
                    self.native_macro_expression(
                        value,
                        parameter,
                        checked.nested_macro_inputs.as_deref(),
                    )
                })
                .collect::<Vec<_>>();
        } else {
            values = argument_values
                .into_iter()
                .map(|value| self.expression(value))
                .collect::<Vec<_>>();
        }
        self.borrowed_receiver_overrides.truncate(prior_read_guards);
        if argument_first && !is_macro {
            for value in &mut values {
                let name = self.fresh_read_binding_name("interpolation_argument");
                write!(shared_argument_setup, "let {name} = {value}; ").unwrap();
                *value = name;
            }
        }
        PreparedInputs {
            values,
            shared_argument_setup,
            native_field_values,
            native_field_converted,
            shared_async_receiver,
            guarded_method_receiver,
            native_owned_argument_future,
        }
    }
}
