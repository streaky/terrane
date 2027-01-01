//! Observations, not roots for GC. A hit may skip the producer's entire native
//! build, so keep earlier observations too. Never resolve a path supplied by an
//! index, or walk a directory while recording a compilation.
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs::File;
use std::io::Read as _;
use std::marker::PhantomData;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use super::Kind;

const MAX_SLOTS: usize = 8192;
pub(super) const INDEX: &str = "slots";
type Observations = Option<Arc<Mutex<BTreeSet<String>>>>;
thread_local! {
    static ACTIVE: RefCell<Observations> = const { RefCell::new(None) };
}

pub(crate) fn project_references() -> Observations {
    ACTIVE.with_borrow(Clone::clone)
}

// A scope must restore the collection on the thread where it was installed.
struct Scope {
    previous: Observations,
    project: Option<PathBuf>,
    thread: PhantomData<Rc<()>>,
}

impl Drop for Scope {
    fn drop(&mut self) {
        let current = ACTIVE.replace(self.previous.take());
        if let (Some(project), Some(current)) = (&self.project, current)
            && let Ok(mut seen) = current.lock()
            && !seen.is_empty()
        {
            publish(project, &mut seen);
        }
    }
}

pub(crate) fn inherit_references(current: Observations) -> impl Drop {
    Scope {
        previous: ACTIVE.replace(current),
        project: None,
        thread: PhantomData,
    }
}

/// Record slots used by this command or editor preparation, including nested
/// tools. Dropping the guard merges the observations into a collectible index.
/// Missing observations must never change compilation or cache validity.
#[must_use]
pub fn track_project(input: &Path) -> impl Drop + use<> {
    let project = input.canonicalize().ok().and_then(|mut root| {
        if !root.is_dir() {
            if !root.ends_with("package.toml") {
                return None;
            }
            root.pop();
        }
        Some(root)
    });
    Scope {
        previous: ACTIVE.replace(project.as_ref().map(|_| Arc::default())),
        project,
        thread: PhantomData,
    }
}

pub(super) fn record(kind: Kind, path: &Path) {
    if kind == Kind::References {
        return;
    }
    ACTIVE.with_borrow(|current| {
        if let Some(current) = current
            && let Ok(mut seen) = current.lock()
            && seen.len() < MAX_SLOTS
            && let Some(root) = path.parent().and_then(Path::parent)
            && let Some(slot) = path.strip_prefix(root).ok().and_then(Path::to_str)
            && !seen.contains(slot)
        {
            seen.insert(slot.to_owned());
        }
    });
}

pub(super) fn parse(slot: &str) -> Option<(Kind, &str)> {
    let (class, digest) = slot.split_once('/')?;
    if digest.len() != 64 || !digest.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let kind = Kind::ALL
        .into_iter()
        .find(|k| *k != Kind::References && k.name() == class)?;
    Some((kind, digest))
}

pub(super) fn load(file: File) -> BTreeSet<String> {
    let mut bytes = String::new();
    if file.take(1024 * 1024).read_to_string(&mut bytes).is_err() {
        return BTreeSet::new();
    }
    bytes
        .lines()
        .filter(|slot| parse(slot).is_some())
        .take(MAX_SLOTS)
        .map(str::to_owned)
        .collect()
}

fn publish(project: &Path, seen: &mut BTreeSet<String>) {
    let Ok(entry) = super::lock(Kind::References, project.as_os_str().as_encoded_bytes()) else {
        return;
    };
    let path = entry.path().join(INDEX);
    let flags = rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK;
    if let Ok(file) = File::options()
        .read(true)
        .custom_flags(flags.bits().cast_signed())
        .open(&path)
        && file.metadata().is_ok_and(|meta| meta.is_file())
    {
        let old = load(file);
        if seen.is_subset(&old) {
            return;
        }
        for slot in old {
            if seen.len() == MAX_SLOTS {
                break;
            }
            seen.insert(slot);
        }
    }
    let mut bytes = String::new();
    for slot in seen.iter() {
        bytes.push_str(slot);
        bytes.push('\n');
    }
    crate::cache_io::atomic_write(&path, bytes.as_bytes());
}
