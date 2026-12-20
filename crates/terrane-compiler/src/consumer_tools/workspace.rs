//! Writable build roots for tools exported by verified package trees.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::Package;
use crate::shared_cache::{self, Entry, Kind};

pub(super) struct Workspace {
    path: PathBuf,
    _lease: Entry,
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub(super) fn prepare(package: &mut Package) -> io::Result<Option<Workspace>> {
    let Some(source) =
        super::package_lease(package).and_then(|lease| lease.source_root(&package.root))
    else {
        return Ok(None);
    };
    // Even without native dependencies, compilation can publish a projection
    // inventory. Keep authored source paths, graph edges and action identities
    // on the verified originals; only the working root takes generated writes.
    let relative = package
        .root
        .strip_prefix(source)
        .expect("lease contains tool root");
    let mut key = b"source:".to_vec();
    key.extend_from_slice(package.root.as_os_str().as_encoded_bytes());
    let lease = shared_cache::read(Kind::Tool, &key)?;
    let path = reserve(lease.path())?;
    let workspace = Workspace {
        path,
        _lease: lease,
    };
    if package.rust_dependencies.is_empty() && package.consumer_configs.is_empty() {
        // Source units are already loaded; no Cargo projection or nested tool
        // needs a filesystem view of this provider to generate its outputs.
        package.root.clone_from(&workspace.path);
    } else {
        copy_tree(source, &workspace.path)?;
        package.root = workspace.path.join(relative);
    }
    Ok(Some(workspace))
}

// Prefer the same path on successive builds for Cargo and phase-cache identity.
// Never reuse an existing tree, wait on nested actions, or require an upgrade
// of the GC lease. A crashed build's directory retires with its cache entry.
fn reserve(parent: &Path) -> io::Result<PathBuf> {
    let mut index = 0;
    loop {
        let path = parent.join(format!("source-{index}"));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => index += 1,
            Err(error) => return Err(error),
        }
    }
}

fn copy_tree(source: &Path, target: &Path) -> io::Result<()> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let destination = target.join(entry.file_name());
        if kind.is_file() {
            fs::copy(entry.path(), destination)?;
        } else if kind.is_dir() && entry.file_name() != ".git" && entry.file_name() != ".trn" {
            fs::create_dir(&destination)?;
            copy_tree(&entry.path(), &destination)?;
        } else {
            return Err(io::Error::other(format!(
                "unexpected verified source entry `{}`",
                entry.path().display()
            )));
        }
    }
    Ok(())
}
