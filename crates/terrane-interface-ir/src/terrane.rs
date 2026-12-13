//! Terrane declarations and optional opaque function bodies. Interface-only
//! nominal paths (`/some/namespace/Name`), associated projections (`Owner.Item`),
//! and unbound associated slots on classes. No compiler or name lookup is needed.

mod lex;
mod parse;
mod render;
#[cfg(test)]
mod tests;

use crate::{FieldAccess, Interface};

/// Read namespace sections of public Terrane declarations and their optional bodies.
///
/// # Errors
///
/// Unsupported source constructs are reported with their line and column.
pub fn read_terrane(input: &str) -> Result<Interface, String> {
    parse::parse(input)
}

/// Render public declarations in stable namespace/name order.
///
/// # Errors
///
/// An IR feature without a lossless Terrane spelling is an error.
pub fn render_terrane(ir: &Interface) -> Result<String, String> {
    render::render(ir)
}

// Validate a stored body's layout using the same first code line as discovery.
pub(crate) fn leading_body_code_is_indented(body: &str) -> Option<bool> {
    let (_, line, _) = lex::first_code(body.lines().enumerate(), None)?;
    Some(line.starts_with([' ', '\t']))
}

const MAX_TYPE_DEPTH: usize = 128;
const DOC: &str = "@[doc;";

fn identifier_end(bytes: &[u8]) -> usize {
    let is_word = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
    let is_joiner = |c: &u8| matches!(c, b'+' | b'-' | b'*' | b'%' | b'<' | b'>');
    if !bytes
        .first()
        .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
    {
        return 0;
    }
    let mut end = 1;
    loop {
        end += bytes[end..].iter().take_while(|c| is_word(c)).count();
        let unit = end + bytes[end..].iter().take_while(|c| is_joiner(c)).count();
        if unit == end {
            return end;
        }
        let tail = unit + bytes[unit..].iter().take_while(|c| is_word(c)).count();
        if !bytes[unit..tail].iter().any(u8::is_ascii_alphabetic) {
            return end;
        }
        end = tail;
    }
}

pub(crate) fn identifier(name: &str) -> bool {
    !name.is_empty() && name != "_" && identifier_end(name.as_bytes()) == name.len()
}

pub(crate) fn declaration_name(name: &str) -> bool {
    identifier(name) && !matches!(name, "function" | "instance" | "self" | "this")
}

fn field_access(word: &str) -> Option<FieldAccess> {
    match word {
        "static" => Some(FieldAccess::Static),
        "constant" => Some(FieldAccess::Constant),
        _ => None,
    }
}

enum FieldName {
    Plain,
    GroupType,
}

fn field_name(access: FieldAccess, name: &str) -> Result<FieldName, &'static str> {
    if !declaration_name(name) {
        return Err("not a declaration name");
    }
    // Once a storage prefix has been read, the portable grammar treats the
    // following word as a name, even if it is itself a storage word.
    if access == FieldAccess::Instance && field_access(name).is_some() {
        return Err("would be parsed as a storage qualifier");
    }
    // Without a storage prefix, `associated type` starts a slot declaration.
    Ok(if access == FieldAccess::Instance && name == "associated" {
        FieldName::GroupType
    } else {
        FieldName::Plain
    })
}

pub(crate) fn function_name(name: &str) -> bool {
    declaration_name(name) && !matches!(name, "from" | "to")
}

pub(crate) fn type_name(name: &str) -> bool {
    identifier(name)
        && !name.contains('<')
        && !matches!(
            name,
            "function" | "ref" | "mutable" | "consuming" | "async" | "unsafe"
        )
}

pub(crate) fn namespace_path(path: &str) -> bool {
    // Interface namespaces include native owner scopes (e.g. sqlx/Transaction).
    // They are declaration identities, not on-disk Terrane package names.
    path.split('/').all(identifier)
}

fn absolute_name(path: &str) -> Option<(&str, &str)> {
    let (namespace, name) = path.strip_prefix('/')?.rsplit_once('/')?;
    (namespace_path(namespace) && identifier(name)).then_some((namespace, name))
}
