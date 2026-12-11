use std::collections::BTreeSet;

use crate::{Function, Generic, Interface, Kind, Owner, Receiver, Type};

use super::{
    DOC, MAX_TYPE_DEPTH, absolute_name, declaration_name, function_name, namespace_path, type_name,
};

pub(super) fn render(ir: &Interface) -> Result<String, String> {
    let mut out = String::new();
    for (path, namespace) in &ir.namespaces {
        if !namespace_path(path) {
            return Err(format!("invalid namespace path `{path}`"));
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str("namespace ");
        out.push_str(path);
        out.push('\n');
        if !namespace.imports.is_empty() {
            out.push('\n');
        }
        for (alias, target) in &namespace.imports {
            let (source, name) = absolute_name(target)
                .ok_or_else(|| format!("namespace `{path}`: invalid import path `{target}`"))?;
            out.push_str("from /");
            out.push_str(source);
            out.push_str(" import ");
            out.push_str(name);
            if alias != name {
                out.push_str(" as ");
                name_into(&mut out, alias, declaration_name, "import alias")
                    .map_err(|error| format!("namespace `{path}`: {error}"))?;
            }
            out.push('\n');
        }
        for (name, declaration) in &namespace.declarations {
            out.push('\n');
            let result = (|| {
                docs_into(&mut out, "", declaration.docs.as_deref())?;
                match &declaration.kind {
                    Kind::Function(function) => function_into(&mut out, "", name, function),
                    Kind::Class(owner) => owner_into(&mut out, "class", name, owner),
                    Kind::Interface(owner) => owner_into(&mut out, "interface", name, owner),
                }
            })();
            result.map_err(|error| format!("/{path}/{name}: {error}"))?;
        }
    }
    Ok(out)
}

fn name_into(
    out: &mut String,
    name: &str,
    valid: fn(&str) -> bool,
    label: &str,
) -> Result<(), String> {
    if !valid(name) {
        return Err(format!("invalid {label} `{name}`"));
    }
    out.push_str(name);
    Ok(())
}

fn docs_into(out: &mut String, indent: &str, docs: Option<&str>) -> Result<(), String> {
    let Some(docs) = docs else { return Ok(()) };
    if docs.contains('\r') {
        return Err("documentation must use LF line endings".to_owned());
    }
    out.push_str(indent);
    out.push_str(DOC);
    if docs.contains('\n') {
        out.push('\n');
        for line in docs.split('\n') {
            // Whitespace-only lines are literal; the reader does not remove a prefix.
            if !line.trim_matches([' ', '\t']).is_empty() {
                out.push_str(indent);
                out.push_str("    ");
            }
            out.push_str(line);
            out.push('\n');
        }
        out.push_str(indent);
    } else if !docs.is_empty() {
        out.push(' ');
        out.push_str(docs);
    }
    out.push_str("]\n");
    Ok(())
}

fn owner_into(out: &mut String, kind: &str, name: &str, owner: &Owner) -> Result<(), String> {
    out.push_str("public ");
    out.push_str(kind);
    out.push(' ');
    name_into(out, name, declaration_name, "owner name")?;
    generics_into(out, &owner.generics)?;
    if !owner.implements.is_empty() {
        if kind != "class" {
            return Err(
                "interface inheritance is not supported by Terrane interface text".to_owned(),
            );
        }
        out.push_str(" implements ");
        for (index, interface) in owner.implements.iter().enumerate() {
            if index > 0 {
                out.push_str(", ");
            }
            type_into(out, interface, Binding::Prefix)?;
        }
    }
    out.push('\n');
    for associated in &owner.associated {
        out.push_str("    associated type ");
        name_into(out, associated, declaration_name, "associated type name")?;
        out.push('\n');
    }
    for (name, method) in &owner.methods {
        let result = (|| {
            if kind != "class" && method.function.body.is_some() {
                return Err("interface methods do not support source bodies".to_owned());
            }
            docs_into(out, "    ", method.docs.as_deref())?;
            function_into(out, "    ", name, &method.function)
        })();
        result.map_err(|error| format!("method `{name}`: {error}"))?;
    }
    Ok(())
}

fn function_into(
    out: &mut String,
    indent: &str,
    name: &str,
    function: &Function,
) -> Result<(), String> {
    if indent.is_empty() != (function.receiver == Receiver::Free) {
        return Err("function receiver does not match its declaration scope".to_owned());
    }
    out.push_str(indent);
    out.push_str("public ");
    out.push_str(match function.receiver {
        Receiver::Free | Receiver::Shared => "",
        Receiver::Static => "static ",
        Receiver::Mutable => "mutable ",
        Receiver::Consuming => "consuming ",
    });
    if function.is_async {
        out.push_str("async ");
    }
    out.push_str("function ");
    name_into(out, name, function_name, "function name")?;
    generics_into(out, &function.generics)?;
    if let Some(result) = &function.result {
        out.push(' ');
        let grouped = starts_with_header_keyword(result);
        if grouped {
            out.push('(');
        }
        type_into(out, result, Binding::Union)?;
        if grouped {
            out.push(')');
        }
    }
    if let Some(throws) = &function.throws {
        out.push_str(" throws ");
        type_into(out, throws, Binding::Union)?;
    }
    out.push(';');
    let mut names = BTreeSet::new();
    for (index, param) in function.params.iter().enumerate() {
        if index == 0 {
            out.push(' ');
        } else {
            out.push_str(", ");
        }
        if !names.insert(&param.name) {
            return Err(format!("duplicate parameter `{}`", param.name));
        }
        name_into(out, &param.name, declaration_name, "parameter name")?;
        out.push(' ');
        type_into(out, &param.ty, Binding::Union)?;
    }
    out.push('\n');
    if let Some(body) = &function.body {
        crate::validate_body(body)?;
        for line in body.split('\n') {
            out.push_str(indent);
            out.push_str("    ");
            out.push_str(line);
            out.push('\n');
        }
    }
    Ok(())
}

fn generics_into(out: &mut String, generics: &[Generic]) -> Result<(), String> {
    if generics.is_empty() {
        return Ok(());
    }
    let mut names = BTreeSet::new();
    out.push_str(" of (");
    for (index, generic) in generics.iter().enumerate() {
        if index != 0 {
            out.push_str(", ");
        }
        if !names.insert(&generic.name) {
            return Err(format!("duplicate generic parameter `{}`", generic.name));
        }
        name_into(
            out,
            &generic.name,
            declaration_name,
            "generic parameter name",
        )?;
        match generic.bounds.as_slice() {
            [] => {}
            [bound] => {
                out.push_str(" implements ");
                type_into(out, bound, Binding::Union)?;
            }
            _ => {
                return Err(format!(
                    "multiple bounds for `{}` cannot be represented in Terrane text",
                    generic.name
                ));
            }
        }
    }
    out.push(')');
    Ok(())
}

fn starts_with_header_keyword(ty: &Type) -> bool {
    let mut base = ty;
    loop {
        match base {
            Type::Named(name) | Type::Apply(name, _) => {
                return matches!(name.as_str(), "of" | "throws");
            }
            Type::Optional(inner) | Type::Associated(inner, _) => base = inner,
            _ => return false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Binding {
    Union,
    Prefix,
    Associated,
}

fn type_into(out: &mut String, ty: &Type, min: Binding) -> Result<(), String> {
    nested_type_into(out, ty, min, 0)
}

fn nested_type_into(out: &mut String, ty: &Type, min: Binding, depth: usize) -> Result<(), String> {
    if depth > MAX_TYPE_DEPTH {
        return Err("type nesting exceeds the interface text limit".to_owned());
    }
    let binding = match ty {
        Type::Optional(_) => Binding::Union,
        Type::Ref(_) | Type::MutRef(_) => Binding::Prefix,
        _ => Binding::Associated,
    };
    let grouped = binding < min;
    if grouped {
        out.push('(');
    }
    match ty {
        Type::Named(name) => type_path_into(out, name)?,
        Type::Apply(name, args) => {
            if args.is_empty() || name == "list" {
                return Err(format!(
                    "invalid application of `{name}`: use the dedicated list type for `list`, and supply type arguments for other constructors"
                ));
            }
            type_path_into(out, name)?;
            out.push_str(" of (");
            for (index, arg) in args.iter().enumerate() {
                if index != 0 {
                    out.push_str(", ");
                }
                nested_type_into(out, arg, Binding::Union, depth + 1)?;
            }
            out.push(')');
        }
        Type::Associated(owner, name) => {
            nested_type_into(out, owner, Binding::Associated, depth + 1)?;
            out.push('.');
            name_into(out, name, declaration_name, "associated type name")?;
        }
        Type::Ref(inner) | Type::MutRef(inner) => {
            if matches!(ty, Type::MutRef(_)) {
                out.push_str("mutable ");
            }
            out.push_str("ref ");
            nested_type_into(out, inner, Binding::Prefix, depth + 1)?;
        }
        Type::Optional(inner) => {
            if matches!(inner.as_ref(), Type::Named(name) if name == "none") {
                return Err(
                    "an optional type cannot have `none` as its present alternative".to_owned(),
                );
            }
            nested_type_into(out, inner, Binding::Prefix, depth + 1)?;
            out.push_str("|none");
        }
        Type::List(inner) => {
            out.push_str("list of (");
            nested_type_into(out, inner, Binding::Union, depth + 1)?;
            out.push(')');
        }
    }
    if grouped {
        out.push(')');
    }
    Ok(())
}

fn type_path_into(out: &mut String, name: &str) -> Result<(), String> {
    if name.starts_with('/') {
        if absolute_name(name).is_none() {
            return Err(format!("invalid absolute type path `{name}`"));
        }
        out.push_str(name);
        Ok(())
    } else {
        name_into(out, name, type_name, "type name")
    }
}
