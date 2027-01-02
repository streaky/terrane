//! User-owned cache slots. The slot selects *where* to look. A caller must
//! still validate all inputs after acquiring the lock and before publication.
pub(crate) mod overlap;
mod policy;
pub mod project;
mod references;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, OnceLock};
use std::time::{Duration, SystemTime};

use sha2::{Digest as _, Sha256};
use terrane_rust_analysis::CargoBuild;

pub use policy::{Maintenance, Report, maintain, set_gc_launcher};
pub use references::track_project;
pub(crate) use references::{inherit_references, project_references};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Packages,
    Projection,
    Sysroot,
    Source,
    Native,
    Phase,
    Tool,
    ToolBinary,
    Reconciliation,
    Rustdoc,
    Proof,
    References,
}

impl Kind {
    const ALL: [Self; 12] = [
        Self::Packages,
        Self::Projection,
        Self::Sysroot,
        Self::Source,
        Self::Native,
        Self::Phase,
        Self::Tool,
        Self::ToolBinary,
        Self::Reconciliation,
        Self::Rustdoc,
        Self::Proof,
        Self::References,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Packages => "packages",
            Self::Projection => "projections",
            Self::Sysroot => "sysroot",
            Self::Source => "sources",
            Self::Native => "native",
            Self::Phase => "phases",
            Self::Tool => "tools",
            Self::ToolBinary => "tool-binaries",
            Self::Reconciliation => "reconciliation",
            Self::Rustdoc => "rustdoc",
            Self::Proof => "proofs",
            Self::References => "references",
        }
    }
}

thread_local! {
    static PREPARATION: Cell<bool> = const { Cell::new(false) };
}

pub(crate) struct PreparationScope(bool);

impl Drop for PreparationScope {
    fn drop(&mut self) {
        PREPARATION.set(self.0);
    }
}

pub(crate) fn preparation_scope() -> PreparationScope {
    PreparationScope(PREPARATION.replace(true))
}

pub(crate) fn active() -> bool {
    crate::cache_scope::enabled() || PREPARATION.get()
}

/// An editor's `file://` URI is not evidence that its bytes came from disk.
/// The comparison also excludes virtual documents and generated previews.
pub(crate) fn source_path(source: &crate::SourceFile) -> Option<PathBuf> {
    if !active() || source.path().extension()? != "trn" {
        return None;
    }
    let path = source.path().canonicalize().ok()?;
    if !source.allows_persistence(&path) {
        return None;
    }
    Some(path)
}

/// One shared pin per verified tree in the graph. A publisher takes the slot
/// lock first, so pinning a verified hit cannot race repair or collection.
#[derive(Clone, Debug, Default)]
pub(crate) struct Lease(Arc<BTreeMap<PathBuf, Arc<File>>>);

impl Lease {
    pub(crate) fn source_root(&self, path: &Path) -> Option<&Path> {
        path.ancestors()
            .find_map(|parent| self.0.get_key_value(parent).map(|(root, _)| root.as_path()))
    }

    pub(crate) fn for_source(&self, path: &Path) -> Option<Self> {
        let root = self.source_root(path)?;
        let pin = self.0.get(root)?;
        Some(Self(Arc::new(BTreeMap::from([(
            root.to_owned(),
            Arc::clone(pin),
        )]))))
    }

    pub(crate) fn retain(&mut self, entry: &Entry, source: &Path) -> io::Result<()> {
        let root = source.canonicalize()?;
        if !self.0.contains_key(&root) {
            let pin = lock_file(&entry.path.join(".live"))?;
            pin.lock_shared()?;
            Arc::make_mut(&mut self.0).insert(root, Arc::new(pin));
        }
        Ok(())
    }
}

/// Never remove a corrupt tree out from under a live graph. Do not block
/// waiting for a lease which may belong to the caller's previous snapshot.
fn package_idle(path: &Path) -> io::Result<bool> {
    policy::try_lock(&lock_file(&path.join(".live"))?)
}

#[derive(Debug)]
pub struct Entry {
    path: PathBuf,
    guard: File,
}

impl Entry {
    fn record_use(&self, kind: Kind, held: &fs::Metadata) -> io::Result<()> {
        let touch_after = settings()?.interval.min(Duration::from_hours(24));
        if held
            .modified()?
            .elapsed()
            .is_ok_and(|age| age >= touch_after)
        {
            self.guard.set_modified(SystemTime::now())?;
        }
        references::record(kind, &self.path);
        Ok(())
    }

    pub(crate) fn into_guard(self) -> File {
        self.guard
    }

    pub(crate) fn can_repair_package(&self) -> io::Result<bool> {
        package_idle(&self.path)
    }

    pub(crate) fn build_directory(&self) -> io::Result<PathBuf> {
        let path = self.path.join("build");
        private_directory(&path)?;
        path.canonicalize()
    }

