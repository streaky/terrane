//! In-memory projection reuse after each root has resolved and fingerprinted its inputs.
use std::collections::VecDeque;
use std::rc::Rc;

use serde_json::Value;
use terrane_rust_analysis::cargo_graph::Metadata;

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
    lookups: usize,
}

pub(super) struct PreparedProjection {
    pub(super) projection: Projection,
    pub(super) bytes: Rc<Vec<u8>>,
    pub(super) inventory: HistoryInventory,
    share_on_miss: bool,
}

impl PreparedProjection {
    pub(super) fn new(
        projection: &Projection,
        bytes: Rc<Vec<u8>>,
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
    metadata: &Metadata,
    local: &crate::cache_identity::LocalRustInputs,
) -> bool {
    can_share_generated_with_env(metadata, local, |key| {
        std::env::var_os(key).is_some_and(|value| key == ARTIFACT_URL_ENV || !value.is_empty())
    })
}

fn can_share_generated_with_env(
    metadata: &Metadata,
    local: &crate::cache_identity::LocalRustInputs,
    env_is_set: impl FnMut(&str) -> bool,
) -> bool {
    if !portable_configuration_with_env(local, env_is_set) {
        return false;
    }
    let workspace_manifest = metadata.workspace_root.join("Cargo.toml");
    metadata.packages.iter().all(|package| {
        let pinned_source = if package.source.is_none() {
            package.manifest_path == workspace_manifest
                || local.covers_manifest(&package.manifest_path)
        } else {
            package.is_registry_archive()
        };
        pinned_source
            && !package.targets.iter().any(|target| {
                target
                    .kind
                    .iter()
                    .any(|kind| matches!(kind.as_str(), "custom-build" | "proc-macro"))
            })
    })
}

pub(super) fn portable_configuration(local: &crate::cache_identity::LocalRustInputs) -> bool {
    portable_configuration_with_env(local, |key| {
        std::env::var_os(key).is_some_and(|value| key == ARTIFACT_URL_ENV || !value.is_empty())
    })
}

fn portable_configuration_with_env(
    local: &crate::cache_identity::LocalRustInputs,
    env_is_set: impl FnMut(&str) -> bool,
) -> bool {
    if [
        ARTIFACT_URL_ENV,
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
        "RUSTDOC",
        "TERRANE_SCCACHE",
    ]
    .into_iter()
    .any(env_is_set)
    {
        return false;
    }
    let Ok(config) = serde_json::from_slice::<Value>(&local.configuration) else {
        return false;
    };
    // A target runner only launches finished programs (including our test
    // harnesses). It cannot affect Rustdoc generation. Keep the whole config
    // in the identity and veto all other target overrides as before.
    let target_overrides = config.get("target").is_some_and(|targets| {
        targets.as_object().is_none_or(|targets| {
            targets.values().any(|settings| {
                settings
                    .as_object()
                    .is_none_or(|table| table.keys().any(|key| key != "runner"))
            })
        })
    });
    !target_overrides
        && ["source", "paths", "env"]
            .iter()
            .all(|key| config.get(key).is_none())
        && [
            "rustc",
            "rustc-wrapper",
            "rustc-workspace-wrapper",
            "rustdoc",
            "rustflags",
            "rustdocflags",
        ]
        .iter()
        .all(|key| config["build"].get(key).is_none())
}

/// An incompatible header must go through ordinary local recovery, not
/// installation from another root. I/O errors are handled before lookup.
pub(super) fn local_match(identity: &str, on_disk: Option<&[u8]>) -> Option<bool> {
    match on_disk {
        Some(bytes) => serde_json::from_slice::<ProjectionCacheIdentity<'_>>(bytes)
            .ok()
            .map(|header| header.cache_identity == identity),
        None => Some(false),
    }
}

impl ProjectionBatch {
    pub(crate) fn hits(&self) -> usize {
        self.hits
    }

    pub(crate) fn misses(&self) -> usize {
        self.lookups - self.hits
    }

    // One lookup per resolution, including a cold or corrupt managed slot.
    // An exclusive recheck after waiting for another producer is not a new lookup.
    pub(super) fn begin_lookup(&mut self) {
        self.lookups += 1;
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
        on_disk: Option<&[u8]>,
        allow_install: bool,
    ) -> Option<(Rc<PreparedProjection>, bool)> {
        let hit = self
            .entries
            .iter()
            .find(|entry| entry.projection.cache_identity == identity)
            .and_then(|prepared| {
                // The entire artifact must match, not just its header: the content hash doesn't
                // cover all fields, and a different root's cache may have different provenance.
                if on_disk == Some(prepared.bytes.as_slice()) {
                    return Some((Rc::clone(prepared), false));
                }
                // Only a portable producer and a portable destination may
                // fill an unmanaged miss. Managed slots verify their own bytes.
                (prepared.share_on_miss && allow_install).then(|| (Rc::clone(prepared), true))
            });
        if hit.is_some() {
            self.hits += 1;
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
        let metadata: Metadata = serde_json::from_value(json!({
            "workspace_root": "/workspace",
            "resolve": {"root": "workspace", "nodes": []},
            "packages": [{
                "id": "workspace", "name": "workspace", "version": "0.1.0", "metadata": null,
                "manifest_path": "/workspace/Cargo.toml",
                "source": null,
                "targets": [{"name": "workspace", "kind": ["lib"]}]
            }]
        }))
        .unwrap();
        let mut local = LocalRustInputs::default();
        local.configuration.extend_from_slice(b"{}");
        let no_overrides = |_: &str| false;
        assert!(can_share_generated_with_env(
            &metadata,
            &local,
            no_overrides
        ));
        for variable in [
            ARTIFACT_URL_ENV,
            "RUSTC",
            "RUSTC_WRAPPER",
            "RUSTC_WORKSPACE_WRAPPER",
            "RUSTDOC",
            "TERRANE_SCCACHE",
        ] {
            assert!(
                !can_share_generated_with_env(&metadata, &local, |key| key == variable),
                "{variable}"
            );
        }
        for config in [
            json!({"source": {"crates-io": {"replace-with": "vendor"}}}),
            json!({"paths": ["overrides"]}),
            json!({"env": {"GENERATED_API": "enabled"}}),
            json!({"target": {"x86_64-unknown-linux-gnu": {"rustflags": ["--cfg=feature_a"]}}}),
            json!({"target": {"cfg(unix)": {"runner": "launch", "linker": "custom-ld"}}}),
            json!({"build": {"rustflags": ["--cfg=feature_a"]}}),
            json!({"build": {"rustdocflags": ["--cfg=feature_a"]}}),
            json!({"build": {"rustc": "custom-rustc"}}),
            json!({"build": {"rustc-wrapper": "wrapper"}}),
            json!({"build": {"rustc-workspace-wrapper": "workspace-wrapper"}}),
            json!({"build": {"rustdoc": "custom-rustdoc"}}),
        ] {
            local.configuration = serde_json::to_vec(&config).unwrap();
            assert!(
                !can_share_generated_with_env(&metadata, &local, no_overrides),
                "{config}"
            );
        }
        local.configuration = b"{}".to_vec();
        let mut proc_macro = metadata;
        proc_macro.packages[0].targets[0].kind = vec!["proc-macro".to_owned()];
        assert!(!can_share_generated_with_env(
            &proc_macro,
            &local,
            no_overrides
        ));
    }
}
