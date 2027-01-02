//! A projected library can also be a dependency of generated runtime support.
//! Check the *generated* resolution before allowing two different projection
//! graphs into the same Cargo directory. In particular, distinguish code that
//! runs on the host from ordinary libraries consumed by the target.
use sha2::{Digest as _, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use terrane_rust_analysis::cargo_graph::{Graph, Metadata, MetadataPackage};

use crate::cache_io::HashWriter;
use crate::shared_cache::overlap::{Mixed, checksums, independent};

fn generated(
    root: &Path,
    contained: bool,
    configuration: &[u8; 32],
    verified: Option<Metadata>,
) -> Option<(HashWriter, Metadata, String)> {
    if super::generated_toolchain(root).as_deref() != Some(crate::BUILD_TOOLCHAIN) {
        return None;
    }
    // The generated role can have its own Cargo configuration, including
    // source replacements invisible from the projection workspace.
    let actual: [u8; 32] =
        Sha256::digest(crate::cache_identity::cargo_configuration(root).ok()?).into();
    if &actual != configuration {
        return None;
    }
    let metadata = if let Some(metadata) = verified {
        metadata
    } else {
        let output = super::run_workspace_cargo(
            root,
            root,
            root,
            &["metadata", "--format-version", "1", "--frozen"],
        )
        .ok()?;
        if !output.status.success() {
            return None;
        }
        serde_json::from_slice(&output.stdout).ok()?
    };
    let lock = fs::read_to_string(root.join("Cargo.lock")).ok()?;
    let manifest: toml::Value =
        toml::from_str(&fs::read_to_string(root.join("Cargo.toml")).ok()?).ok()?;
    let mut scope = HashWriter::new();
    scope.part(b"generated-native-v1");
    scope.part(crate::BUILD_TOOLCHAIN.as_bytes());
    scope.part(&[u8::from(contained)]);
    scope.part(
        terrane_rust_analysis::cargo_target_override()
            .as_deref()
            .unwrap_or_default()
            .as_bytes(),
    );
    scope.part(manifest.get("profile")?.to_string().as_bytes());
    Some((scope, metadata, lock))
}

pub(super) fn scope(root: &Path, contained: bool, configuration: &[u8; 32]) -> Option<HashWriter> {
    let (mut scope, metadata, lock) = generated(root, contained, configuration, None)?;
    host_inputs(&mut scope, &metadata.graph(), &lock, root)?;
    Some(scope)
}

pub(super) fn attach(
    root: &Path,
    plan: &Mixed,
    build: &mut terrane_rust_analysis::CargoBuild,
    profile: &str,
    verified: Option<Metadata>,
) -> std::io::Result<()> {
    // Support dependencies can add host code and change feature selection.
    // Never project the base graph's package partition onto a generated role.
    if let Some((scope, metadata, lock)) = generated(root, true, &plan.configuration, verified)
        && let Some(libraries) = independent(&metadata.graph(), &lock)
    {
        plan.attach(build, &scope, profile, Some(&libraries))?;
    }
    Ok(())
}

fn has_target(package: &MetadataPackage, kind: &str) -> bool {
    package
        .targets
        .iter()
        .any(|t| t.kind.iter().any(|k| k == kind))
}

fn host_inputs(scope: &mut HashWriter, graph: &Graph<'_>, lock: &str, root: &Path) -> Option<()> {
    let checksums = checksums(graph, lock)?;
    let workspace = graph.root?;
    let support = root.join("support");
    let mut pending = Vec::new();
    for (&id, package) in &graph.packages {
        let script = has_target(package, "custom-build");
        let proc_macro = has_target(package, "proc-macro");
        // A host program can already occur behind an inactive target edge
        // (e.g. serde_core's cfg(any()) pin of serde_derive). Also distinguish
        // a new consumer or an active edge to that same program.
        let node = graph.nodes.get(id)?;
        for edge in &node.deps {
            let child = graph.packages.get(edge.pkg.as_str())?;
            if has_target(child, "proc-macro") || has_target(child, "custom-build") {
                let owner = if package.source.is_some() {
                    id.as_bytes()
                } else {
                    package
                        .manifest_path
                        .strip_prefix(root)
                        .ok()?
                        .as_os_str()
                        .as_encoded_bytes()
                };
                scope.part(owner);
                serde_json::to_writer(&mut *scope, edge).ok()?;
            }
        }
        if package.source.is_none() {
            if script
                || proc_macro
                || (id != workspace && !package.manifest_path.starts_with(&support))
            {
                return None;
            }
            continue;
        }
        if !package.is_registry_archive() {
            return None;
        }
        let checksum = checksums.get(id)?;
        if proc_macro {
            pending.push(id);
        }
        if script {
            // Normal library dependencies are not linked into build.rs. Cargo
            // checks those separately, including the dependent library itself.
            scope.part(id.as_bytes());
            scope.part(checksum.as_bytes());
            serde_json::to_writer(&mut *scope, &node.features).ok()?;
            for edge in &node.deps {
                if edge
                    .dep_kinds
                    .iter()
                    .any(|kind| kind.kind.as_deref() == Some("build"))
                {
                    serde_json::to_writer(&mut *scope, edge).ok()?;
                    pending.push(edge.pkg.as_str());
                }
            }
        }
    }
    // Include every dependency of host programs once, even when it also has
    // target units. Metadata may overestimate; Cargo decides unit freshness.
    let mut seen = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if seen.insert(id) {
            let node = graph.nodes.get(id)?;
            scope.part(checksums.get(id)?.as_bytes());
            serde_json::to_writer(&mut *scope, node).ok()?;
            pending.extend(node.dependencies.iter().map(String::as_str));
        }
    }
    Some(())
}
