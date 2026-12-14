//! Render the raw invocation. Completion and native error handling happen afterwards.
use super::InvocationSite;
use crate::{
    lowering::prelude::*,
    rust_interop::projection::{ProjectedField, ProjectedType},
};

pub(super) struct StructConstruction<'a> {
    pub(super) fields: &'a [ProjectedField],
    pub(super) native_path: &'a str,
    pub(super) borrowed_view: bool,
    pub(super) native_struct_view: bool,
    pub(super) ordered_fields: &'a [Option<String>],
    pub(super) converted_fields: &'a [bool],
}
impl Emitter<'_> {
    pub(super) fn render_struct_invocation(
        &self,
        site: &InvocationSite<'_>,
        construction: &StructConstruction<'_>,
        contract: &FunctionContract,
        name: &str,
    ) -> String {
        let node = site.node;
        let StructConstruction {
            fields,
            native_path,
            borrowed_view,
            native_struct_view,
            ordered_fields,
            converted_fields,
        } = *construction;
        let selected_native = self.value_type(node).and_then(|value| match value {
            ValueType::Object(identity) => identity.into_native_projection(),
            _ => None,
        });
        let native_path = selected_native.as_deref().unwrap_or(native_path);
        let convert_field = |value: &str, ty: &ProjectedType| {
            projected_argument_expression(value, ty, self.package)
        };
        let projected_values = fields
            .iter()
            .enumerate()
            .map(|(index, field)| {
                let field = field.native_field_input();
                let value = ordered_fields[index].as_deref();
                match (field.ty, value) {
                    (ProjectedType::Optional(_), None) if native_struct_view => {
                        let Some(ValueType::Optional(inner)) = contract
                            .parameters
                            .get(index)
                            .and_then(|parameter| parameter.value_type.as_ref())
                        else {
                            unreachable!("borrowed field has an optional source parameter");
                        };
                        format!(
                            "None::<{}>",
                            rust_value_type(self.package, inner.as_ref().clone())
                        )
                    }
                    (ProjectedType::Optional(inner), None) => {
                        format!("None::<{}>", inner.rust_type())
                    }
                    (ProjectedType::Optional(_), Some(value))
                        if !borrowed_view && converted_fields.get(index) == Some(&true) =>
                    {
                        format!("({value}).into()")
                    }
                    (_, Some(value))
                        if borrowed_view || converted_fields.get(index) == Some(&true) =>
                    {
                        value.to_owned()
                    }
                    (ProjectedType::Optional(_), Some(value)) => {
                        if field.ty.has_identity_representation() {
                            value.to_owned()
                        } else {
                            let mut source_type = contract
                                .parameters
                                .get(index)
                                .and_then(crate::ParameterContract::element_value_type)
                                .expect("native struct field has a source parameter type");
                            crate::semantics::canonicalize_native_value_type(
                                self.package,
                                &mut source_type,
                            );
                            format!(
                                "{{ let value: {} = {value}; {} }}",
                                rust_value_type(self.package, source_type),
                                convert_field("value", field.ty),
                            )
                        }
                    }
                    (_, Some(value)) => convert_field(value, field.ty),
                    (_, None) => {
                        unreachable!(
                            "semantics requires projected struct field `{}`",
                            field.source_name
                        )
                    }
                }
            })
            .collect::<Vec<_>>();
        if borrowed_view {
            let call = format!("{name}({})", projected_values.join(", "));
            if native_struct_view {
                call
            } else {
                format!("(|| -> Result<_, crate::TerraneForeignError> {{ Ok({call}) }})()")
            }
        } else {
            render_native_record(fields, projected_values, native_path)
        }
    }
}

fn render_native_record(
    fields: &[ProjectedField],
    values: Vec<String>,
    native_path: &str,
) -> String {
    let assignments = fields
        .iter()
        .zip(values)
        .map(|(field, value)| {
            let field_name =
                crate::rust_ir::native_member_name(field.native_field_input().rust_name);
            format!("{field_name}: {value}")
        })
        .collect::<Vec<_>>()
        .join(", ");
    let native_path = native_path.replacen('<', "::<", 1);
    format!(
        "(|| -> Result<_, crate::TerraneForeignError> {{ Ok({native_path} {{ {assignments} }}) }})()"
    )
}

pub(super) fn macro_invocation(path: &str, values: &[String], result: &ProjectedType) -> String {
    let invocation = terrane_ir_interop::public_bindings::ExpressionMacro.invoke(path, values);
    if matches!(result, ProjectedType::Generic(_)) {
        invocation.to_string()
    } else {
        let mut result_type = result.rust_type();
        if let ProjectedType::InvocationScoped { lifetimes, .. } = result {
            for lifetime in lifetimes {
                result_type = result_type.replace(lifetime, "'_");
            }
        }
        format!(
            "{{ let __terrane_macro_result: {result_type} = core::convert::Into::into({invocation}); __terrane_macro_result }}"
        )
    }
}
