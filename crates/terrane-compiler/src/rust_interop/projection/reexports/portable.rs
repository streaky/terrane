//! Cargo metadata unions features across host and target units. Ask the
//! pinned Cargo for the actual single-document plan before omitting a root.
use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;
use terrane_rust_analysis::cargo_graph::MetadataPackage;

use super::{Containment, HashWriter, RustdocInputs, rustdoc_cargo};
use crate::compiler::cache;
use crate::shared_cache::{self, Kind};

#[derive(Deserialize)]
struct Plan {
    version: u32,
    roots: Vec<usize>,
    units: Vec<Value>,
}

fn archive<'a>(inputs: &RustdocInputs<'a>, id: &str) -> Option<&'a MetadataPackage> {
    let package = *inputs.graph.packages.get(id)?;
    if !package.is_registry_archive()
        || package.targets.iter().any(|t| {
            t.kind
                .iter()
                .any(|k| matches!(k.as_str(), "custom-build" | "proc-macro"))
        })
    {
        return None;
    }
    Some(package)
}

// The same selection from the same immutable resolution need not launch
// another planning process. This key only finds a previously observed plan;
// the portable document identity below still uses the actual selected units.
fn plan_base(inputs: &RustdocInputs<'_>, checksums: &BTreeMap<&str, String>) -> Option<String> {
    let root = inputs.graph.root?;
    let package = inputs.graph.packages.get(root)?;
    if package.name != "terrane_dependency_projection"
        || package.targets.iter().any(|target| !target.is_library())
    {
        return None;
    }
    let mut hash = HashWriter::new();
    hash.part(b"terrane-rustdoc-plans-v1");
    hash.part(inputs.shared_identity().ok()?.as_bytes());
    // Omit only the generated package's absolute path. The frozen manifest,
    // lock, effective configuration, environment and toolchain are included
    // above. Keep every direct alias and all registry paths and resolutions.
    for (&id, package) in &inputs.graph.packages {
        let node = inputs.graph.nodes.get(id)?;
        if id == root {
            serde_json::to_writer(&mut hash, &node.deps).ok()?;
        } else {
            if !package.is_registry_archive() {
                return None;
            }
            hash.part(checksums.get(id)?.as_bytes());
            hash.part(package.manifest_path.as_os_str().as_encoded_bytes());
            serde_json::to_writer(&mut hash, node).ok()?;
        }
    }
    Some(hash.finish_hex())
}

pub(super) fn fingerprint(
    inputs: &RustdocInputs<'_>,
    package: &str,
    library: &str,
    target: Option<&str>,
    containment: Containment,
    hidden: bool,
) -> Option<String> {
    let target = target?;
    if !inputs.portable_config
        || Path::new(target)
            .extension()
            .is_some_and(|ext| ext == "json")
    {
        return None;
    }
    archive(inputs, package)?;
    let checksums = inputs
        .checksums
        .get_or_init(|| {
            let lock = std::fs::read_to_string(inputs.workspace.join("Cargo.lock")).ok()?;
            crate::shared_cache::overlap::checksums(&inputs.graph, &lock)
        })
        .as_ref()?;
    let slot = inputs
        .plan_base
        .get_or_init(|| plan_base(inputs, checksums))
        .as_deref()
        .and_then(|base| {
            let mut hash = HashWriter::new();
            for part in [base, package, library, target] {
                hash.part(part.as_bytes());
            }
            hash.part(&[
                u8::from(containment == Containment::Enforced),
                u8::from(hidden),
            ]);
            let key = hash.finish_hex();
            let entry = shared_cache::lock(Kind::Rustdoc, base.as_bytes()).ok()?;
            let path = entry.path().join(format!("{key}.plan"));
            Some((entry, path, key))
        });
    if let Some((_, path, key)) = &slot
        && let Some(result) = cache::read_entry(path, key)
    {
        return result;
    }
    // A missing/unsupported plan only forfeits the optimization. Ordinary
    // generation remains responsible for reporting Cargo failures.
    let bytes = rustdoc_cargo(inputs, package, Some(target), containment, hidden, true).ok()?;
    let plan: Plan = serde_json::from_slice(&bytes).ok()?;
    let [root] = plan.roots.as_slice() else {
        return None;
    };
    let selected = plan.units.get(*root)?;
    if plan.version != 1
        || selected["pkg_id"] != package
        || selected["mode"] != "doc"
        || selected["target"]["name"] != library
        || selected["platform"] != target
    {
        return None;
    }
    let root = *root;
    let result = selected_fingerprint(inputs, checksums, plan, root, target);
    if let Some((_, path, key)) = &slot {
        // A verified plan containing host code also saves a query. An absent,
        // failed or unsupported plan never reaches this point.
        cache::write_entry(path, key, &result);
    }
    result
}

fn selected_fingerprint(
    inputs: &RustdocInputs<'_>,
    checksums: &BTreeMap<&str, String>,
    mut plan: Plan,
    root: usize,
    target: &str,
) -> Option<String> {
    // With neither host programs nor mutable sources, each dependency must
    // resolve to one target library. Reject multi-unit ambiguity. Replace
    // local array indices by opaque Cargo IDs, preserving aliases and all
    // other edge, feature, profile, source-path and target fields.
    let mut ordered = BTreeMap::new();
    let mut ids = Vec::with_capacity(plan.units.len());
    for (idx, unit) in plan.units.iter().enumerate() {
        let package = archive(inputs, unit["pkg_id"].as_str()?)?;
        let id = package.id.as_str();
        let source = Path::new(unit["target"]["src_path"].as_str()?);
        if unit["platform"] != target
            || !source.starts_with(package.manifest_path.parent()?)
            || !unit["profile"].is_object()
            || !unit["features"].is_array()
            || (idx != root && !matches!(unit["mode"].as_str()?, "check" | "build"))
            || ordered.insert(id, idx).is_some()
        {
            return None;
        }
        ids.push(id);
    }
    let mut hash = HashWriter::new();
    hash.part(b"terrane-rustdoc-units-v1");
    for (id, idx) in ordered {
        let unit = &mut plan.units[idx];
        for dep in unit.get_mut("dependencies")?.as_array_mut()? {
            let child = usize::try_from(dep["index"].as_u64()?).ok()?;
            dep["index"] = Value::from(*ids.get(child)?);
        }
        hash.part(checksums.get(id)?.as_bytes());
        serde_json::to_writer(&mut hash, unit).ok()?;
    }
    Some(hash.finish_hex())
}
