//! Linux directory-relative access for project inspection and cleanup.
use std::ffi::OsString;
use std::fs::{self, File, Metadata};
use std::io::{self, Read as _};
use std::os::fd::AsRawFd as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, Mode, OFlags, ResolveFlags};

use super::{ROLES, Skip};

//# SECURITY-BEGIN [cache.project-clean]
// No resolution fallback. A path handle lets us inspect a special file or link
// without opening a device, waiting on a FIFO, or following the link.
const NO_LINKS: ResolveFlags = ResolveFlags::NO_SYMLINKS.union(ResolveFlags::NO_MAGICLINKS);

fn symlink_error() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "project cache commands do not follow symbolic links; supply the real path",
    )
}

pub(super) fn project(input: &Path) -> io::Result<(File, PathBuf)> {
    let directory = if input.ends_with("package.toml") {
        input
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
    } else {
        input
    };
    let root = File::from(
        rustix::fs::openat2(
            rustix::fs::CWD,
            directory,
            OFlags::DIRECTORY | OFlags::PATH | OFlags::CLOEXEC,
            Mode::empty(),
            NO_LINKS,
        )
        .map_err(|error| {
            if error == rustix::io::Errno::LOOP {
                symlink_error()
            } else {
                error.into()
            }
        })?,
    );
    let manifest = regular(&root, Path::new("package.toml"))?;
    let valid = text(manifest, 4 << 20)?
        .and_then(|s| s.parse::<toml::Table>().ok())
        .is_some_and(|table| {
            table
                .get("package")
                .and_then(toml::Value::as_str)
                .is_some_and(|name| !name.is_empty())
        });
    if !valid || !owned(&root.metadata()?) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected an owned Terrane project with a regular package.toml",
        ));
    }
    let canonical = fs::read_link(proc_path(&root))?;
    Ok((root, canonical))
}

fn proc_path(file: &File) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()))
}

fn beneath(dir: &File, path: &Path, flags: OFlags) -> io::Result<File> {
    Ok(File::from(rustix::fs::openat2(
        dir,
        path,
        flags | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
        NO_LINKS | ResolveFlags::BENEATH | ResolveFlags::NO_XDEV,
    )?))
}

pub(super) fn handle(dir: &File, path: &Path) -> io::Result<File> {
    beneath(dir, path, OFlags::PATH)
}

pub(super) fn owned(meta: &Metadata) -> bool {
    meta.uid() == rustix::process::geteuid().as_raw() && meta.mode() & 0o002 == 0
}

pub(super) fn identity(meta: &Metadata) -> (u64, u64) {
    (meta.dev(), meta.ino())
}

fn unique(meta: &Metadata) -> bool {
    meta.is_file() && owned(meta) && meta.nlink() == 1
}

pub(super) fn regular(dir: &File, path: &Path) -> io::Result<File> {
    let pinned = handle(dir, path)?;
    let meta = pinned.metadata()?;
    // O_PATH | O_NOFOLLOW returns the link itself for a final component
    // such as package.toml, rather than ELOOP as for an ancestor.
    if meta.is_symlink() {
        return Err(symlink_error());
    }
    if !unique(&meta) {
        return Err(io::Error::other("not an owned, unlinked regular file"));
    }
    let file = beneath(
        dir,
        path,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY,
    )?;
    if identity(&file.metadata()?) != identity(&meta) {
        return Err(io::Error::other("file changed while opening"));
    }
    Ok(file)
}

pub(super) fn text(file: File, limit: u64) -> io::Result<Option<String>> {
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    Ok(if bytes.len() as u64 > limit {
        None
    } else {
        String::from_utf8(bytes).ok()
    })
}

pub(super) fn names(dir: &File) -> io::Result<Vec<OsString>> {
    // Finish enumeration before unlinking any siblings. Only the kernel's link
    // to our own live descriptor is used; entries contribute basenames only.
    fs::read_dir(proc_path(dir))?
        .map(|item| item.map(|e| e.file_name()))
        .collect()
}

