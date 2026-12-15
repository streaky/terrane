//! Render selected record storage and expression macros.
use crate::{
    lowering::prelude::*,
    rust_interop::projection::{
        ProjectedType,
        native_nominals::{RecordBinding, RecordStorage},
    },
};

impl Emitter<'_> {
    pub(super) fn render_struct_invocation(
        &self,
        node: &SyntaxNode,
        owner: &ObjectIdentity,
        record: RecordBinding<'_>,
        values: &[String],
    ) -> String {
        // Owned descriptors convert their source carriers in the constructor.
        // Native records and enum payloads already have converted operands.
        if record.storage != RecordStorage::Native {
            let ty = rust_source_type_application(self.package, owner).replacen('<', "::<", 1);
            let call = format!("{ty}::terrane_construct({})", values.join(", "));
            return if record.storage == RecordStorage::BorrowedView {
                self.fallible(call, node)
            } else {
                call
            };
        }
        let path = owner
            .native_projection
            .as_deref()
            .unwrap_or(record.rust_path);
        let mut result = path.replacen('<', "::<", 1);
        result.push_str(" { ");
        for (field, value) in record.fields.iter().zip(values) {
            let name = crate::rust_ir::native_member_name(&field.rust_name);
            write!(result, "{name}: {value}, ").expect("writing to a String");
        }
        result.push('}');
        result
    }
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
