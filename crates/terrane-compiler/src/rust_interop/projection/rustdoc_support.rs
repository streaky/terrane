use std::collections::BTreeMap;

use terrane_ir_interop::futures::{BOX_FUTURE_PATH, is_box_future_alias};
use terrane_ir_interop::protocols::normalize_shared_owner_path;
use terrane_ir_interop::traits::declared_impls_of;
use terrane_ir_interop::variants::{Scalar, boundary_conversions};

use super::enum_payload::projected_extraction;
use super::{
    HashMap, Id, Item, ItemSummary, ProjectedBoundaryCapabilities, ProjectedEnumPayloadConversion,
    Receiver, RustdocPath, Type,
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
    declared_impls_of(impls, index, paths, expected)
        .next()
        .is_some()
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

pub(super) fn facade_projection_paths(
    defining_paths: &HashMap<Id, ItemSummary>,
    public_paths: &BTreeMap<String, String>,
) -> HashMap<Id, ItemSummary> {
    let mut paths = defining_paths.clone();
    for summary in paths.values_mut() {
        let defining = summary.path.join("::");
        if let Some(public) = public_paths.get(&defining) {
            rewrite_facade_projection_path(summary, public);
        }
    }
    paths
}

pub(super) fn rewrite_exact_projection_paths(
    paths: &mut HashMap<Id, ItemSummary>,
    exact: &BTreeMap<Id, String>,
) {
    for (id, public) in exact {
        if let Some(summary) = paths.get_mut(id) {
            rewrite_facade_projection_path(summary, public);
        }
    }
}

pub(super) fn rewrite_facade_projection_path(summary: &mut ItemSummary, public: &str) {
    // Keep the alias used by future classification separate from the
    // facade spelling. Genuine callable paths have their own IDs.
    if !is_box_future_alias(summary)
        && (summary.kind != rustdoc_types::ItemKind::TypeAlias || public != BOX_FUTURE_PATH)
    {
        summary.path = public.split("::").map(str::to_owned).collect();
    }
}

#[cfg(test)]
mod tests;
