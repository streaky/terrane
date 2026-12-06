//! In-memory projection reuse after each root has resolved and fingerprinted its inputs.
use std::collections::VecDeque;
use std::io;
use std::path::Path;
use std::rc::Rc;

use serde_json::Value;

use super::Projection;
use super::artifacts::{ARTIFACT_URL_ENV, ProjectionCacheIdentity};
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
    can_share_generated_with_env(metadata, local, target, |key| {
        std::env::var_os(key).is_some_and(|value| !value.is_empty())
    })
}

fn can_share_generated_with_env(
    metadata: &Value,
    local: &crate::cache_identity::LocalRustInputs,
    target: &str,
    env_is_set: impl FnMut(&str) -> bool,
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
        .into_iter()
        .any(env_is_set)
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
            .and_then(|prepared| {
                // The entire artifact must match, not just its header: the content hash doesn't
                // cover all fields, and a different root's cache may have different provenance.
                if on_disk.as_ref().is_ok_and(|bytes| prepared.bytes == *bytes) {
                    return Some((Rc::clone(prepared), false));
                }
                // Only locally generated artifacts may fill misses. Leave any configured
                // published-artifact lookup authoritative.
                if !prepared.share_on_miss || std::env::var_os(ARTIFACT_URL_ENV).is_some() {
                    return None;
                }
                // A readable stale header is a miss. A matching or unreadable header
                // must still take the normal disk path.
                let miss = match on_disk {
                    Ok(bytes) => serde_json::from_slice::<ProjectionCacheIdentity<'_>>(bytes)
                        .is_ok_and(|header| header.cache_identity != identity),
                    Err(error) => error.kind() == io::ErrorKind::NotFound,
                };
                miss.then(|| (Rc::clone(prepared), true))
            });
        if hit.is_some() {
            self.hits += 1;
        } else {
            self.misses += 1;
        }
        hit
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::cache_identity::LocalRustInputs;

    #[test]
    fn batch_rejects_host_overrides() {
        let metadata = json!({
            "workspace_root": "/workspace",
            "packages": [{
                "manifest_path": "/workspace/Cargo.toml",
                "source": null,
                "targets": [{"kind": ["lib"]}]
            }]
        });
        let mut local = LocalRustInputs::default();
        local.configuration.extend_from_slice(b"{}");
        let triple = "x86_64-unknown-linux-gnu";
        let no_overrides = |_: &str| false;
        assert!(can_share_generated_with_env(
            &metadata,
            &local,
            triple,
            no_overrides
        ));
        assert!(!can_share_generated_with_env(
            &metadata,
            &local,
            "/workspace/custom-target.json",
            no_overrides
        ));
        for variable in [
            ARTIFACT_URL_ENV,
            "RUSTC",
            "RUSTC_WRAPPER",
            "RUSTC_WORKSPACE_WRAPPER",
            "RUSTDOC",
        ] {
            assert!(
                !can_share_generated_with_env(&metadata, &local, triple, |key| key == variable),
                "{variable}"
            );
        }
        for config in [
            json!({"source": {"crates-io": {"replace-with": "vendor"}}}),
            json!({"paths": ["overrides"]}),
            json!({"env": {"GENERATED_API": "enabled"}}),
            json!({"target": {"x86_64-unknown-linux-gnu": {"rustflags": ["--cfg=feature_a"]}}}),
            json!({"build": {"rustflags": ["--cfg=feature_a"]}}),
            json!({"build": {"rustdocflags": ["--cfg=feature_a"]}}),
            json!({"build": {"rustc": "custom-rustc"}}),
            json!({"build": {"rustc-wrapper": "wrapper"}}),
            json!({"build": {"rustc-workspace-wrapper": "workspace-wrapper"}}),
            json!({"build": {"rustdoc": "custom-rustdoc"}}),
        ] {
            local.configuration = serde_json::to_vec(&config).unwrap();
            assert!(
                !can_share_generated_with_env(&metadata, &local, triple, no_overrides),
                "{config}"
            );
        }
        local.configuration = b"{}".to_vec();
        let mut proc_macro = metadata;
        proc_macro["packages"][0]["targets"][0]["kind"] = json!(["proc-macro"]);
        assert!(!can_share_generated_with_env(
            &proc_macro,
            &local,
            triple,
            no_overrides
        ));
    }
}
