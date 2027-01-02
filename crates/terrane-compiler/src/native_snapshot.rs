//! Resolved Cargo inputs carried from projection into generated native workspaces.
use std::collections::BTreeSet;
use std::path::PathBuf;

use terrane_rust_analysis::cargo_graph::Metadata;

#[derive(Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) struct DependencySnapshot {
    pub(crate) lock: String,
    pub(crate) local_manifests: BTreeSet<LocalManifest>,
    pub(crate) build_identity: String,
    /// Base Cargo inputs when adding direct owner aliases left all dependencies intact.
    /// Otherwise only the final, fully bound build is compatible.
    pub(crate) shared_probe_inputs: Option<String>,
    /// A placement hint for Cargo, never the artifact or proof identity.
    pub(crate) placement: crate::shared_cache::overlap::Placement,
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd, serde::Deserialize, serde::Serialize)]
pub(crate) struct LocalManifest {
    pub(crate) name: String,
    pub(crate) version: String,
    pub(crate) manifest_path: PathBuf,
}

pub(crate) fn local_manifests(metadata: &Metadata) -> Result<BTreeSet<LocalManifest>, String> {
    let root = metadata
        .resolve
        .root
        .as_deref()
        .ok_or("resolved Cargo metadata has no root package")?;
    metadata
        .packages
        .iter()
        .filter(|package| package.source.is_none() && package.id != root)
        .map(|package| {
            let manifest_path = package.manifest_path.canonicalize().map_err(|error| {
                format!(
                    "cannot canonicalize local Cargo manifest `{}`: {error}",
                    package.manifest_path.display()
                )
            })?;
            Ok(LocalManifest {
                name: package.name.clone(),
                version: package.version.clone(),
                manifest_path,
            })
        })
        .collect()
}
