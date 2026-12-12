//! Resolved Cargo inputs carried from projection into generated native workspaces.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) struct DependencySnapshot {
    pub(crate) lock: String,
    pub(crate) local_manifests: BTreeSet<LocalManifest>,
    pub(crate) build_identity: String,
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd, serde::Deserialize, serde::Serialize)]
pub(crate) struct LocalManifest {
    pub(crate) name: String,
    pub(crate) version: String,
    pub(crate) manifest_path: PathBuf,
}

pub(crate) fn local_manifests(
    metadata: &serde_json::Value,
) -> Result<BTreeSet<LocalManifest>, String> {
    let root = metadata["resolve"]["root"]
        .as_str()
        .ok_or("resolved Cargo metadata has no root package")?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or("resolved Cargo metadata has no packages")?;
    let field = |package: &serde_json::Value, key: &str| {
        package[key]
            .as_str()
            .ok_or_else(|| format!("resolved Cargo package is missing `{key}`"))
            .map(str::to_owned)
    };
    packages
        .iter()
        .filter(|package| package["source"].is_null() && package["id"].as_str() != Some(root))
        .map(|package| {
            let path = package["manifest_path"]
                .as_str()
                .ok_or("resolved Cargo package is missing `manifest_path`")?;
            let manifest_path = Path::new(path).canonicalize().map_err(|error| {
                format!("cannot canonicalize local Cargo manifest `{path}`: {error}")
            })?;
            Ok(LocalManifest {
                name: field(package, "name")?,
                version: field(package, "version")?,
                manifest_path,
            })
        })
        .collect()
}
