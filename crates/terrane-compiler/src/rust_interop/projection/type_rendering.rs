use super::{
    BTreeMap, Digest, GenericArg, GenericArgs, Generics, HashMap, Id, Item, ItemEnum, ItemSummary,
    ProjectedType, RustdocPath, Sha256, Type, descriptive_rust_identity, project_dyn_interface,
    resolved_path_name,
};
use terrane_ir_interop::associated::{self, Reference};
use terrane_ir_interop::protocols::normalize_shared_owner_path;

use super::callable::render_generic_bound_with_proofs;
use super::future_probes::DocumentProofs;

pub(super) fn nominal_generics(item: Option<&Item>) -> Option<&Generics> {
    match &item?.inner {
        ItemEnum::Struct(item) => Some(&item.generics),
        ItemEnum::Enum(item) => Some(&item.generics),
        ItemEnum::Union(item) => Some(&item.generics),
        _ => None,
    }
}

fn render_generic_arguments(
    arguments: &GenericArgs,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<String, String> {
    match arguments {
        GenericArgs::AngleBracketed { args, constraints } => {
            if !constraints.is_empty() {
                return Err(
                    "nested associated generic constraints have no stable projection".to_owned(),
                );
            }
            let rendered = args
                .iter()
                .map(|argument| match argument {
                    GenericArg::Lifetime(lifetime) => Ok(lifetime.clone()),
                    GenericArg::Type(ty) => {
                        render_type_with_proofs(ty, index, paths, generics, future_proofs)
                    }
                    GenericArg::Const(constant) => Ok(constant.expr.clone()),
                    GenericArg::Infer => {
                        Err("inferred generic argument has no stable projection".to_owned())
                    }
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(format!("<{}>", rendered.join(", ")))
        }
        GenericArgs::Parenthesized { inputs, output } => {
            let inputs = inputs
                .iter()
                .map(|ty| render_type_with_proofs(ty, index, paths, generics, future_proofs))
                .collect::<Result<Vec<_>, _>>()?;
            let output = output
                .as_ref()
                .map(|ty| render_type_with_proofs(ty, index, paths, generics, future_proofs))
                .transpose()?
                .map_or_else(String::new, |ty| format!(" -> {ty}"));
            Ok(format!("({}){output}", inputs.join(", ")))
        }
        GenericArgs::ReturnTypeNotation => {
            Err("return-type notation has no stable projection".to_owned())
        }
    }
}

// Rustdoc gives defining paths, sometimes through private modules. Inventory
// and native proofs must agree on the public owner. Match full paths only:
// e.g. core::range::Range and core::ops::range::Range are distinct types.
pub(super) fn public_standard_owner(path: &str) -> &str {
    match path {
        "alloc::borrow::Cow" => "std::borrow::Cow",
        "alloc::boxed::Box" => "std::boxed::Box",
        "alloc::collections::binary_heap::BinaryHeap" => "std::collections::BinaryHeap",
        "alloc::collections::btree::map::BTreeMap" => "std::collections::BTreeMap",
        "alloc::collections::btree::set::BTreeSet" => "std::collections::BTreeSet",
        "alloc::collections::linked_list::LinkedList" => "std::collections::LinkedList",
        "alloc::collections::vec_deque::VecDeque" => "std::collections::VecDeque",
        "alloc::rc::Rc" | "alloc::rcs::rc::Rc" => "std::rc::Rc",
        "alloc::rc::Weak" | "alloc::rcs::rc::Weak" => "std::rc::Weak",
        "alloc::string::String" => "std::string::String",
        "alloc::sync::Arc" | "alloc::rcs::arc::Arc" => "std::sync::Arc",
        "alloc::sync::Weak" | "alloc::rcs::arc::Weak" => "std::sync::Weak",
        "alloc::vec::Vec" => "std::vec::Vec",
        "core::cell::once::OnceCell" | "core::cell::OnceCell" => "std::cell::OnceCell",
        "core::future::future::Future" => "core::future::Future",
        "core::future::into_future::IntoFuture" => "core::future::IntoFuture",
        "core::future::ready::Ready" => "core::future::Ready",
        "core::io::error::Error" | "core::io::Error" | "std::io::error::Error" => "std::io::Error",
        "core::io::error::ErrorKind" | "core::io::ErrorKind" | "std::io::error::ErrorKind" => {
            "std::io::ErrorKind"
        }
        "core::mem::manually_drop::ManuallyDrop" | "core::mem::ManuallyDrop" => {
            "std::mem::ManuallyDrop"
        }
        "core::mem::maybe_uninit::MaybeUninit" | "core::mem::MaybeUninit" => {
            "std::mem::MaybeUninit"
        }
        "core::num::nonzero::NonZero" | "core::num::NonZero" => "std::num::NonZero",
        "core::ops::deref::Deref" | "core::ops::Deref" => "std::ops::Deref",
        "core::ops::deref::DerefMut" | "core::ops::DerefMut" => "std::ops::DerefMut",
        "core::ops::function::Fn" => "std::ops::Fn",
        "core::ops::function::FnMut" => "std::ops::FnMut",
        "core::ops::function::FnOnce" => "std::ops::FnOnce",
        "core::ops::range::Bound" => "core::ops::Bound",
        "core::ops::range::Range" => "core::ops::Range",
        "core::ops::range::RangeBounds" => "core::ops::RangeBounds",
        "core::ops::range::RangeFrom" => "core::ops::RangeFrom",
        "core::ops::range::RangeFull" => "core::ops::RangeFull",
        "core::ops::range::RangeInclusive" => "core::ops::RangeInclusive",
        "core::ops::range::RangeTo" => "core::ops::RangeTo",
        "core::ops::range::RangeToInclusive" => "core::ops::RangeToInclusive",
        "core::str::traits::FromStr" | "std::str::traits::FromStr" => "std::str::FromStr",
        "core::task::wake::Context" => "core::task::Context",
        "std::collections::hash::map::HashMap" => "std::collections::HashMap",
        "std::collections::hash::set::HashSet" => "std::collections::HashSet",
        "std::sync::poison::mutex::Mutex" => "std::sync::Mutex",
        "std::sync::poison::mutex::MutexGuard" => "std::sync::MutexGuard",
        "std::sync::poison::rwlock::RwLock" => "std::sync::RwLock",
        "std::sync::poison::rwlock::RwLockReadGuard" => "std::sync::RwLockReadGuard",
        "std::sync::poison::rwlock::RwLockWriteGuard" => "std::sync::RwLockWriteGuard",
        "std::sync::poison::PoisonError" => "std::sync::PoisonError",
        _ => terrane_ir_interop::standard::network_owner(path).unwrap_or(path),
    }
}

pub(super) fn canonicalize_rust_path(path: &str) -> String {
    let path = public_standard_owner(path);
    let mut canonical = path
        .strip_prefix("alloc::")
        .map_or_else(|| path.to_owned(), |path| format!("std::{path}"));
    normalize_shared_owner_path(&mut canonical);
    canonical
}

pub(super) fn render_resolved_path(
    path: &RustdocPath,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<String, String> {
    render_path_with_proofs(path, index, paths, generics, None)
}

pub(super) fn render_path_with_proofs(
    path: &RustdocPath,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<String, String> {
    let base = canonicalize_rust_path(&resolved_path_name(path, paths));
    let Some(arguments) = path.args.as_deref() else {
        return Ok(base);
    };
    match arguments {
        GenericArgs::AngleBracketed { args, constraints } => {
            let mut rendered = args
                .iter()
                .map(|argument| match argument {
                    GenericArg::Lifetime(lifetime) => Ok(lifetime.clone()),
                    GenericArg::Type(ty) => {
                        render_type_with_proofs(ty, index, paths, generics, future_proofs)
                    }
                    GenericArg::Const(constant) => Ok(constant.expr.clone()),
                    GenericArg::Infer => {
                        Err("inferred generic argument has no stable projection".to_owned())
                    }
                })
                .collect::<Result<Vec<_>, _>>()?;
            for constraint in constraints {
                let arguments = constraint
                    .args
                    .as_deref()
                    .map(|arguments| {
                        render_generic_arguments(arguments, index, paths, generics, future_proofs)
                    })
                    .transpose()?
                    .unwrap_or_default();
                rendered.push(associated::render_constraint(
                    constraint,
                    &arguments,
                    |ty| render_type_with_proofs(ty, index, paths, generics, future_proofs),
                    |bound| {
                        render_generic_bound_with_proofs(
                            bound,
                            &[],
                            index,
                            paths,
                            generics,
                            future_proofs,
                        )
                    },
                )?);
            }
            Ok(format!("{base}<{}>", rendered.join(", ")))
        }
        GenericArgs::Parenthesized { inputs, output } => {
            let inputs = inputs
                .iter()
                .map(|ty| render_type_with_proofs(ty, index, paths, generics, future_proofs))
                .collect::<Result<Vec<_>, _>>()?;
            let output = output
                .as_ref()
                .map(|ty| render_type_with_proofs(ty, index, paths, generics, future_proofs))
                .transpose()?
                .map_or_else(String::new, |ty| format!(" -> {ty}"));
            Ok(format!("{base}({}){output}", inputs.join(", ")))
        }
        GenericArgs::ReturnTypeNotation => {
            Err("return-type notation has no stable projection".to_owned())
        }
    }
}

pub(crate) fn instantiate_projected_container(template: &str, arguments: &[String]) -> String {
    let constructor = template
        .split_once('<')
        .map_or(template, |(constructor, _)| constructor);
    format!("{constructor}<{}>", arguments.join(", "))
}

pub(super) fn render_rust_type(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<String, String> {
    render_type_with_proofs(ty, index, paths, generics, None)
}

pub(super) fn render_type_with_proofs(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<String, String> {
    match ty {
        Type::ResolvedPath(path) => {
            render_path_with_proofs(path, index, paths, generics, future_proofs)
        }
        Type::Generic(name) => generics
            .get(name)
            .map(ProjectedType::rust_type)
            .ok_or_else(|| format!("unbounded generic `{name}`")),
        Type::Primitive(name) => Ok(match name.as_str() {
            "unit" => "()".to_owned(),
            "never" => "!".to_owned(),
            _ => name.clone(),
        }),
        Type::BorrowedRef {
            lifetime,
            is_mutable,
            type_,
        } => Ok(format!(
            "&{}{}{}",
            lifetime
                .as_deref()
                .map_or_default(|lifetime| format!("{lifetime} ")),
            if *is_mutable { "mut " } else { "" },
            render_type_with_proofs(type_, index, paths, generics, future_proofs)?
        )),
        Type::Tuple(types) => Ok(format!(
            "({})",
            types
                .iter()
                .map(|ty| render_type_with_proofs(ty, index, paths, generics, future_proofs))
                .collect::<Result<Vec<_>, _>>()?
                .join(", ")
        )),
        Type::Slice(type_) => Ok(format!(
            "[{}]",
            render_type_with_proofs(type_, index, paths, generics, future_proofs)?
        )),
        Type::Array { type_, len } => Ok(format!(
            "[{}; {len}]",
            render_type_with_proofs(type_, index, paths, generics, future_proofs)?
        )),
        Type::DynTrait(dynamic) => {
            let projected = project_dyn_interface(dynamic, index, paths, generics, future_proofs)?;
            Ok(projected.rust_type())
        }
        Type::ImplTrait(_) => Ok("_".to_owned()),
        Type::QualifiedPath { .. } => {
            let reference = Reference::of(ty).expect("associated reference");
            let Type::Generic(owner) = reference.base else {
                return Err("generic argument has no stable Rust type spelling".to_owned());
            };
            if reference.has_arguments {
                return Err("generic argument has no stable Rust type spelling".to_owned());
            }
            let name = reference.name;
            if owner == "Self" && generics.contains_key("__terrane_external_associated_bounds") {
                return generics
                    .get(&format!("Self::{name}"))
                    .map(ProjectedType::rust_type)
                    .ok_or_else(|| format!("unresolved associated type `Self::{name}`"));
            }
            if !generics.contains_key(owner) {
                return Err("generic argument has no stable Rust type spelling".to_owned());
            }
            if let Some(associated) = generics.get(&format!("{owner}::{name}")) {
                return Ok(associated.rust_type());
            }
            let concrete =
                render_type_with_proofs(reference.base, index, paths, generics, future_proofs)?;
            let trait_path = reference
                .trait_
                .map(|path| render_path_with_proofs(path, index, paths, generics, future_proofs))
                .transpose()?;
            Ok(reference.render(&concrete, trait_path.as_deref()))
        }
        _ => Err("generic argument has no stable Rust type spelling".to_owned()),
    }
}

pub(super) fn instantiated_type_name(short: &str, rust_path: &str) -> String {
    if rust_path.rsplit("::").next() == Some(short) {
        return short.to_owned();
    }
    if let Some(arguments) = outer_generic_arguments(rust_path) {
        let arguments = split_top_level_arguments(arguments)
            .into_iter()
            .map(descriptive_rust_identity)
            .collect::<Vec<_>>();
        if !arguments.is_empty() && arguments.iter().all(|argument| !argument.is_empty()) {
            return format!("{short}-of-{}", arguments.join("-and-"));
        }
    }
    let descriptive = descriptive_rust_identity(rust_path);
    if descriptive.is_empty() {
        format!("{short}-hash-h{:x}", Sha256::digest(rust_path.as_bytes()))
    } else {
        format!("{short}-from-{descriptive}")
    }
}

pub(super) fn instantiated_nominal_name(
    short: &str,
    rust_path: &str,
    arguments: &[ProjectedType],
) -> String {
    if !arguments.is_empty()
        && arguments
            .iter()
            .all(ProjectedType::is_concrete_terrane_numeric)
    {
        short.to_owned()
    } else if !arguments.is_empty() {
        let descriptive_arguments = arguments
            .iter()
            .map(descriptive_projected_argument)
            .collect::<Option<Vec<_>>>();
        if let Some(descriptive_arguments) = descriptive_arguments {
            format!("{short}-of-{}", descriptive_arguments.join("-and-"))
        } else {
            let identity = format!(
                "{rust_path}|{}",
                serde_json::to_string(arguments)
                    .expect("projected type arguments always serialize")
            );
            format!("{short}-hash-h{:x}", Sha256::digest(identity.as_bytes()))
        }
    } else {
        instantiated_type_name(short, rust_path)
    }
}

fn descriptive_projected_argument(argument: &ProjectedType) -> Option<String> {
    match argument {
        ProjectedType::Generic(_) | ProjectedType::Associated(_) => None,
        ProjectedType::Opaque { bounds, .. } => descriptive_opaque_bounds(bounds),
        _ if argument.contains_open_generic() => None,
        _ => {
            let name = descriptive_rust_identity(&argument.rust_type());
            (!name.is_empty()).then_some(name)
        }
    }
}

fn descriptive_opaque_bounds(bounds: &[String]) -> Option<String> {
    let mut names = Vec::new();
    for bound in bounds {
        let (trait_path, arguments) = bound
            .split_once('<')
            .map_or((bound.as_str(), None), |(path, arguments)| {
                (path, arguments.strip_suffix('>'))
            });
        let trait_name = trait_path.rsplit("::").next().unwrap_or(trait_path).trim();
        if !trait_name.is_empty() {
            names.push(trait_name.to_owned());
        }
        for argument in arguments.into_iter().flat_map(split_top_level_arguments) {
            let Some((_, value)) = argument.split_once('=') else {
                continue;
            };
            let value = descriptive_rust_identity(value);
            if let Some(short) = value.rsplit('-').next().filter(|short| !short.is_empty()) {
                names.push(short.to_owned());
            }
        }
    }
    names.dedup();
    (!names.is_empty()).then(|| names.join("-"))
}

fn outer_generic_arguments(path: &str) -> Option<&str> {
    let start = path.find('<')?;
    path.ends_with('>')
        .then(|| &path[start + 1..path.len() - 1])
}

fn split_top_level_arguments(arguments: &str) -> Vec<&str> {
    let mut depth = 0usize;
    let mut start = 0usize;
    let mut split = Vec::new();
    for (index, character) in arguments.char_indices() {
        match character {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                split.push(arguments[start..index].trim());
                start = index + 1;
            }
            _ => {}
        }
    }
    split.push(arguments[start..].trim());
    split
}
#[cfg(test)]
mod tests;
