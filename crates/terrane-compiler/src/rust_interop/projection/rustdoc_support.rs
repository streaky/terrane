pub(super) use terrane_ir_interop::bounds::anonymous_argument as impl_trait_bounds;
use terrane_ir_interop::variants::{Scalar, boundary_conversions};

use super::enum_payload::projected_extraction;
use super::{
    HashMap, Id, Impl, Item, ItemEnum, ItemSummary, ProjectedBoundaryCapabilities,
    ProjectedEnumPayloadConversion, Receiver, RustdocPath, Type,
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
    let summary = terrane_ir_interop::traits::implementation_trait(trait_path, paths)?;
    Some((summary.path.join("::"), summary.crate_id == 0))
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

pub(super) use terrane_ir_interop::protocols::normalize_shared_owner_path;

pub(super) fn resolved_path_name(path: &RustdocPath, paths: &HashMap<Id, ItemSummary>) -> String {
    let mut name = paths
        .get(&path.id)
        .map(|summary| summary.path.join("::"))
        .filter(|path| !path.is_empty())
        .unwrap_or_else(|| path.path.replace("crate::", ""));
    normalize_shared_owner_path(&mut name);
    name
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

#[cfg(test)]
mod tests;
