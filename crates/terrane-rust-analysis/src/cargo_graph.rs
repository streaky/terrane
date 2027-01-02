//! The part of Cargo's locked metadata shared by projection and native surveys.
//! Keep opaque package IDs and the graph Cargo resolved, not manifest requirements.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize)]
pub struct Metadata {
    pub packages: Vec<MetadataPackage>,
    pub resolve: MetadataResolve,
    pub workspace_root: PathBuf,
}

#[derive(Default, Deserialize)]
pub struct MetadataResolve {
    pub root: Option<String>,
    pub nodes: Vec<MetadataNode>,
}

// Rustdoc fingerprints the complete resolution node. Keep Cargo's additional
// fields and the canonical key order used by serde_json::Value, including every
// dependency kind and target condition, without interpreting cfg expressions.
#[derive(Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct MetadataNode {
    pub dependencies: Vec<String>,
    pub deps: Vec<MetadataEdge>,
    pub features: Vec<String>,
    pub id: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct MetadataEdge {
    pub dep_kinds: Vec<DependencyKind>,
    pub name: String,
    pub pkg: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Deserialize, Eq, PartialEq, Serialize)]
pub struct DependencyKind {
    pub kind: Option<String>,
    pub target: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct MetadataPackage {
    pub id: String,
    pub name: String,
    pub version: String,
    pub source: Option<String>,
    pub manifest_path: PathBuf,
    pub targets: Vec<MetadataTarget>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct MetadataTarget {
    pub name: String,
    pub kind: Vec<String>,
}

impl MetadataPackage {
    #[must_use]
    pub fn library_name(&self) -> Option<&str> {
        self.targets
            .iter()
            .find(|target| target.is_library())
            .map(|target| target.name.as_str())
    }

    /// Only an unpacked, checksum-pinned registry archive is immutable. Git,
    /// path and vendored sources still require local content fingerprints.
    #[must_use]
    pub fn is_registry_archive(&self) -> bool {
        self.source
            .as_deref()
            .is_some_and(|source| source.starts_with("registry+") || source.starts_with("sparse+"))
            && self
                .manifest_path
                .parent()
                .is_some_and(|root| root.join(".cargo-ok").is_file())
    }
}

impl MetadataTarget {
    #[must_use]
    pub fn is_library(&self) -> bool {
        self.kind.iter().any(|kind| {
            matches!(
                kind.as_str(),
                "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "proc-macro"
            )
        })
    }
}

/// Build the borrowed indexes once, only when discovery needs to follow edges.
/// Cache hits and local source fingerprinting only need the metadata itself.
pub struct Graph<'a> {
    pub root: Option<&'a str>,
    pub packages: BTreeMap<&'a str, &'a MetadataPackage>,
    pub nodes: BTreeMap<&'a str, &'a MetadataNode>,
}

impl Metadata {
    #[must_use]
    pub fn graph(&self) -> Graph<'_> {
        Graph {
            root: self.resolve.root.as_deref(),
            packages: self
                .packages
                .iter()
                .map(|package| (package.id.as_str(), package))
                .collect(),
            nodes: self
                .resolve
                .nodes
                .iter()
                .map(|node| (node.id.as_str(), node))
                .collect(),
        }
    }
}

impl<'a> Graph<'a> {
    /// The full resolved closure, including host/build dependencies.
    /// A dangling edge still identifies the package missing from a fingerprint.
    #[must_use]
    pub fn closure<'g>(&'g self, root: &'g str) -> BTreeSet<&'g str> {
        let Ok(closure) = self.try_closure(root, |_, _| Ok::<(), std::convert::Infallible>(()));
        closure
    }

    /// Visit each resolved ID once in Cargo's edge order. Rustdoc fingerprints
    /// depend on this order and must include host and target edges alike.
    ///
    /// # Errors
    /// Returns the first visitor error, e.g. a missing resolution node.
    pub fn try_closure<'g, E>(
        &'g self,
        root: &'g str,
        mut visit: impl FnMut(&str, Option<&'a MetadataNode>) -> Result<(), E>,
    ) -> Result<BTreeSet<&'g str>, E> {
        let mut seen = BTreeSet::new();
        let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            if seen.insert(id) {
                let node = self.nodes.get(id).copied();
                visit(id, node)?;
                if let Some(node) = node {
                    pending.extend(node.dependencies.iter().map(String::as_str));
                }
            }
        }
        Ok(seen)
    }
}

#[derive(Deserialize)]
pub struct CargoLock {
    pub package: Vec<LockPackage>,
}

#[derive(Deserialize)]
pub struct LockPackage {
    pub name: String,
    pub version: String,
    pub source: Option<String>,
    pub checksum: Option<String>,
}
