//! User-owned cache slots. The slot selects *where* to look. A caller must
//! still validate all inputs after acquiring the lock and before publication.
mod policy;

use std::cell::Cell;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, OnceLock};
use std::time::{Duration, SystemTime};

use sha2::{Digest as _, Sha256};

pub use policy::{Maintenance, Report, maintain};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Packages,
    Projection,
    Sysroot,
    Source,
    Native,
    Phase,
    Tool,
    Reconciliation,
    Rustdoc,
}

impl Kind {
    const ALL: [Self; 9] = [
        Self::Packages,
        Self::Projection,
        Self::Sysroot,
        Self::Source,
        Self::Native,
        Self::Phase,
        Self::Tool,
        Self::Reconciliation,
        Self::Rustdoc,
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
            Self::Reconciliation => "reconciliation",
            Self::Rustdoc => "rustdoc",
        }
    }
}

thread_local! {
    static EDITOR: Cell<bool> = const { Cell::new(false) };
}

pub(crate) struct EditorScope(bool);

impl Drop for EditorScope {
    fn drop(&mut self) {
        EDITOR.set(self.0);
    }
}

pub(crate) fn editor_scope() -> EditorScope {
    EditorScope(EDITOR.replace(true))
}

pub(crate) fn active() -> bool {
    crate::cache_scope::enabled() || EDITOR.get()
}

/// An editor's `file://` URI is not evidence that its bytes came from disk.
/// The comparison also excludes virtual documents and generated previews.
pub(crate) fn source_path(source: &crate::SourceFile) -> Option<PathBuf> {
    if !active() || source.path().extension()? != "trn" {
        return None;
    }
    let path = source.path().canonicalize().ok()?;
    if !source.from_disk && (!path.is_file() || fs::read(&path).ok()? != source.text().as_bytes()) {
        return None;
    }
    Some(path)
}

/// Keep normalized source trees reachable while their graph is in use. This
/// lock excludes collection of package trees, not other readers or producers.
#[derive(Clone, Debug)]
pub(crate) struct Lease {
    _file: Arc<File>,
}

pub(crate) fn lease() -> io::Result<Lease> {
    let file = lock_file(&root()?.join("packages.lock"))?;
    file.lock_shared()?;
    Ok(Lease {
        _file: Arc::new(file),
    })
}

#[derive(Debug)]
pub struct Entry {
    path: PathBuf,
    _guard: File,
}

impl Entry {
    pub(crate) fn build_directory(&self) -> io::Result<PathBuf> {
        let path = self.path.join("build");
        private_directory(&path)?;
        path.canonicalize()
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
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
    policy::collect_if_due(settings, root);
    Ok(root)
}

/// Acquire a shared slot for the duration of a validated read.
///
/// # Errors
/// Returns configuration, storage and filesystem locking errors.
pub fn read(kind: Kind, key: &[u8]) -> io::Result<Entry> {
    acquire(kind, key, false)
}

/// Wait for exclusive access to this key only. Recheck freshness after waiting.
///
/// # Errors
/// Returns configuration, storage and filesystem locking errors.
pub fn lock(kind: Kind, key: &[u8]) -> io::Result<Entry> {
    acquire(kind, key, true)
}

fn acquire(kind: Kind, key: &[u8], exclusive: bool) -> io::Result<Entry> {
    let parent = root()?.join(kind.name());
    let path = directory(kind, key)?;
    let marker = path.join(".lock");
    let touch_after = settings()?.interval.min(Duration::from_hours(24));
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
        if exclusive {
            guard.lock()?;
        } else {
            guard.lock_shared()?;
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
        if held
            .modified()?
            .elapsed()
            .is_ok_and(|age| age >= touch_after)
        {
            guard.set_modified(SystemTime::now())?;
        }
        return Ok(Entry {
            path,
            _guard: guard,
        });
    }
}