    pub(crate) fn into_build(self) -> io::Result<CargoBuild> {
        let directory = self.build_directory()?;
        Ok(CargoBuild::new(self.guard, directory))
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

pub(crate) fn native_target(build: &CargoBuild) -> io::Result<PathBuf> {
    let path = build.directory.join("terrane-target");
    private_directory(&path)?;
    path.canonicalize()
}

fn settings() -> io::Result<&'static policy::Settings> {
    static SETTINGS: LazyLock<Result<policy::Settings, String>> =
        LazyLock::new(policy::Settings::load);
    SETTINGS
        .as_ref()
        .map_err(|message| io::Error::other(message.clone()))
}

/// Resolve the user configuration without populating the cache.
///
/// # Errors
/// Reports invalid settings or a missing home without an explicit cache directory.
pub fn location() -> io::Result<&'static Path> {
    Ok(&settings()?.directory)
}

/// Resolve a managed slot without creating or locking it. Useful for inspection;
/// readers and writers must use [`read`] and [`lock`] instead.
///
/// # Errors
/// Reports invalid user cache configuration.
pub fn directory(kind: Kind, key: &[u8]) -> io::Result<PathBuf> {
    Ok(location()?
        .join("terrane-v1")
        .join(kind.name())
        .join(format!("{:x}", Sha256::digest(key))))
}

fn private_directory(path: &Path) -> io::Result<()> {
    if let Err(error) = fs::DirBuilder::new().mode(0o700).create(path)
        && error.kind() != io::ErrorKind::AlreadyExists
    {
        return Err(error);
    }
    check_directory(path)
}

fn check_directory(path: &Path) -> io::Result<()> {
    let meta = path.symlink_metadata()?;
    if !meta.is_dir()
        || meta.uid() != rustix::process::geteuid().as_raw()
        || meta.mode() & 0o077 != 0
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "cache directory `{}` must be a private directory owned by this user",
                path.display()
            ),
        ));
    }
    Ok(())
}

fn lock_file(path: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt as _;
    File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(path)
}

fn root() -> io::Result<&'static Path> {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    if let Some(root) = ROOT.get() {
        return Ok(root);
    }
    let settings = settings()?;
    fs::DirBuilder::new()
        .mode(0o700)
        .recursive(true)
        .create(&settings.directory)?;
    let root = settings.directory.join("terrane-v1");
    private_directory(&root)?;
    let root = ROOT.get_or_init(|| root);
    policy::schedule_if_due(settings, root);
    Ok(root)
}

/// Acquire a shared slot for the duration of a validated read.
///
/// # Errors
/// Returns configuration, storage and filesystem locking errors.
pub fn read(kind: Kind, key: &[u8]) -> io::Result<Entry> {
    acquire(kind, key, Access::Read)
}

/// Wait for exclusive access to this key only. Recheck freshness after waiting.
///
/// # Errors
/// Returns configuration, storage and filesystem locking errors.
pub fn lock(kind: Kind, key: &[u8]) -> io::Result<Entry> {
    acquire(kind, key, Access::Write)
}

/// Prefer the warmest lane. Cargo holds its own build-directory lock through
/// linking, so concurrent builds need separate directories even when their
/// dependency inputs agree. Only create overflow lanes under contention.
pub(crate) fn native_build(mut key: String) -> io::Result<CargoBuild> {
    const LANES: u8 = 8;
    let primary = key.len();
    for lane in 0..LANES {
        if lane != 0 {
            key.truncate(primary);
            key.push(':');
            key.push(char::from(b'0' + lane));
        }
        match acquire(Kind::Native, key.as_bytes(), Access::TryWrite) {
            Ok(slot) => return slot.into_build(),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
    }
    lock(Kind::Native, &key.as_bytes()[..primary])?.into_build()
}

#[derive(Clone, Copy)]
enum Access {
    Read,
    Write,
    TryWrite,
    // Do not renew an incompatible candidate or attribute it to this project.
    Inspect,
}

fn acquire(kind: Kind, key: &[u8], access: Access) -> io::Result<Entry> {
    let parent = root()?.join(kind.name());
    let path = directory(kind, key)?;
    let marker = path.join(".lock");
    match check_directory(&parent) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => private_directory(&parent)?,
        result => result?,
    }
    loop {
        match check_directory(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => private_directory(&path)?,
            result => result?,
        }
        let guard = match lock_file(&marker) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            result => result?,
        };
        match access {
            Access::Read => guard.lock_shared()?,
            Access::Write => guard.lock()?,
            Access::TryWrite | Access::Inspect => guard.try_lock()?,
        }
        // A collector may have retired this slot while we waited on the old
        // inode. Never write to a replacement directory under the old lock.
        let held = guard.metadata()?;
        match marker.symlink_metadata() {
            Ok(current) if current.ino() == held.ino() && current.dev() == held.dev() => {}
            Ok(_) => continue,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        }
        let entry = Entry { path, guard };
        if !matches!(access, Access::Inspect) {
            entry.record_use(kind, &held)?;
        }
        return Ok(entry);
    }
}
