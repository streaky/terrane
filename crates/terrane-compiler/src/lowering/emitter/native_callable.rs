use super::super::prelude::*;
use crate::rust_interop::projection::{ProjectedFunction, ProjectedKind};

impl Emitter<'_> {
    /// Direct calls and callable values must instantiate the same native shim.
    /// The owner need not be the result (or even occur in its type).
    pub(super) fn projected_static_target(
        &self,
        contract: &FunctionContract,
        operation: Option<&ProjectedFunction>,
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
        let projected = self.projected_function_for_call(node, false)?;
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
                let name = format!("argument_{index}");
                if projected.preserves_borrowed_storage()
                    && matches!(
                        projected.ty,
                        crate::rust_interop::projection::ProjectedType::Sequence { .. }
                    )
                {
                    return format!("({name}).as_vec()");
                }
                if projected.preserves_borrowed_storage()
                    && !matches!(
                        parameter.value_type_ref(),
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_)
                    )
                {
                    format!(
                        "&{}{name}",
                        if projected.mutable_borrow { "mut " } else { "" }
                    )
                } else {
                    name
                }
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

    pub(super) fn interface_read_parameter(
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
        if projected.is_async {
            return None;
        }
        projected
            .parameters
            .get(index)
            .filter(|parameter| parameter.preserves_borrowed_storage() && !parameter.mutable_borrow)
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
        let Some(projected) = self.interface_read_parameter(method, index) else {
            return source;
        };
        if projected.borrowed_str {
            "&str".to_owned()
        } else if matches!(
            projected.ty,
            crate::rust_interop::projection::ProjectedType::Sequence { .. }
        ) {
            format!("&{}", projected.ty.rust_type())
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
