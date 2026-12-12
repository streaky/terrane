//! Content identities shared by compiler and native projection caches.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cache_io::HashWriter;

pub(crate) const COMPILER: &str = env!("TERRANE_COMPILER_CACHE_ID");

/// Query effective Cargo configuration, including includes and overrides.
/// Cargo gates this read-only command on nightly even when validating a cache hit.
pub(crate) fn cargo_config_command(workspace: &Path) -> Command {
    let mut command = Command::new("rustup");
    command
        .args(["run", crate::RUSTDOC_TOOLCHAIN, "cargo"])
        .env("RUSTUP_AUTO_INSTALL", "0")
        .args(["-Z", "unstable-options", "config", "get"])
        .current_dir(workspace);
    command
}

/// Inputs sampled together for projection and Rustdoc caching.
#[cfg_attr(test, derive(Default))]
pub(crate) struct LocalRustInputs {
    pub(crate) identity: String,
    pub(crate) configuration: Vec<u8>,
    manifests: Vec<PathBuf>,
}

impl LocalRustInputs {
    pub(crate) fn covers_manifest(&self, manifest: &Path) -> bool {
        self.manifests
            .binary_search_by(|path| path.as_path().cmp(manifest))
            .is_ok()
    }

    pub(crate) fn use_resolved_metadata(
        &mut self,
        metadata: &serde_json::Value,
    ) -> Result<(), String> {
        let manifests = mutable_rust_manifests(metadata)?;
        if self.manifests != manifests {
            self.identity = local_source_identity(&self.configuration, &manifests)?;
            self.manifests = manifests;
        }
        Ok(())
    }
}

pub(crate) fn local_rust_sources(workspace: &Path) -> Result<String, String> {
    Ok(local_rust_inputs(workspace)?.identity)
}

/// Hash local package contents, excluding Cargo outputs and compiler/VCS bookkeeping.
/// Cargo's package include/exclude rules do not cover all build-script input files, so
/// other directories remain conservatively included; large path dependencies cost more.
pub(crate) fn local_rust_inputs(workspace: &Path) -> Result<LocalRustInputs, String> {
    let manifest = workspace
        .join("Cargo.toml")
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let output = Command::new("cargo")
        .env("RUSTUP_AUTO_INSTALL", "0")
        .args([
            "metadata",
            "--offline",
            "--locked",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(&manifest)
        .current_dir(workspace)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "cannot fingerprint local Rust dependencies: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
    local_rust_inputs_from_metadata(workspace, &metadata)
}

pub(crate) fn local_rust_inputs_from_metadata(
    workspace: &Path,
    metadata: &serde_json::Value,
) -> Result<LocalRustInputs, String> {
    let manifests = mutable_rust_manifests(metadata)?;
    // Hash effective configuration, including included config files and environment overrides.
    let configuration = cargo_config_command(workspace)
        .args(["--format", "json"])
        .output()
        .map_err(|error| format!("cannot query Cargo configuration: {error}"))?;
    if !configuration.status.success() {
        return Err(format!(
            "cannot fingerprint Cargo configuration: {}; if the pinned projection toolchain is missing, run `terrane toolchain install`",
            String::from_utf8_lossy(&configuration.stderr).trim()
        ));
    }
    let identity = local_source_identity(&configuration.stdout, &manifests)?;
    Ok(LocalRustInputs {
        identity,
        configuration: configuration.stdout,
        manifests,
    })
}

fn mutable_rust_manifests(metadata: &serde_json::Value) -> Result<Vec<PathBuf>, String> {
    // Virtual workspaces have no root package: fingerprint every local member.
    let root = metadata["resolve"]["root"].as_str();
    let packages = metadata["packages"]
        .as_array()
        .ok_or("Cargo metadata has no packages")?;
    let mut manifests = packages
        .iter()
        .filter(|package| root.is_none_or(|id| package["id"].as_str() != Some(id)))
        .filter_map(|package| {
            let path = Path::new(package["manifest_path"].as_str()?);
            let directory = path.parent()?;
            let archive = package["source"].as_str().is_some_and(|source| {
                source.starts_with("registry+") || source.starts_with("sparse+")
            }) && directory.join(".cargo-ok").is_file();
            (!archive).then(|| path.to_path_buf())
        })
        .collect::<Vec<_>>();
    manifests.sort();
    Ok(manifests)
}

fn local_source_identity(configuration: &[u8], manifests: &[PathBuf]) -> Result<String, String> {
    let mut hash = HashWriter::new();
    hash.part(configuration);
    let mut visited = BTreeSet::new();
    for path in manifests {
        let parent = path.parent().ok_or("local Rust manifest has no parent")?;
        tree(&mut hash, parent, &mut visited)?;
    }
    Ok(hash.finish_hex())
}

pub(crate) fn tree(
    hash: &mut HashWriter,
    root: &Path,
    visited: &mut BTreeSet<PathBuf>,
) -> Result<(), String> {
    if !visited.insert(root.canonicalize().map_err(|error| error.to_string())?) {
        return Ok(());
    }
    hash.part(root.as_os_str().as_encoded_bytes());
    let mut paths = fs::read_dir(root)
        .map_err(|error| error.to_string())?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|error| error.to_string())?;
    paths.sort();
    for path in paths {
        if matches!(
            path.file_name().and_then(|name| name.to_str()),
            Some("target" | ".git" | ".trn")
        ) {
            continue;
        }
        if path.is_dir() {
            tree(hash, &path, visited)?;
        } else {
            hash.part(path.as_os_str().as_encoded_bytes());
            let content =
                fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
            hash.part(&content);
        }
    }
    Ok(())
}
