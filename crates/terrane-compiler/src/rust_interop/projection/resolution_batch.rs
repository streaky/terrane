//! In-memory projection reuse after each root has resolved and fingerprinted its inputs.
use std::collections::VecDeque;
use std::io;
use std::path::Path;
use std::rc::Rc;

use serde_json::Value;

use super::Projection;
use super::artifacts::ARTIFACT_URL_ENV;
use super::history::{self, HistoryInventory};

// The serialized size bounds retained artifacts and serves as a proxy for the
// size of their decoded inventories. A batch may visit arbitrarily many roots.
const MAX_BYTES: usize = 32 * 1024 * 1024;
const MAX_ENTRIES: usize = 8;

#[derive(Default)]
pub(crate) struct ProjectionBatch {
    entries: VecDeque<Rc<PreparedProjection>>,
    bytes: usize,
    hits: usize,
    misses: usize,
}

pub(super) struct PreparedProjection {
    pub(super) projection: Projection,
    pub(super) bytes: Vec<u8>,
    pub(super) inventory: HistoryInventory,
    share_on_miss: bool,
}

impl PreparedProjection {
    pub(super) fn new(
        projection: &Projection,
        bytes: Vec<u8>,
        share_on_miss: bool,
    ) -> Option<Rc<Self>> {
        (bytes.len() <= MAX_BYTES).then(|| {
            Rc::new(Self {
                projection: projection.clone(),
                bytes,
                inventory: history::inventory(projection),
                share_on_miss,
            })
        })
    }
}

/// Ordinary archives are pinned by the resolved lock; path sources have already
/// been fingerprinted at their actual paths. Do not turn mutable vendored/git
/// sources or workspace-sensitive Cargo code into a new root's exact artifact.
pub(super) fn can_share_generated(
    metadata: &Value,
    local: &crate::cache_identity::LocalRustInputs,
    target: &str,
) -> bool {
    if Path::new(target)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
        || [
            ARTIFACT_URL_ENV,
            "RUSTC",
            "RUSTC_WRAPPER",
            "RUSTC_WORKSPACE_WRAPPER",
            "RUSTDOC",
        ]
        .iter()
        .any(|key| std::env::var_os(key).is_some_and(|value| !value.is_empty()))
    {
        return false;
    }
    let Ok(config) = serde_json::from_slice::<Value>(&local.configuration) else {
        return false;
    };
    if ["source", "paths", "env", "target"]
        .iter()
        .any(|key| config.get(key).is_some())
        || [
            "rustc",
            "rustc-wrapper",
            "rustc-workspace-wrapper",
            "rustdoc",
            "rustflags",
            "rustdocflags",
        ]
        .iter()
        .any(|key| config["build"].get(key).is_some())
    {
        return false;
    }
    let Some(workspace_manifest) = metadata["workspace_root"]
        .as_str()
        .map(|root| Path::new(root).join("Cargo.toml"))
    else {
        return false;
    };
    metadata["packages"].as_array().is_some_and(|packages| {
        packages.iter().all(|package| {
            let Some(manifest) = package["manifest_path"].as_str().map(Path::new) else {
                return false;
            };
            let source = &package["source"];
            let pinned_source = if source.is_null() {
                // Includes the synthetic workspace itself, whose manifest was
                // generated from the already hashed dependency declarations.
                manifest == workspace_manifest.as_path() || local.covers_manifest(manifest)
            } else {
                source.as_str().is_some_and(|source| {
                    source.starts_with("registry+") || source.starts_with("sparse+")
                }) && manifest
                    .parent()
                    .is_some_and(|root| root.join(".cargo-ok").is_file())
            };
            pinned_source
                && package["targets"].as_array().is_some_and(|targets| {
                    targets.iter().all(|target| {
                        target["kind"].as_array().is_some_and(|kinds| {
                            !kinds.iter().any(|kind| {
                                matches!(kind.as_str(), Some("custom-build" | "proc-macro"))
                            })
                        })
                    })
                })
        })
    })
}

impl ProjectionBatch {
    pub(crate) fn hits(&self) -> usize {
        self.hits
    }

    pub(crate) fn misses(&self) -> usize {
        self.misses
    }

    pub(super) fn remember(&mut self, prepared: Rc<PreparedProjection>) {
        if let Some(index) = self
            .entries
            .iter()
            .position(|entry| entry.projection.cache_identity == prepared.projection.cache_identity)
            && let Some(previous) = self.entries.remove(index)
        {
            self.bytes -= previous.bytes.len();
        }
        let size = prepared.bytes.len();
        while self.entries.len() >= MAX_ENTRIES || self.bytes + size > MAX_BYTES {
            let oldest = self
                .entries
                .pop_front()
                .expect("an admitted entry fits alone");
            self.bytes -= oldest.bytes.len();
        }
        self.bytes += size;
        self.entries.push_back(prepared);
    }

    /// Returns the validated projection and whether its artifact must be written in this root.
    pub(super) fn reuse(
        &mut self,
        identity: &str,
        on_disk: &io::Result<Vec<u8>>,
    ) -> Option<(Rc<PreparedProjection>, bool)> {
        let hit = self
            .entries
            .iter()
            .find(|entry| entry.projection.cache_identity == identity)
            .and_then(|prepared| match on_disk {
                // The entire artifact must match, not just its header: the content hash doesn't
                // cover all fields, and a different root's cache may have different provenance.
                Ok(bytes) if prepared.bytes == *bytes => Some((Rc::clone(prepared), false)),
                // Never propagate a projection merely because a root accepted it from disk.
                // Only an artifact generated in this batch can fill an empty peer root; also
                // leave any configured published-artifact resolution authoritative on misses.
                Err(error)
                    if error.kind() == io::ErrorKind::NotFound
                        && prepared.share_on_miss
                        && std::env::var_os(ARTIFACT_URL_ENV).is_none() =>
                {
                    Some((Rc::clone(prepared), true))
                }
                _ => None,
            });
        if hit.is_some() {
            self.hits += 1;
        } else {
            self.misses += 1;
        }
        hit
    }
}
