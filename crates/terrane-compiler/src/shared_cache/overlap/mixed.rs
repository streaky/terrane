//! A mixed graph retains its normal graph-specific build. Only Cargo's
//! per-package directories for independent registry libraries are mounted
//! into it. Never put a script, macro, generated crate or a consumer of
//! their output in the second (exclusively leased) directory.
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use terrane_rust_analysis::CargoBuild;
use terrane_rust_analysis::cargo_graph::{Graph, Metadata};

use super::patches::PatchedGraph;
use super::{MAX_PACKAGES, Packages, checksums, select};
use crate::cache_io::HashWriter;

#[derive(Debug, Eq, PartialEq, Deserialize, Serialize)]
pub(crate) struct Mixed {
    pub(crate) configuration: [u8; 32],
    pub(crate) native_inputs: String,
    target: String,
    platform: String,
    libraries: Packages,
    patches: Option<PatchedGraph>,
}

impl Mixed {
    pub(crate) fn new(
        metadata: &Metadata,
        lock: &str,
        configuration: &[u8],
        target: &str,
        rustc: &str,
        native_inputs: &str,
        portable: bool,
    ) -> Option<Self> {
        let graph = metadata.graph();
        let libraries = independent(&graph, lock)?;
        let mut platform = HashWriter::new();
        platform.part(target.as_bytes());
        platform.part(rustc.as_bytes());
        Some(Self {
            configuration: Sha256::digest(configuration).into(),
            native_inputs: native_inputs.to_owned(),
            target: target.to_owned(),
            platform: platform.finish_hex(),
            libraries,
            patches: portable.then(|| PatchedGraph::new(&graph, lock)).flatten(),
        })
    }

    pub(crate) fn build(
        &self,
        prefix: &HashWriter,
        profile: &str,
        exact: String,
        generated: Option<(&Graph<'_>, &str)>,
    ) -> io::Result<CargoBuild> {
        // The generated workspace can select different dependencies and add
        // host programs. Its partition and private graph must both be its own.
        let generated_libraries;
        let generated_patches;
        let (libraries, patches) = if let Some((graph, lock)) = generated {
            let Some(selected) = independent(graph, lock) else {
                return super::super::native_build(exact);
            };
            generated_libraries = selected;
            generated_patches = self
                .patches
                .as_ref()
                .and_then(|_| PatchedGraph::new(graph, lock));
            (&generated_libraries, generated_patches.as_ref())
        } else {
            (&self.libraries, self.patches.as_ref())
        };
        let mut scope = prefix.clone();
        scope.part(b"terrane-mixed-libraries-v1");
        scope.part(&self.configuration);
        scope.part(self.platform.as_bytes());
        scope.part(profile.as_bytes());
        let mut build = if let Some(graph) = patches {
            graph.lease(&scope, profile, &exact)?
        } else {
            super::super::native_build(exact)?
        };
        // Only the pinned layouts are supported. No path from a cached
        // resolution may escape a Cargo package directory.
        if libraries.is_empty()
            || libraries.len() > MAX_PACKAGES
            || !component(profile)
            || !component(&self.target)
            || libraries.iter().any(|(key, name)| {
                key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) || !component(name)
            })
        {
            return Ok(build);
        }
        // Keys describe the complete dependency closure, not just a crate
        // name. Two incompatible closures can occupy distinct subdirectories.
        let Some(slot) = select(&scope.finish_hex(), libraries)? else {
            return Ok(build);
        };
        let shared = slot.build_directory()?;
        let mut mounts = Vec::with_capacity(libraries.len() * 2);
        for (target, kind) in [("", "host"), (self.target.as_str(), "target")] {
            let base = build.directory.join(target).join(profile).join("build");
            for (digest, name) in libraries {
                let source = shared.join(format!("{kind}-{digest}"));
                super::super::private_directory(&source)?;
                mounts.push((source, base.join(name)));
            }
        }
        build.mount_libraries(slot.into_guard(), mounts);
        Ok(build)
    }
}

fn component(value: &str) -> bool {
    Path::new(value)
        .file_name()
        .is_some_and(|name| name == value)
}

/// Cargo's directory boundary is the *package name*, not the ID. Exclude
/// all versions on a name collision with a private unit. The metadata union
/// can only veto reuse: even inactive or host-only edges participate here;
/// Cargo still selects and fingerprints the actual units within the directory.
fn independent(graph: &Graph<'_>, lock: &str) -> Option<Packages> {
    let checksums = checksums(graph, lock)?;
    let mut resolved = BTreeMap::new();
    let mut names = BTreeMap::<&str, Option<HashWriter>>::new();
    for (&id, package) in &graph.packages {
        let digest = closure_digest(graph, id, &checksums, &mut resolved);
        let group = names
            .entry(&package.name)
            .or_insert_with(|| Some(HashWriter::new()));
        match (group.as_mut(), digest) {
            (Some(hash), Some(digest)) => hash.part(&digest),
            _ => *group = None,
        }
    }
    Some(
        names
            .into_iter()
            .filter_map(|(name, hash)| Some((hash?.finish_hex(), name.to_owned())))
            .collect(),
    )
}

fn closure_digest<'a>(
    graph: &Graph<'a>,
    id: &'a str,
    checksums: &BTreeMap<&str, String>,
    resolved: &mut BTreeMap<&'a str, Option<[u8; 32]>>,
) -> Option<[u8; 32]> {
    if let Some(result) = resolved.get(id) {
        return *result;
    }
    // An unresolved edge or a cycle leaves the entire observing path private.
    resolved.insert(id, None);
    let package = graph.packages.get(id)?;
    if !package.is_registry_archive()
        || package.targets.iter().any(|t| {
            t.kind
                .iter()
                .any(|k| matches!(k.as_str(), "custom-build" | "proc-macro"))
        })
    {
        return None;
    }
    let node = *graph.nodes.get(id)?;
    let mut hash = HashWriter::new();
    hash.part(checksums.get(id)?.as_bytes());
    hash.part(package.manifest_path.as_os_str().as_encoded_bytes());
    serde_json::to_writer(&mut hash, node).ok()?;
    for dep in &node.dependencies {
        hash.part(&closure_digest(graph, dep, checksums, resolved)?);
    }
    let result = hash.finish();
    resolved.insert(id, Some(result));
    Some(result)
}
