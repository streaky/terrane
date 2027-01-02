//! Keep the working directory of one patched graph across source edits. This
//! never lets a different workspace use its private host programs or outputs.
use std::collections::{BTreeMap, BTreeSet};
use std::{fs, io};

use serde::{Deserialize, Serialize};
use terrane_rust_analysis::CargoBuild;
use terrane_rust_analysis::cargo_graph::Graph;

use crate::cache_io::{HashWriter, atomic_replace};

#[derive(Debug, Eq, PartialEq, Deserialize, Serialize)]
pub(super) struct PatchedGraph {
    shape: [u8; 32],
    affected: Vec<String>,
}

impl PatchedGraph {
    /// Use the actual role's resolution, including the generated support graph.
    /// Only source contents can vary within the lane. Keep all path packages
    /// and their reverse closure private, even across inactive target edges.
    pub(super) fn new(graph: &Graph<'_>, lock: &str) -> Option<Self> {
        // A registry graph can exceed the overlap roster limit. Its generated
        // root is local in every checkout, but does not make it a patched graph.
        let root = graph.root?;
        if !graph
            .packages
            .iter()
            .any(|(&id, package)| id != root && package.source.is_none())
        {
            return None;
        }
        let mut shape = HashWriter::new();
        shape.part(root.as_bytes());
        shape.part(lock.as_bytes());
        let mut parents = BTreeMap::<&str, Vec<&str>>::new();
        let mut pending = Vec::new();
        for (&id, package) in &graph.packages {
            if package.source.is_none() {
                if package.targets.iter().any(|target| {
                    target
                        .kind
                        .iter()
                        .any(|k| matches!(k.as_str(), "custom-build" | "proc-macro"))
                }) {
                    return None;
                }
                pending.push(id);
            } else if !package.is_registry_archive() {
                return None;
            }
            let node = *graph.nodes.get(id)?;
            shape.part(package.manifest_path.as_os_str().as_encoded_bytes());
            serde_json::to_writer(&mut shape, node).ok()?;
            for dependency in &node.dependencies {
                let (dependency, _) = graph.packages.get_key_value(dependency.as_str())?;
                parents.entry(dependency).or_default().push(id);
            }
        }
        let mut seen = BTreeSet::new();
        let mut affected = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if seen.insert(id) {
                affected.insert(graph.packages[id].name.as_str());
                if let Some(consumers) = parents.get(id) {
                    pending.extend_from_slice(consumers);
                }
            }
        }
        Some(Self {
            shape: shape.finish(),
            affected: affected.into_iter().map(str::to_owned).collect(),
        })
    }

    pub(super) fn lease(
        &self,
        scope: &HashWriter,
        profile: &str,
        revision: &str,
    ) -> io::Result<CargoBuild> {
        let mut key = scope.clone();
        key.part(b"private-patched-graph-v1");
        key.part(&self.shape);
        let build = super::super::native_build(key.finish_hex())?;
        // Cargo can miss edits with restored mtimes. Retire the affected units
        // under the lease before admitting a new content identity. After an
        // interruption a missing or mismatched marker repeats the retirement.
        let marker = build.directory.join("terrane-patch-revision");
        if !fs::read(&marker).is_ok_and(|saved| saved == revision.as_bytes()) {
            build.clear_packages(profile, &self.affected)?;
            atomic_replace(&marker, &build.directory, revision.as_bytes())?;
        }
        Ok(build)
    }
}
