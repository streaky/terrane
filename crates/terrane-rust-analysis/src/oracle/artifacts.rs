//! A graph identity alone cannot vouch for a build script or macro expansion.
//! Observe the library files Cargo actually selected for this check, including
//! fresh ones. Non-expanding type assertions consume the resulting metadata,
//! not the programs that produced it. Never infer success from a cached file.
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Component, Path};

use serde_json::Value;
use sha2::{Digest as _, Sha256};

use super::CargoBuild;

pub(super) struct Inputs<'a> {
    directory: &'a Path,
    mounts: BTreeMap<&'a Path, &'a Path>,
    units: Vec<[u8; 32]>,
    root: bool,
    incomplete: bool,
}

impl<'a> Inputs<'a> {
    pub(super) fn new(build: &'a CargoBuild) -> Self {
        let mounts = build
            .libraries
            .iter()
            .flat_map(|libraries| &libraries.paths)
            .map(|(src, dest)| (dest.as_path(), src.as_path()))
            .collect();
        Self {
            directory: &build.directory,
            mounts,
            units: Vec::new(),
            root: false,
            incomplete: false,
        }
    }

    pub(super) fn observe(&mut self, message: &Value, manifest: &Path) {
        if !self.incomplete && self.record(message, manifest).is_none() {
            self.incomplete = true;
        }
    }

    fn record(&mut self, message: &Value, manifest: &Path) -> Option<()> {
        let target = &message["target"];
        let [kind] = target["kind"].as_array()?.as_slice() else {
            return None;
        };
        let kind = kind.as_str()?;
        if Path::new(message["manifest_path"].as_str()?) == manifest {
            match kind {
                "bin" => (),
                "lib" if target["name"] == "terrane_dependency_projection" => self.root = true,
                _ => return None,
            }
            return Some(());
        }
        if kind == "custom-build" {
            return Some(());
        }
        let mut hash = Sha256::new();
        serde_json::to_writer(
            &mut hash,
            &(
                message["package_id"].as_str()?,
                target,
                message["profile"].as_object()?,
                message["features"].as_array()?,
            ),
        )
        .ok()?;
        let files = message["filenames"].as_array()?;
        if files.is_empty() {
            return None;
        }
        for file in files {
            let path = Path::new(file.as_str()?);
            let relative = path.strip_prefix(self.directory).ok()?;
            if !relative
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
            {
                return None;
            }
            // Cargo reports the path inside the sandbox. Read the leased file,
            // never a shadowed directory at that path on the host.
            let mounted = path
                .ancestors()
                .find_map(|base| Some(self.mounts.get(base)?.join(path.strip_prefix(base).ok()?)));
            let mut file = fs::File::open(mounted.as_deref().unwrap_or(path)).ok()?;
            let mut bytes = Sha256::new();
            if io::copy(&mut file, &mut bytes).ok()? == 0 {
                return None;
            }
            hash.update(relative.as_os_str().as_encoded_bytes());
            hash.update([0]);
            hash.update(bytes.finalize());
        }
        self.units.push(hash.finalize().into());
        Some(())
    }

    pub(super) fn finish(mut self, workspace: &Path) -> Option<[u8; 32]> {
        if self.incomplete
            || !self.root
            || self.units.is_empty()
            || fs::metadata(workspace.join("src/lib.rs")).ok()?.len() != 0
        {
            return None;
        }
        // Include the exact root edges, including any caller-only aliases.
        let mut hash = Sha256::new();
        for name in ["Cargo.toml", "Cargo.lock"] {
            hash.update(Sha256::digest(fs::read(workspace.join(name)).ok()?));
        }
        self.units.sort_unstable();
        for unit in self.units {
            hash.update(unit);
        }
        Some(hash.finalize().into())
    }
}
