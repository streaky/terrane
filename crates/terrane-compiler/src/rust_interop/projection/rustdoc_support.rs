use terrane_ir_interop::variants::{Scalar, boundary_conversions};

use super::enum_payload::projected_extraction;
use super::{
    GenericArg, GenericArgs, GenericBound, GenericParamDefKind, HashMap, Id, Impl, Item, ItemEnum,
    ItemSummary, ProjectedBoundaryCapabilities, ProjectedEnumPayloadConversion, Receiver,
    RustdocPath, Type,
};
pub(super) fn descriptive_rust_identity(identity: &str) -> String {
    let mut words = identity
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty());
    let Some(first) = words.next() else {
        return String::new();
    };
    let mut result = if first.starts_with(|character: char| character.is_ascii_digit()) {
        format!("n{first}")
    } else {
        first.to_owned()
    };
    for word in words {
        result.push('-');
        if word.starts_with(|character: char| character.is_ascii_digit()) {
            result.push('n');
        }
        result.push_str(word);
    }
    result
}

pub(super) fn receiver_kind(
    ty: &Type,
    paths: &HashMap<Id, ItemSummary>,
) -> Result<Receiver, String> {
    use terrane_ir_interop::receiver::{NativeReceiver, classify};
    match classify(ty, paths) {
        Some(NativeReceiver::Consuming) => Ok(Receiver::Move),
        Some(NativeReceiver::Borrowed { mutable: false, .. }) => Ok(Receiver::Borrow),
        Some(NativeReceiver::Borrowed { mutable: true, .. }) => Ok(Receiver::MutableBorrow),
        Some(NativeReceiver::Boxed) => Ok(Receiver::BoxedMove),
        None => Err(
            "receiver is not plain `self`, `&self`, `&mut self`, or `self: Box<Self>`".to_owned(),
        ),
    }
}

pub(super) fn implementation_trait_path(
    trait_path: &RustdocPath,
    paths: &HashMap<Id, ItemSummary>,
) -> Option<(String, bool)> {
    let summary = paths.get(&trait_path.id)?;
    let path = summary.path.join("::");
    (!path.is_empty()).then_some((path, summary.crate_id == 0))
}

pub(super) fn implements_trait(
    impls: &[Id],
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    expected: &str,
) -> bool {
    impls.iter().any(|id| {
        let Some(Item {
            inner:
                ItemEnum::Impl(Impl {
                    trait_: Some(trait_),
                    ..
                }),
            ..
        }) = index.get(id)
        else {
            return false;
        };
        paths
            .get(&trait_.id)
            .is_some_and(|summary| summary.path.join("::") == expected)
    })
}

pub(super) fn implements_unconditionally_copy(
    impls: &[Id],
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    owner: Id,
    owner_parameters: &[rustdoc_types::GenericParamDef],
) -> bool {
    if owner_parameters.iter().any(|parameter| {
        !matches!(
            &parameter.kind,
            GenericParamDefKind::Lifetime { outlives } if outlives.is_empty()
        )
    }) {
        return false;
    }
    impls.iter().any(|id| {
        let Some(Item {
            inner:
                ItemEnum::Impl(implementation @ Impl {
                    trait_: Some(trait_),
                    ..
                }),
            ..
        }) = index.get(id)
        else {
            return false;
        };
        let Type::ResolvedPath(path) = &implementation.for_ else {
            return false;
        };
        if implementation.is_negative || path.id != owner {
            return false;
        }
        // Every owner lifetime must stay independent: `View<'static>` or
        // `Pair<'a, 'a>` is a specialization, not evidence for the whole family.
        let parameters = &implementation.generics.params;
        let arguments_are_lifetimes = match path.args.as_deref() {
            None => owner_parameters.is_empty() && parameters.is_empty(),
            Some(GenericArgs::AngleBracketed { args, constraints }) => {
                constraints.is_empty()
                    && args.len() == owner_parameters.len()
                    && parameters.len() == owner_parameters.len()
                    && args.iter().enumerate().all(|(index, argument)| {
                        let GenericArg::Lifetime(name) = argument else { return false };
                        parameters.iter().any(|parameter| parameter.name == *name)
                            && !args[..index].iter().any(|previous| {
                                matches!(previous, GenericArg::Lifetime(previous) if previous == name)
                            })
                    })
            }
            _ => false,
        };
        arguments_are_lifetimes
            && implementation.generics.where_predicates.is_empty()
            && implementation.generics.params.iter().all(|parameter| {
                matches!(
                    &parameter.kind,
                    GenericParamDefKind::Lifetime { outlives } if outlives.is_empty()
                )
            })
            && paths
                .get(&trait_.id)
                .is_some_and(|summary| summary.path.join("::") == "core::marker::Copy")
    })
}

/// Keep implementation-only shared-owner modules out of projected identities.
pub(super) fn normalize_shared_owner_path(path: &mut String) {
    let Some((root, remainder)) = path.split_once("::") else {
        return;
    };
    if !matches!(root, "alloc" | "std") {
        return;
    }
    let Some((module, item)) = remainder
        .strip_prefix("rcs::")
        .and_then(|path| path.split_once("::"))
    else {
        return;
    };
    let owner = item.split([':', '<']).next().unwrap_or(item);
    let public = match (module, owner) {
        ("arc", "Arc" | "Weak") => "sync",
        ("rc", "Rc" | "Weak") => "rc",
        _ => return,
    };
    let start = root.len() + 2;
    let end = start + "rcs::".len() + module.len();
    path.replace_range(start..end, public);
}

pub(super) fn resolved_path_name(path: &RustdocPath, paths: &HashMap<Id, ItemSummary>) -> String {
    let mut name = paths
        .get(&path.id)
        .map(|summary| summary.path.join("::"))
        .filter(|path| !path.is_empty())
        .unwrap_or_else(|| path.path.replace("crate::", ""));
    normalize_shared_owner_path(&mut name);
    name
}
pub(super) fn impl_trait_bounds(ty: &Type) -> Option<&[GenericBound]> {
    match ty {
        Type::ImplTrait(bounds) => Some(bounds),
        Type::BorrowedRef { type_, .. } => match type_.as_ref() {
            Type::ImplTrait(bounds) => Some(bounds),

            _ => None,
        },
        _ => None,
    }
}

pub(super) fn project_boundary_capabilities(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
) -> ProjectedBoundaryCapabilities {
    let conversions = boundary_conversions(ty, index, paths);
    ProjectedBoundaryCapabilities {
        string_constructor: conversions
            .from_string
            .then_some(ProjectedEnumPayloadConversion::Into),
        bytes_constructor: conversions
            .from_bytes
            .then_some(ProjectedEnumPayloadConversion::Into),
        string_extraction: conversions
            .to_string
            .map(|edge| projected_extraction(Scalar::String, edge)),
        bytes_extraction: conversions
            .to_bytes
            .map(|edge| projected_extraction(Scalar::Bytes, edge)),
    }
}

pub(super) fn resolved_name(ty: &Type, paths: &HashMap<Id, ItemSummary>) -> Option<String> {
    match ty {
        Type::ResolvedPath(path) => Some(resolved_path_name(path, paths)),
        _ => None,
    }
}
#[cfg(test)]
mod tests;
