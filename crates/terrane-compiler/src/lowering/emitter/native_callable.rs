use super::super::prelude::*;
use crate::rust_interop::projection::{NativeInvocation, ProjectedKind, ProjectedType};

fn callback_storage_matches(
    package: &SemanticPackage,
    source: &ValueType,
    native: &ProjectedType,
) -> bool {
    let Ok(source) = crate::semantics::destination_projected_type(package, source) else {
        return false;
    };
    if !source.has_identity_representation() || !native.has_identity_representation() {
        return false;
    }
    let source = source.rust_type();
    let native = native.rust_type();
    package.projection.canonical_native_type(&source)
        == package.projection.canonical_native_type(&native)
}

impl Emitter<'_> {
    /// A named function needs no erased callable storage. Pass it directly
    /// when the ABIs match, otherwise adapt the checked edges around the item.
    pub(super) fn named_native_callback(
        &self,
        mut value: &SyntaxNode,
        native: &ProjectedType,
    ) -> Option<String> {
        let ProjectedType::Callback {
            carrier: None,
            native_bound: None,
            native_method: None,
            native_result: None,
            invocation_mode: InvocationMode::Shared,
            is_async: false,
            parameters,
            parameter_rust_types,
            parameter_borrows,
            result,
            ..
        } = native
        else {
            return None;
        };
        while value.kind == SyntaxKind::GroupExpression {
            value = value.children.first()?;
        }
        if value.kind != SyntaxKind::Name {
            return None;
        }
        let contract = self.contract_for_call(value, false)?;
        let defining_unit = self
            .package
            .units
            .iter()
            .find(|unit| unit.source.id() == contract.span.file)?;
        if defining_unit.namespace.starts_with("/deps/")
            || contract.owner.is_some()
            || contract.is_anonymous
            || !contract.captures.is_empty()
            || !contract.generic_parameters.is_empty()
            || contract.is_unsafe
            || contract.is_async
            || contract.throws
            || contract.written_invocation_mode != InvocationMode::Shared
            || matches!(
                result.as_ref(),
                ProjectedType::InvocationScoped { .. } | ProjectedType::Reference { .. }
            )
            || contract.parameters.len() != parameters.len()
        {
            return None;
        }
        let mut direct = callback_storage_matches(
            self.package,
            contract
                .return_type
                .as_ref()
                .unwrap_or(&ValueType::Scalar(ScalarType::None)),
            result,
        );
        for (index, (source, native)) in contract.parameters.iter().zip(parameters).enumerate() {
            if source.variadic || self.borrows_text_parameter(contract, index) {
                return None;
            }
            let source = source.value_type.as_ref()?;
            let rust_type = parameter_rust_types.get(index)?;
            if *parameter_borrows.get(index)? {
                let Ok(syn::Type::Reference(reference)) = syn::parse_str(rust_type) else {
                    return None;
                };
                let source = match source {
                    ValueType::Reference(item) if reference.mutability.is_none() => item,
                    ValueType::MutableReference(item) if reference.mutability.is_some() => item,
                    _ => return None,
                };
                direct = direct
                    && native.has_identity_callback_borrow(&reference)
                    && callback_storage_matches(self.package, source.value_type_ref(), native);
            } else {
                direct = direct
                    && !rust_type.trim_start().starts_with('&')
                    && callback_storage_matches(self.package, source, native);
            }
        }
        let item = function_name(self.package, contract);
        Some(if direct {
            item
        } else {
            projected_argument_expression(&item, native, self.package)
        })
    }

    /// Direct calls and callable values must instantiate the same native shim.
    /// The owner need not be the result (or even occur in its type).
    pub(super) fn projected_static_target(
        &self,
        contract: &FunctionContract,
        operation: Option<&NativeInvocation>,
        identity: &ObjectIdentity,
    ) -> String {
        let name =
            crate::lowering::dependencies::projected_static_shim_name(self.package, contract);
        let parameters = match operation {
            Some(operation) if operation.native_owner.is_some() => {
                operation.operation_owner_generics.as_slice()
            }
            _ => match self
                .package
                .projection
                .item(&identity.namespace, &identity.name)
                .map(|item| &item.kind)
            {
                Some(
                    ProjectedKind::ForeignType {
                        generic_parameters, ..
                    }
                    | ProjectedKind::Enum {
                        generic_parameters, ..
                    },
                ) => generic_parameters.as_slice(),
                _ => &[],
            },
        };
        if parameters.is_empty() {
            return name;
        }
        let Some(owner) = crate::semantics::close_written_native_nominal(self.package, identity)
        else {
            return name;
        };
        let arguments = parameters
            .iter()
            .map(|parameter| {
                owner
                    .native_owner_argument(&parameter.name)
                    .and_then(|(_, value)| {
                        crate::semantics::destination_projected_type(self.package, value).ok()
                    })
                    .map_or_else(|| "_".to_owned(), |projected| projected.rust_type())
            })
            .collect::<Vec<_>>();
        format!("{name}::<{}>", arguments.join(", "))
    }

    /// A stored callable has the source value ABI. Its native facade still lends
    /// those invocation-owned arguments rather than changing the callable type.
    pub(super) fn native_callable_invocation(
        &mut self,
        node: &SyntaxNode,
        parameters: &[CallableParameterType],
        throwing: bool,
        asynchronous: bool,
    ) -> Option<String> {
        // A function value has no invocation site. Resolve its declaration
        // through the same semantic query used to check a direct call.
        let projected =
            crate::semantics::projected_function_for_call(self.package, self.unit, node, false)?;
        if node.kind != SyntaxKind::StaticMemberExpression
            && !projected.parameters.iter().any(|parameter| {
                parameter.preserves_borrowed_storage()
                    && matches!(
                        parameter.ty,
                        crate::rust_interop::projection::ProjectedType::String
                            | crate::rust_interop::projection::ProjectedType::Bytes
                            | crate::rust_interop::projection::ProjectedType::Sequence { .. }
                    )
            })
        {
            return None;
        }
        let contract = self.contract_for_call(node, false)?;
        let function = if node.kind == SyntaxKind::StaticMemberExpression {
            let receiver = node.children.first()?;
            let owner = crate::semantics::class_designator_identity(self.unit, receiver)
                .or_else(|| contract.owner_identity.clone())?;
            self.projected_static_target(contract, Some(projected), &owner)
        } else {
            function_name(self.package, contract)
        };
        let arguments = projected
            .parameters
            .iter()
            .zip(parameters)
            .enumerate()
            .map(|(index, (projected, parameter))| {
                self.forward_native_argument(format!("argument_{index}"), projected, parameter)
            })
            .collect::<Vec<_>>()
            .join(", ");
        let call = format!(
            "{function}({arguments}){}",
            if asynchronous { ".await" } else { "" }
        );
        let site = self.error_site(node);
        Some(if throwing {
            format!("__terrane_raised_err({call}, {site})")
        } else {
            format!("__terrane_raised({call}, {site})")
        })
    }

    pub(super) fn forward_native_argument(
        &self,
        name: String,
        projected: &crate::rust_interop::projection::ProjectedParameter,
        parameter: &CallableParameterType,
    ) -> String {
        if !projected.preserves_borrowed_storage() {
            return name;
        }
        if let Some(item) = projected.ty.compatible_vector_item() {
            return self.native_vector_loan(&name, item, projected.mutable_borrow);
        }
        if matches!(
            parameter.value_type_ref(),
            ValueType::Reference(_)
                | ValueType::MutableReference(_)
                | ValueType::SharedReference(_)
        ) {
            name
        } else {
            format!("&{name}")
        }
    }

    pub(super) fn interface_borrowed_parameter(
        &self,
        method: &FunctionContract,
        index: usize,
    ) -> Option<&crate::rust_interop::projection::ProjectedParameter> {
        let owner = method.owner_identity.as_ref()?;
        if !method.projected_provided {
            return None;
        }
        let projected = crate::rust_interop::projection::bound_operation(
            self.package.projection.bind_native_method(
                &owner.namespace,
                &owner.name,
                owner.native_projection.as_deref(),
                &method.name,
                method.is_static,
                method.is_unsafe,
            ),
        )?;
        // A supplied async read owns its argument until completion. An
        // exclusive loan, unlike that value, must retain the actual place.
        projected.parameters.get(index).filter(|parameter| {
            parameter.preserves_borrowed_storage()
                && (!projected.is_async() || parameter.mutable_borrow)
        })
    }

    pub(super) fn forwarded_parameter_type(
        &self,
        method: &FunctionContract,
        index: usize,
    ) -> String {
        if self.borrows_text_parameter(method, index) {
            return "&str".to_owned();
        }
        let parameter = &method.parameters[index];
        let source = parameter.binding_value_type().map_or_else(
            || "i128".to_owned(),
            |value| rust_value_type(self.package, value),
        );
        let Some(projected) = self.interface_borrowed_parameter(method, index) else {
            return source;
        };
        if projected.borrowed_str {
            "&str".to_owned()
        } else if matches!(
            projected.ty,
            crate::rust_interop::projection::ProjectedType::Sequence { .. }
        ) {
            format!(
                "&{}{}",
                if projected.mutable_borrow { "mut " } else { "" },
                projected.ty.rust_type()
            )
        } else if matches!(
            parameter.binding_value_type(),
            Some(ValueType::Reference(_) | ValueType::MutableReference(_))
        ) {
            source
        } else {
            format!("&{source}")
        }
    }
}
