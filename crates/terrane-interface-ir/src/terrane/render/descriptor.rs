use super::{Binding, declaration_name, docs_into, name_into, signature_tail_into, type_into};
use crate::{FieldAccess, Owner};

pub(super) fn into(out: &mut String, owner: &Owner, is_interface: bool) -> Result<(), String> {
    crate::descriptor::validate(owner, is_interface)?;
    for field in &owner.fields {
        docs_into(out, "    ", field.docs.as_deref())?;
        out.push_str("    public ");
        out.push_str(match field.access {
            FieldAccess::Instance => "",
            FieldAccess::Static => "static ",
            FieldAccess::Constant => "constant ",
        });
        name_into(out, &field.name, declaration_name, "field name")?;
        out.push(' ');
        let grouped = field.name == "associated" && field.access == FieldAccess::Instance;
        if grouped {
            out.push('(');
        }
        type_into(out, &field.ty, Binding::Union)?;
        if grouped {
            out.push(')');
        }
        out.push('\n');
    }
    if let Some(constructor) = &owner.constructor {
        docs_into(out, "    ", constructor.docs.as_deref())?;
        out.push_str("    public function construct");
        signature_tail_into(
            out,
            "    ",
            constructor.throws.as_ref(),
            &constructor.params,
            constructor.body.as_deref(),
        )?;
    }
    Ok(())
}
