use super::super::prelude::*;
use crate::rust_interop::projection::{
    ProjectedParameter, ProjectedType,
    native_binding::{InputConversion, OperandStorage},
};

pub(super) struct NativeArgumentContext<'a> {
    pub contract: &'a FunctionContract,
    pub parameter_index: usize,
    pub operand: &'a SyntaxNode,
    pub arguments: &'a SyntaxNode,
    pub projected: Option<&'a ProjectedParameter>,
    pub semantic_type: Option<&'a ValueType>,
    pub substitutions: Option<&'a BTreeMap<String, ProjectedType>>,
    pub direct_native_arguments: bool,
    pub borrowed_input_abi: bool,
    pub guarded_receiver: bool,
    pub lifetime: NativeArgumentLifetime,
}

#[derive(Clone, Copy)]
pub(super) enum NativeArgumentLifetime {
    Invocation,
    RetainedBorrow,
    OwnedFuture,
}

#[derive(Clone, Copy)]
pub(super) enum NativeArgumentMode {
    SourceValue,
    NativeCallback,
    NativeValue,
    ForwardReference,
    Borrow { mutable: bool },
    Snapshot,
    RetainedValue,
}

impl NativeArgumentMode {
    pub(super) fn borrows_input(self) -> bool {
        matches!(
            self,
            Self::Borrow { .. } | Self::Snapshot | Self::RetainedValue
        )
    }

    pub(super) fn owns_lender(self) -> bool {
        matches!(self, Self::Snapshot | Self::RetainedValue)
    }
}

pub(super) struct NativeArgumentResult {
    pub expression: String,
    pub mode: NativeArgumentMode,
    pub has_invocation_callback: bool,
}

