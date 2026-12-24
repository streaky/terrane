//! Stage source operands in evaluation order, adapting them to the selected native ABI.
use terrane_ir_interop::public_bindings::ExpressionMacro;

use super::InvocationSite;
use crate::{
    checked_program::expr::CheckedCall,
    lowering::{emitter::native_arguments::NativeArgumentLifetime, prelude::*},
    rust_interop::projection::{
        ChainRole, NativeDispatch, NativeInvocation, ProjectedParameter, ProjectedType, Receiver,
        native_binding::{InputConversion, OperandStorage},
        native_nominals::{RecordBinding, RecordStorage},
    },
};

pub(super) struct PreparedInputs {
    pub(super) values: Vec<String>,
    pub(super) shared_argument_setup: String,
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
        let value = self.owned_native_argument(node);
        projected_argument_expression(&value, &parameter.ty, self.package, self.registry)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "keep operand evaluation, slot assignment and guard scope in the same ordered pass"
    )]
    pub(super) fn prepare_invocation_inputs(
        &mut self,
        site: &InvocationSite<'_>,
        checked: CheckedCall<'_, '_>,
        record: Option<RecordBinding<'_>>,
        argument_values: Vec<&SyntaxNode>,
        argument_first: bool,
        projected_interface_dispatch: bool,
    ) -> PreparedInputs {
        let InvocationSite {
            node,
            callee,
            arguments,
            ..
        } = *site;
        let contract = checked.contract();
        let specialization = checked.specialization;
        let projected_function = checked.native.and_then(|native| native.invocation());
        let projected_parameters = projected_function.map(|function| {
            specialization.map_or(function.parameters.as_slice(), |s| {
                s.projected_parameters.as_slice()
            })
        });
        let is_macro = matches!(
            checked.native,
            Some(crate::semantics::CheckedNativeCall::Macro(_))
        );
        let projected_chain_role = projected_function.and_then(|f| f.chain_role);
        let direct_native_arguments = !projected_interface_dispatch
            && (specialization.is_some_and(|specialization| specialization.direct_projected_call)
                || projected_chain_role.is_some()
                || callee.kind == SyntaxKind::MemberExpression);
        let projected_chain_root = projected_chain_role == Some(ChainRole::Root);
        let shared_async_method = contract.is_some_and(|contract| {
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
            } else if let Some(access) = self.unit.static_access(receiver) {
                let storage = self.selected_storage(access);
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

        let guarded_method_receiver = if contract.is_some_and(|contract| {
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
                && (self.native_producer(node.span)
                    || function.result.needs_borrowed_leaf_conversion())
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
        let retained_native_loans = native_async || projected_chain_role.is_some();
        let escaping_native_future = native_async && self.direct_await_setup(node.span).is_none();
        let lifetime = if escaping_native_future {
            NativeArgumentLifetime::OwnedFuture
        } else if retained_native_loans {
            NativeArgumentLifetime::RetainedBorrow
        } else {
            NativeArgumentLifetime::Invocation
        };
        let native_owned_argument_future = escaping_native_future
            || (native_async
                && arguments.children.iter().any(|argument| {
                    self.receiver_needs_live_guard(argument.children.last().unwrap_or(argument))
                }));
        let borrowed_abi = |index| {
            !projected_interface_dispatch
                || contract.is_some_and(|c| c.projected_provided)
                    && projected_function
                        .and_then(|f| f.provided_loan(index))
                        .is_some()
        };
        if !is_macro
            && guarded_method_receiver.is_none()
            && !retained_native_loans
            && projected_parameters.is_some_and(|parameters| {
                parameters.iter().enumerate().all(|(index, parameter)| {
                    matches!(
                        parameter.native_operand_storage(borrowed_abi(index)),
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
        // Choose the ABI before emitting operands. Contract/callable paths must
        // not first emit a discarded, destination-free copy of every subtree.
        let mut values: Vec<String>;
        if let Some(contract) = contract {
            // Assign slots only after evaluating each supplied value, including
            // its destination conversion. Plain positional calls already have
            // this order; a permutation or an omitted earlier default does not.
            let staged_source_receiver = projected_function.is_none()
                && contract.owner.is_some()
                && !contract.is_static
                && callee.kind == SyntaxKind::MemberExpression
                && contract.written_invocation_mode != InvocationMode::Consuming;
            let stage_explicit = !checked.slots.is_empty()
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
            let mut variadic_values = Vec::new();
            let variadic_index = contract
                .parameters
                .iter()
                .position(|parameter| parameter.variadic);
            let direct_fields = record.filter(|r| r.storage != RecordStorage::BorrowedView);
            let stage_inputs = record.is_some()
                && (!checked.slots.is_empty() || arguments.children.len() > 1)
                || projected_function
                    .is_some_and(|function| function.immediate() && function.chain_role.is_none());
            for (position, value) in argument_values.into_iter().enumerate() {
                let index =
                    checked.slots.get(position).copied().unwrap_or_else(|| {
                        variadic_index.map_or(position, |tail| position.min(tail))
                    });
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
                let destination = specialization
                    .and_then(|s| s.value_parameters.get(index)?.as_ref())
                    .or_else(|| parameter.element_value_type_ref());
                let borrowed_abi = borrowed_abi(index);
                let storage = if parameter.requires_mutable_reference() {
                    OperandStorage::MutableLoan
                } else {
                    projected_parameter.map_or(OperandStorage::SourceValue, |p| {
                        p.native_operand_storage(borrowed_abi)
                    })
                };
                let borrowed_expression = matches!(
                    storage,
                    OperandStorage::MutableLoan
                        | OperandStorage::SharedLoan
                        | OperandStorage::SharedStorage { .. }
                );
                let field = direct_fields.map(|r| &r.fields[index].ty);
                let projected = if let Some(field) = field {
                    Some(projected_parameter.map_or(field, |p| &p.ty))
                } else {
                    projected_parameter
                        .filter(|p| {
                            direct_native_arguments
                                && !(borrowed_expression && p.preserves_borrowed_storage())
                                && (p.generic_parameter.is_none()
                                    || matches!(p.ty, ProjectedType::Callback { .. }))
                        })
                        .map(|p| &p.ty)
                };
                if let Some(ty @ ProjectedType::Callback { .. }) = projected
                    && let Some(callback) = self.native_callback_argument(
                        value,
                        ty,
                        specialization.map(|s| &s.substitutions),
                    )
                {
                    ordered[index] = Some(callback);
                    continue;
                }
                // Keep the callback conversion and its source-order staging.
                // Only the adapter's capture changes: lend a stable lexical
                // binding rather than moving its callable storage into Rust.
                let storage = if specialization.is_some_and(|plan| plan.lends_callback(index))
                    && crate::semantics::ungrouped_expression(value).kind == SyntaxKind::Name
                    && self.read_borrow_is_stable_in(value, node)
                {
                    OperandStorage::SharedLoan
                } else {
                    storage
                };
                let vector_item = projected_parameter
                    .filter(|p| borrowed_abi && p.borrowed)
                    .and_then(|p| p.ty.compatible_vector_item());
                let native_vector = vector_item.is_some()
                    && self
                        .native_field_type(crate::semantics::ungrouped_expression(value))
                        .is_some_and(|field| field.compatible_vector_item().is_some());
                let mut owns_lender = false;
                let mut expression = if matches!(
                    storage,
                    OperandStorage::SharedStorage {
                        string_slice: true,
                        ..
                    }
                ) && let Some(literal) = self.borrowed_string_literal(value)
                {
                    literal
                } else if matches!(
                    storage,
                    OperandStorage::SharedStorage {
                        native_owner: false,
                        ..
                    }
                ) && let Some(lender) = self.native_lender(
                    value,
                    arguments,
                    destination,
                    guarded_method_receiver.is_some(),
                    lifetime,
                    native_vector,
                ) {
                    let name = self.fresh_read_binding_name("native_lender");
                    write!(shared_argument_setup, "let {name} = {lender}; ").unwrap();
                    owns_lender = true;
                    format!("&{name}")
                } else {
                    let reference = self.argument_expression(
                        value,
                        destination,
                        storage,
                        &mut shared_argument_setup,
                    );
                    // Give temporaries a lexical lifetime before taking a slice or vector view.
                    if borrowed_expression
                        && projected_parameter.is_some()
                        && !escaping_native_future
                        && !crate::semantics::simple_read(value)
                    {
                        let name = self.fresh_read_binding_name("native_loan");
                        write!(shared_argument_setup, "let {name} = {reference}; ").unwrap();
                        name
                    } else {
                        reference
                    }
                };
                if let Some(item) = vector_item
                    && !native_vector
                {
                    expression = self.native_vector_loan(
                        &expression,
                        item,
                        matches!(storage, OperandStorage::MutableLoan),
                    );
                }
                let stage_native_input = !borrowed_expression
                    && stage_inputs
                    && guarded_method_receiver.is_none()
                    && !shared_async_method
                    && !self.unclosed_native_graph(value)
                    && !matches!(
                        self.value_type(value),
                        Some(ValueType::InvocationScopedNative {
                            expression_scoped: true,
                            ..
                        })
                    );
                // Run source effects in the caller, not inside a conversion closure, a
                // dependency panic boundary, or after acquiring the receiver guard.
                let conversion =
                    projected.filter(|ty| !matches!(ty.native_input(), InputConversion::Pass));
                let before_call = conversion.is_some()
                    && (record.is_some()
                        || stage_native_input && arguments.children.len() > 1
                        || projected_function.is_some_and(|f| {
                            !f.immediate()
                                || f.fallible()
                                    && matches!(projected, Some(ProjectedType::RustInt(_)))
                        })
                        || guarded_method_receiver.is_some()
                        || shared_async_method);
                if stage_native_input || before_call && !borrowed_expression {
                    let name = format!("__terrane_conversion_input_{index}");
                    write!(shared_argument_setup, "let {name}").unwrap();
                    if direct_fields.is_some()
                        && conversion.is_some()
                        && let Some(ty @ ValueType::Optional(_)) = destination
                    {
                        write!(
                            shared_argument_setup,
                            ": {}",
                            rust_value_type(self.package, ty.clone())
                        )
                        .unwrap();
                    }
                    writeln!(shared_argument_setup, " = {expression};").unwrap();
                    expression = name;
                }
                if let Some(ty) = conversion {
                    let vector = ty.compatible_vector_item();
                    expression = if let Some(ProjectedType::InvocationScoped {
                        name: expected, ..
                    }) = vector
                        && let Some(ValueType::List(actual)) = self.value_type(value)
                        && let ValueType::InvocationScopedNative { family, .. } =
                            actual.value_type_ref()
                        && expected != &family.name
                    {
                        format!(
                            "{expression}.into_unique_vec().into_iter().map(Into::into).collect::<Vec<_>>()"
                        )
                    } else {
                        projected_argument_expression(&expression, ty, self.package, self.registry)
                    };
                    if before_call
                        && vector.is_none()
                        && !matches!(
                            ty,
                            ProjectedType::Callback { .. } | ProjectedType::OwnedInterface { .. }
                        )
                    {
                        // Finish conversion before evaluating the next written operand.
                        let converted = self.fallible(format!(
                            "(|| -> Result<_, crate::TerraneForeignError> {{ Ok({expression}) }})()"
                        ), value);
                        let name = format!("__terrane_checked_native_input_{index}");
                        writeln!(shared_argument_setup, "let {name} = {converted};").unwrap();
                        expression = name;
                    }
                }
                // A selected generic constructor may accept a bare payload for
                // an optional field. Wrap it after converting the payload.
                if matches!(field, Some(ProjectedType::Optional(_)))
                    && !matches!(destination, Some(ValueType::Optional(_)))
                {
                    expression = format!("Some({expression})");
                }
                let expression = if let Some(parameter) = projected_parameter.filter(|parameter| {
                    parameter.borrowed
                        && !parameter.mutable_borrow
                        && !borrowed_expression
                        && !projected_interface_dispatch
                        && (specialization
                            .is_some_and(|specialization| specialization.direct_projected_call)
                            || projected_chain_root
                            || callee.kind == SyntaxKind::MemberExpression)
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
                        _ => format!("&{expression}"),
                    }
                } else {
                    expression
                };
                let expression = if !owns_lender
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
            if record.is_some() {
                // The only omittable record slots are optional fields.
                values = ordered
                    .into_iter()
                    .map(|field| field.unwrap_or_else(|| "None".to_owned()))
                    .collect();
            } else {
                self.append_defaults(contract, &mut ordered);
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
            let mut operands = argument_values.into_iter();
            values = operands
                .by_ref()
                .take(fixed)
                .zip(parameters.iter())
                .map(|(value, parameter)| {
                    let storage = if parameter.requires_mutable_reference() {
                        OperandStorage::MutableLoan
                    } else {
                        OperandStorage::SourceValue
                    };
                    self.argument_expression(
                        value,
                        Some(parameter.value_type_ref()),
                        storage,
                        &mut shared_argument_setup,
                    )
                })
                .collect();
            if let Some(parameter) = variadic {
                let tail = operands
                    .map(|value| self.expression_as(value, parameter.value_type()))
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
            shared_async_receiver,
            guarded_method_receiver,
            native_owned_argument_future,
        }
    }
}
