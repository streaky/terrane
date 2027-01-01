//! Read-only accounting. Acquiring an ordinary cache entry here would populate
//! cold slots, refresh their ages and potentially launch a collection.
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, Read as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use sha2::{Digest as _, Sha256};

use super::super::{Kind, check_directory, references};
use super::{Inodes, Report, files};
use crate::rust_interop::projection::{recorded_key, workspace_proof_key};

fn slot(kind: Kind, key: &[u8]) -> String {
    format!("{}/{:x}", kind.name(), Sha256::digest(key))
}

fn measure(
    dir: &File,
    class: &'static str,
    report: &mut Report,
    inodes: &mut Inodes,
    depth: u8,
) -> io::Result<()> {
    if depth == 64 {
        return Err(io::Error::other("shared entry too deep"));
    }
    for name in files::names(dir)? {
        let child = files::handle(dir, Path::new(&name))?;
        let meta = child.metadata()?;
        if meta.is_dir() {
            measure(&child, class, report, inodes, depth + 1)?;
        } else if meta.is_file() && inodes.first(&meta) {
            report.shared.entry(class).or_default().1.add(&meta);
            report.referenced.add(&meta);
        }
    }
    Ok(())
}

fn inspect_slot(
    cache: &File,
    kind: Kind,
    digest: &str,
    report: &mut Report,
    inodes: &mut Inodes,
) -> io::Result<BTreeSet<String>> {
    let class = kind.name();
    let parent = files::handle(cache, Path::new(class))?;
    let directory = files::handle(&parent, Path::new(digest))?;
    for handle in [&parent, &directory] {
        let meta = handle.metadata()?;
        if !meta.is_dir() || !files::owned(&meta) || meta.mode() & 0o077 != 0 {
            return Err(io::Error::other("unsafe shared entry"));
        }
    }
    let marker = files::regular(&directory, Path::new(".lock"))?;
    marker.try_lock_shared()?;
    // If a collector already retired the slot, this handle is not a lease on
    // whatever has taken its place. Don't charge either directory.
    let current = files::handle(&parent, Path::new(digest))?;
    if files::identity(&current.metadata()?) != files::identity(&directory.metadata()?) {
        return Err(io::Error::other("retired slot"));
    }
    report.shared.entry(class).or_default().0 += 1;
    measure(&directory, class, report, inodes, 0)?;
    Ok(if kind == Kind::References {
        references::load(files::regular(&directory, Path::new(references::INDEX))?)
    } else {
        BTreeSet::new()
    })
}

pub(super) fn inspect(
    managed: &Path,
    local: Option<&File>,
    report: &mut Report,
    inodes: &mut Inodes,
) -> io::Result<()> {
    match check_directory(managed) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        result => result?,
    }
    let cache = File::open(managed)?;
    let project = &report.project;
    let key = project.as_os_str().as_encoded_bytes();
    let index = format!("{:x}", Sha256::digest(key));
    let workspace = project.join(".trn/dependencies");
    // Also find deterministic slots on pre-index checkouts and after eviction
    // of just the observations. Never run package resolution during inspection.
    let mut slots = BTreeSet::from([slot(Kind::Phase, key), slot(Kind::Reconciliation, key)]);
    for filename in ["oracle.json", "program-oracle.json"] {
        slots.insert(slot(
            Kind::Proof,
            &workspace_proof_key(&workspace, filename),
        ));
    }
    if let Some(root) = local
        && let Ok(file) = files::regular(root, Path::new("dependencies/projection.ref"))
    {
        let mut bytes = Vec::new();
        file.take(4096).read_to_end(&mut bytes)?;
        if let Some(key) = recorded_key(&workspace, &bytes) {
            slots.insert(slot(Kind::Projection, &key));
        }
    }
    match inspect_slot(&cache, Kind::References, &index, report, inodes) {
        Ok(observed) => slots.extend(observed),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(_) => report.unavailable += 1,
    }
    for name in slots {
        if let Some((kind, digest)) = references::parse(&name)
            && let Err(error) = inspect_slot(&cache, kind, digest, report, inodes)
            && error.kind() != io::ErrorKind::NotFound
        {
            report.unavailable += 1;
        }
    }
    Ok(())
}