impl Emitter<'_> {
    pub(super) fn native_vector_loan(
        &self,
        expression: &str,
        item: &ProjectedType,
        mutable: bool,
    ) -> String {
        let access = if !mutable {
            "as_vec"
        } else if matches!(item, ProjectedType::InvocationScoped { .. })
            || crate::semantics::projected_type_is_cloneable(self.package, item) == Some(false)
        {
            "make_unique_storage"
        } else {
            "make_unique"
        };
        format!("({expression}).{access}()")
    }

    fn native_callback_argument(
        &mut self,
        context: &NativeArgumentContext<'_>,
    ) -> Option<NativeArgumentResult> {
        let parameter = context
            .projected
            .filter(|_| context.direct_native_arguments)?;
        let InputConversion::Callback { signature, .. } = parameter.ty.native_input() else {
            return None;
        };
        let (expression, mode) = if let Some(expression) = self
            .invocation_scoped_callback_adapter(context.operand, signature, context.substitutions)
            .or_else(|| self.named_native_callback(context.operand, signature))
        {
            (expression, NativeArgumentMode::NativeCallback)
        } else {
            (
                self.borrowed_native_callback_adapter(context.operand, signature)?,
                NativeArgumentMode::SourceValue,
            )
        };
        Some(NativeArgumentResult {
            expression,
            mode,
            has_invocation_callback: true,
        })
    }

    pub(super) fn lower_native_argument(
        &mut self,
        context: &NativeArgumentContext<'_>,
        setup: &mut String,
        next_reference: &mut usize,
    ) -> NativeArgumentResult {
        if let Some(callback) = self.native_callback_argument(context) {
            return callback;
        }
        let storage = context
            .projected
            .map_or(OperandStorage::SourceValue, |parameter| {
                parameter.native_operand_storage(context.borrowed_input_abi)
            });
        if matches!(
            storage,
            OperandStorage::SharedStorage {
                string_slice: true,
                ..
            }
        ) && let Some(expression) = self.borrowed_string_literal(context.operand)
        {
            return NativeArgumentResult {
                expression,
                mode: NativeArgumentMode::Borrow { mutable: false },
                has_invocation_callback: false,
            };
        }
        let vector_item = context
            .projected
            .filter(|parameter| context.borrowed_input_abi && parameter.borrowed)
            .and_then(|parameter| parameter.ty.compatible_vector_item());
        let native_vector = vector_item.is_some()
            && self
                .native_field_type(crate::semantics::ungrouped_expression(context.operand))
                .is_some_and(|field| field.compatible_vector_item().is_some());
        let mode = self.native_argument_mode(context, storage, native_vector);
        let expression = match mode {
            NativeArgumentMode::Borrow { mutable } => {
                self.native_lender(context, mutable, setup, next_reference)
            }
            NativeArgumentMode::Snapshot | NativeArgumentMode::RetainedValue => {
                let value = if matches!(mode, NativeArgumentMode::Snapshot) {
                    self.read_snapshot(context.operand)
                } else {
                    let ty = self
                        .receiver_value_type(context.operand)
                        .expect("storage-preserving native input has a value type");
                    self.expression_as(context.operand, ty)
                };
                let name = self.fresh_read_binding_name("native_lender");
                write!(setup, "let {name} = {value}; ").expect("writing to a String");
                format!("&{name}")
            }
            NativeArgumentMode::NativeValue => self.owned_native_argument(context.operand),
            NativeArgumentMode::NativeCallback => {
                unreachable!("native callbacks are prepared before source operand lowering")
            }
            NativeArgumentMode::ForwardReference => self.expression(context.operand),
            NativeArgumentMode::SourceValue => match context.semantic_type {
                Some(ValueType::MutableReference(_))
                    if matches!(
                        self.value_type(context.operand),
                        Some(ValueType::MutableReference(_))
                    ) =>
                {
                    if context.operand.kind == SyntaxKind::UnaryExpression
                        && self.unary_operator(context.operand).as_deref() == Some("mutable ref")
                    {
                        self.expression(context.operand)
                    } else {
                        format!("&mut *({})", self.expression(context.operand))
                    }
                }
                Some(ValueType::MutableReference(_)) => {
                    self.mutable_reference_address_expression(context.operand)
                }
                Some(value_type) => self.expression_as(context.operand, value_type.clone()),
                None => self.expression(context.operand),
            },
        };
        let expression = if let Some(item) = vector_item
            && !native_vector
        {
            self.native_vector_loan(
                &expression,
                item,
                matches!(mode, NativeArgumentMode::Borrow { mutable: true }),
            )
        } else {
            expression
        };
        NativeArgumentResult {
            expression,
            mode,
            has_invocation_callback: false,
        }
    }

    fn native_lender(
        &mut self,
        context: &NativeArgumentContext<'_>,
        mutable: bool,
        setup: &mut String,
        next_reference: &mut usize,
    ) -> String {
        let reference =
            self.staged_native_argument_reference(context.operand, mutable, setup, next_reference);
        // A view such as `(&make_list()).as_vec()` would otherwise lose its
        // temporary at the end of the staging statement.
        if context.projected.is_some()
            && !matches!(context.lifetime, NativeArgumentLifetime::OwnedFuture)
            && !crate::semantics::simple_read(context.operand)
        {
            let name = self.fresh_read_binding_name("native_loan");
            write!(setup, "let {name} = {reference}; ").expect("writing to a String");
            name
        } else {
            reference
        }
    }

    fn native_argument_mode(
        &self,
        context: &NativeArgumentContext<'_>,
        storage: OperandStorage,
        native_vector: bool,
    ) -> NativeArgumentMode {
        if let OperandStorage::SharedStorage { native_owner, .. } = storage {
            let retain_value = matches!(context.lifetime, NativeArgumentLifetime::OwnedFuture)
                && context.semantic_type.is_some_and(|ty| {
                    !matches!(ty, ValueType::Reference(_) | ValueType::SharedReference(_))
                });
            if !native_owner
                && (retain_value
                    || self.native_read_needs_snapshot(
                        context.operand,
                        context.arguments,
                        context.guarded_receiver,
                        !matches!(context.lifetime, NativeArgumentLifetime::Invocation),
                    ))
            {
                return if retain_value
                    && !native_vector
                    && !matches!(
                        self.value_type(context.operand),
                        Some(
                            ValueType::Reference(_)
                                | ValueType::MutableReference(_)
                                | ValueType::SharedReference(_)
                        )
                    ) {
                    NativeArgumentMode::RetainedValue
                } else {
                    NativeArgumentMode::Snapshot
                };
            }
            return NativeArgumentMode::Borrow { mutable: false };
        }
        if matches!(storage, OperandStorage::MutableLoan)
            || context.contract.parameters[context.parameter_index].requires_mutable_reference()
        {
            return NativeArgumentMode::Borrow { mutable: true };
        }
        match storage {
            OperandStorage::SharedLoan => NativeArgumentMode::Borrow { mutable: false },
            OperandStorage::ForwardReference => NativeArgumentMode::ForwardReference,
            OperandStorage::NativeValue => NativeArgumentMode::NativeValue,
            OperandStorage::SourceValue => NativeArgumentMode::SourceValue,
            OperandStorage::MutableLoan | OperandStorage::SharedStorage { .. } => {
                unreachable!("storage-preserving loans were handled above")
            }
        }
    }
    fn borrowed_native_callback_adapter(
        &mut self,
        value: &SyntaxNode,
        projected: &crate::rust_interop::projection::ProjectedType,
    ) -> Option<String> {
        let crate::rust_interop::projection::ProjectedType::Callback {
            parameters,
            parameter_rust_types,
            parameter_borrows,
            result,
            retained: false,
            is_async: false,
            ..
        } = projected
        else {
            return None;
        };
        if value.kind != SyntaxKind::Name
            || !parameter_borrows.iter().any(|borrowed| *borrowed)
            || matches!(
                result.as_ref(),
                crate::rust_interop::projection::ProjectedType::InvocationScoped { .. }
            )
            || parameter_rust_types.iter().any(|ty| ty.contains('\''))
        {
            return None;
        }
        let (setup, function, throws) = if let Some(contract) = self.contract_for_call(value, false)
        {
            (
                String::new(),
                function_name(self.package, contract),
                self.contract_requires_throwing_abi(contract, false),
            )
        } else {
            let ValueType::Function(_, _, effects) = self.value_type(value)? else {
                return None;
            };
            if effects.modes.written != InvocationMode::Shared {
                return None;
            }
            let throws = effects.requires_throwing_abi();
            // Invoke the source callable directly: erasing its borrowed input into
            // a tuple-based consuming carrier would pin an invocation lifetime
            // outside the native closure and make that borrow appear to escape.
            (
                format!("let borrowed_callback = &{};", self.expression(value)),
                "borrowed_callback".to_owned(),
                throws,
            )
        };
        let mut declarations = Vec::with_capacity(parameters.len());
        let mut arguments = Vec::with_capacity(parameters.len());
        for (index, ty) in parameters.iter().enumerate() {
            let name = format!("borrowed_argument_{index}");
            let rust_type = &parameter_rust_types[index];
            let (argument, snapshot) = projected_callback_argument_input(
                &name,
                ty,
                rust_type,
                parameter_borrows[index],
                self.package,
            );
            // A converted borrow no longer reaches the source call with its
            // native type, so give Rust the type before converting it.
            declarations.push(if snapshot {
                format!("{name}: {rust_type}")
            } else {
                name
            });
            arguments.push(argument);
        }
        let declarations = declarations.join(", ");
        let arguments = arguments.join(", ");
        let call = format!("{function}({arguments})");
        let body = projected_callback_body(&call, result, self.package, throws);
        Some(format!("{{ {setup} move |{declarations}| {{ {body} }} }}"))
    }

    fn invocation_scoped_callback_adapter(
        &mut self,
        value: &SyntaxNode,
        projected: &crate::rust_interop::projection::ProjectedType,
        substitutions: Option<
            &std::collections::BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
        >,
    ) -> Option<String> {
        let crate::rust_interop::projection::ProjectedType::Callback {
            native_substitutions,
            result,
            invocation_mode: InvocationMode::Shared,
            ..
        } = projected
        else {
            return None;
        };
        let crate::rust_interop::projection::ProjectedType::InvocationScoped {
            rust_type: producer_template,
            lifetimes,
            ..
        } = result.as_ref()
        else {
            return None;
        };
        let mut selected = substitutions.cloned().unwrap_or_default();
        selected.extend(native_substitutions.clone());
        if value.kind != SyntaxKind::Name {
            return None;
        }
        let callback = self.expression(value);
        let name = self.text(value);
        let source_node = self
            .unit
            .functions
            .iter()
            .find(|function| function.name == name)
            .and_then(|function| {
                find_node(
                    &self.unit.tree.root,
                    SyntaxKind::FunctionDeclaration,
                    function.span,
                )
            });
        let generic_arguments = source_node.map_or_default(|source| {
            self.invocation_scoped_type_generics(source, producer_template, lifetimes)
                .into_iter()
                .filter_map(|declaration| {
                    let name = declaration
                        .split_once(':')
                        .map_or(declaration.as_str(), |(name, _)| name)
                        .trim();
                    selected
                        .get(name)
                        .map(crate::rust_interop::projection::ProjectedType::rust_type)
                })
                .collect::<Vec<_>>()
        });
        Some(if generic_arguments.is_empty() {
            callback
        } else {
            format!("{callback}::<{}>", generic_arguments.join(", "))
        })
    }
}