pub(super) fn nested(dir: &File, path: &Path) -> bool {
    let generated = path == Path::new("dependencies")
        || path.parent() == Some(Path::new("build"))
        || path.parent().is_some_and(|dir| {
            dir.ends_with("support")
                && dir
                    .parent()
                    .is_some_and(|role| role.parent() == Some(Path::new("build")))
                && path
                    .file_name()
                    .is_some_and(|name| name.as_encoded_bytes().starts_with(b"terrane-"))
        });
    let markers = ["package.toml", ".trn", ".git", "Cargo.toml"];
    let markers = if generated {
        &markers[..3]
    } else {
        &markers[..]
    };
    markers.iter().any(|name| {
        !matches!(handle(dir, Path::new(name)), Err(e) if e.kind() == io::ErrorKind::NotFound)
    })
}

fn try_lock(dir: &File, path: &Path, held: &mut Vec<File>) -> Result<(), Skip> {
    match regular(dir, path) {
        Ok(file) => {
            file.try_lock().map_err(|_| Skip::Busy)?;
            held.push(file);
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(Skip::Unsafe),
    }
}

// Never create a missing marker during inspection or replace an existing one.
// In particular, rustc's working and finished sessions use the same lock.
fn locks(root: &File, path: &Path) -> Result<Vec<File>, Skip> {
    let mut held = Vec::new();
    if path.starts_with("dependencies") {
        for lock in [
            "dependencies/resolution.lock",
            "dependencies/oracle.lock",
            "dependencies/rustdoc.lock",
            "dependencies/target/terrane-rustdoc-cache/rustdoc.lock",
        ] {
            try_lock(root, Path::new(lock), &mut held)?;
        }
        if path.starts_with("dependencies/rust-survey/sysroot/core")
            && let Some(parent) = path.parent()
        {
            try_lock(root, &parent.with_extension("lock"), &mut held)?;
        }
    } else {
        for role in ROLES {
            try_lock(
                root,
                Path::new(&format!("locks/{}.lock", role.directory())),
                &mut held,
            )?;
        }
    }
    for dir in path.ancestors().skip(1) {
        if let Some(name) = dir.file_name().and_then(|name| name.to_str()) {
            if super::profile(name) {
                for lock in [".cargo-lock", ".cargo-build-lock", ".cargo-artifact-lock"] {
                    try_lock(root, &dir.join(lock), &mut held)?;
                }
            } else if name.starts_with("s-")
                && let Some((session, _)) = name.rsplit_once('-')
            {
                try_lock(
                    root,
                    &dir.with_file_name(format!("{session}.lock")),
                    &mut held,
                )?;
            }
        }
    }
    Ok(held)
}

// Re-establish the entire ancestry and file identity after taking the locks.
// The enumerated descriptor remains live, preventing inode reuse. Unlink only a
// single basename from this verified parent, never a tree or a supplied path.
pub(super) fn select(
    project: &File,
    root: &File,
    path: &Path,
    before: &Metadata,
    remove: bool,
) -> Result<(), Skip> {
    let _locks = locks(root, path)?;
    let mut parent = handle(project, Path::new(".trn"))?;
    if identity(&parent.metadata()?) != identity(&root.metadata()?) {
        return Err(Skip::Changed);
    }
    let mut relative = PathBuf::new();
    for part in path.parent().ok_or(Skip::Unsafe)? {
        if !owned(&parent.metadata()?) || nested(&parent, &relative) {
            return Err(Skip::Changed);
        }
        parent = handle(&parent, Path::new(part))?;
        relative.push(part);
    }
    if !owned(&parent.metadata()?)
        || nested(&parent, &relative)
        || !super::ownership::confirmed(root, path)
    {
        return Err(Skip::Unsafe);
    }
    let name = path.file_name().ok_or(Skip::Unsafe)?;
    let file = regular(&parent, Path::new(name))?;
    file.try_lock().map_err(|_| Skip::Busy)?;
    let now = file.metadata()?;
    if !unique(&now)
        || identity(&now) != identity(before)
        || (now.ctime(), now.ctime_nsec(), now.len())
            != (before.ctime(), before.ctime_nsec(), before.len())
    {
        return Err(Skip::Changed);
    }
    if remove {
        rustix::fs::unlinkat(&parent, name, AtFlags::empty()).map_err(|_| Skip::Changed)?;
    }
    Ok(())
}
//# SECURITY-END [cache.project-clean]
