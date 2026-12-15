use super::super::prelude::*;
use crate::rust_interop::projection::{ProjectedType, native_binding::OperandStorage};

#[derive(Clone, Copy)]
pub(super) enum NativeArgumentLifetime {
    Invocation,
    RetainedBorrow,
    OwnedFuture,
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

    pub(super) fn native_callback_argument(
        &mut self,
        operand: &SyntaxNode,
        signature: &ProjectedType,
        substitutions: Option<&BTreeMap<String, ProjectedType>>,
    ) -> Option<String> {
        self.invocation_scoped_callback_adapter(operand, signature, substitutions)
            .or_else(|| self.named_native_callback(operand, signature))
            .or_else(|| self.borrowed_native_callback_adapter(operand, signature))
    }

    /// Named calls and callable values use the same destination and place rules.
    /// Keep guard owners in the caller, not in a block returning their loan.
    pub(super) fn argument_expression(
        &mut self,
        operand: &SyntaxNode,
        destination: Option<&ValueType>,
        storage: OperandStorage,
        setup: &mut String,
    ) -> String {
        match storage {
            OperandStorage::SourceValue => match destination {
                Some(ty) => self.expression_as(operand, ty.clone()),
                None => self.owned_native_argument(operand),
            },
            OperandStorage::NativeValue => self.owned_native_argument(operand),
            OperandStorage::ForwardReference => self.expression(operand),
            OperandStorage::MutableLoan
            | OperandStorage::SharedLoan
            | OperandStorage::SharedStorage { .. } => {
                let (owner, reference) = self.operand_reference_parts(
                    operand,
                    matches!(storage, OperandStorage::MutableLoan),
                );
                setup.push_str(&owner);
                reference
            }
        }
    }

    /// A storage-preserving ABI borrows the actual place unless a competing
    /// read/write or a deferred invocation needs an independently owned lender.
    pub(super) fn native_lender(
        &mut self,
        operand: &SyntaxNode,
        arguments: &SyntaxNode,
        destination: Option<&ValueType>,
        guarded_receiver: bool,
        lifetime: NativeArgumentLifetime,
        native_vector: bool,
    ) -> Option<String> {
        let retain_value = matches!(lifetime, NativeArgumentLifetime::OwnedFuture)
            && destination.is_some_and(|ty| {
                !matches!(ty, ValueType::Reference(_) | ValueType::SharedReference(_))
            });
        if !retain_value
            && !self.native_read_needs_snapshot(
                operand,
                arguments,
                guarded_receiver,
                !matches!(lifetime, NativeArgumentLifetime::Invocation),
            )
        {
            return None;
        }
        Some(
            if retain_value
                && !native_vector
                && !matches!(
                    self.value_type(operand),
                    Some(
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_)
                    )
                )
            {
                let ty = self
                    .receiver_value_type(operand)
                    .expect("storage-preserving native input has a value type");
                self.expression_as(operand, ty)
            } else {
                self.read_snapshot(operand)
            },
        )
    }

    fn borrowed_native_callback_adapter(
        &mut self,
        value: &SyntaxNode,
        projected: &crate::rust_interop::projection::ProjectedType,
    ) -> Option<String> {
        let crate::rust_interop::projection::ProjectedType::Callback {
            parameters,
            result,
            retained: false,
            is_async: false,
            ..
        } = projected
        else {
            return None;
        };
        if value.kind != SyntaxKind::Name
            || !parameters.iter().any(|input| input.borrow().is_some())
            || matches!(
                result.as_ref(),
                crate::rust_interop::projection::ProjectedType::InvocationScoped { .. }
            )
            || parameters.iter().any(|input| input.has_lifetime)
        {
            return None;
        }
        let (setup, function, throws) = if let Some(contract) = self.contract_for_call(value, false)
        {
            (
                String::new(),
                self.free_function_item(contract),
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
        for (index, input) in parameters.iter().enumerate() {
            let name = format!("borrowed_argument_{index}");
            let (argument, snapshot) =
                projected_callback_argument_input(&name, input, self.package, self.registry);
            // A converted borrow no longer reaches the source call with its
            // native type, so give Rust the type before converting it.
            declarations.push(if snapshot {
                format!("{name}: {}", input.rust_type)
            } else {
                name
            });
            arguments.push(argument);
        }
        let declarations = declarations.join(", ");
        let arguments = arguments.join(", ");
        let call = format!("{function}({arguments})");
        let body = projected_callback_body(&call, result, self.package, self.registry, throws);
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
