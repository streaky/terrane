//! Exact generated projections live in leased slots. A workspace reference
//! identifies bytes, never a path or a grant to share a project-local file.
use std::fs;
use std::io::{self, Read as _};
use std::path::Path;
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use super::resolution_batch::{PreparedProjection, local_match};
use super::{
    Containment, PROJECTION_SCHEMA, Projection, ProjectionError, ProjectionSource,
    ResolutionOutcome, binding_build_identity, io_error, projection_content_hash,
    write_cache_atomically,
};
use crate::cache_io::HashWriter;
use crate::shared_cache::{self, Entry, Kind};

const REFERENCE: &str = "projection.ref";
const LOCAL: &str = "projection.json";
const PAYLOAD: &str = "projection.bin";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Reference<'a> {
    projection_schema: &'a str,
    cache_identity: &'a str,
    checksum: &'a str,
    private: bool,
}

fn key(workspace: &Path, identity: &str, private: bool) -> io::Result<Vec<u8>> {
    let workspace = private.then(|| workspace.canonicalize()).transpose()?;
    Ok(slot_key(PROJECTION_SCHEMA, identity, workspace.as_deref()))
}

// A projection is a schema-versioned interface, not a compiler snapshot.
// Unrelated compiler edits and debug/release builds can read the same bytes.
fn slot_key(schema: &str, identity: &str, workspace: Option<&Path>) -> Vec<u8> {
    let mut key = format!("{schema}:{identity}").into_bytes();
    if let Some(workspace) = workspace {
        key.push(0);
        key.extend_from_slice(workspace.as_os_str().as_encoded_bytes());
    }
    key
}

// Inspection only: an older compiler may have written the reference. Its
// contents select a digest to count, never an entry to load or trust.
pub(crate) fn recorded_key(workspace: &Path, bytes: &[u8]) -> Option<Vec<u8>> {
    let record: Reference<'_> = serde_json::from_slice(bytes).ok()?;
    Some(slot_key(
        record.projection_schema,
        record.cache_identity,
        record.private.then_some(workspace),
    ))
}

#[cfg(test)]
pub(crate) fn referenced_payload(workspace: &Path) -> std::path::PathBuf {
    let bytes = fs::read(workspace.join(REFERENCE)).unwrap();
    let reference: Reference<'_> = serde_json::from_slice(&bytes).unwrap();
    let key = key(workspace, reference.cache_identity, reference.private).unwrap();
    shared_cache::directory(Kind::Projection, &key)
        .unwrap()
        .join(PAYLOAD)
}

fn read(path: &Path) -> Result<Option<Vec<u8>>, ProjectionError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(ProjectionError {
            message: format!(
                "cannot read dependency projection `{}`: {error}",
                path.display()
            ),
        }),
    }
}

fn retire(path: &Path) -> Result<(), ProjectionError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_error("retire superseded projection record")(error)),
    }
}

/// Published HTTPS artifacts must remain available offline. Unmanaged and
/// filtered callers also own their exact artifact in the workspace.
pub(super) fn write_local(workspace: &Path, bytes: &[u8]) -> Result<(), ProjectionError> {
    write_cache_atomically(&workspace.join(LOCAL), &[bytes])?;
    retire(&workspace.join(REFERENCE))
}

impl Reference<'_> {
    fn install(&self, workspace: &Path) -> Result<(), ProjectionError> {
        let path = workspace.join(REFERENCE);
        let bytes = serde_json::to_vec(self).expect("a reference has only strings and a boolean");
        if read(&path)?.as_deref() != Some(&bytes) {
            write_cache_atomically(&path, &[&bytes])?;
        }
        retire(&workspace.join(LOCAL))
    }
}

/// Compiler and editor snapshots both require the actual bytes observed by
/// resolution. Stream them under a read lease, without decoding the inventory
/// or trusting a digest advertised by a project or by the payload itself.
pub(crate) fn artifact_fingerprint(workspace: &Path) -> Option<String> {
    let mut hash = HashWriter::new();
    match fs::File::open(workspace.join(LOCAL)) {
        Ok(mut file) => {
            hash.part(b"local");
            io::copy(&mut file, &mut hash).ok()?;
            return Some(hash.finish_hex());
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return None,
    }
    let bytes = fs::read(workspace.join(REFERENCE)).ok()?;
    let reference: Reference<'_> = serde_json::from_slice(&bytes).ok()?;
    if reference.projection_schema != PROJECTION_SCHEMA
        || ![reference.cache_identity, reference.checksum]
            .into_iter()
            .all(|value| value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return None;
    }
    let key = key(workspace, reference.cache_identity, reference.private).ok()?;
    let entry = shared_cache::read(Kind::Projection, &key).ok()?;
    let mut file = fs::File::open(entry.path().join(PAYLOAD)).ok()?;
    let length = file.metadata().ok()?.len().checked_sub(32)?;
    let mut payload = Sha256::new();
    if io::copy(&mut file.by_ref().take(length), &mut payload).ok()? != length {
        return None;
    }
    let mut trailer = [0; 32];
    file.read_exact(&mut trailer).ok()?;
    let checksum = payload.finalize();
    if checksum[..] != trailer || format!("{checksum:x}") != reference.checksum {
        return None;
    }
    hash.part(b"managed");
    hash.part(&bytes);
    Some(hash.finish_hex())
}

pub(super) struct Producer {
    entry: Entry,
    private: bool,
}

impl Producer {
    pub(super) fn publish(
        self,
        workspace: &Path,
        identity: &str,
        bytes: &[u8],
    ) -> Result<(), ProjectionError> {
        let checksum = Sha256::digest(bytes);
        write_cache_atomically(&self.entry.path().join(PAYLOAD), &[bytes, &checksum])?;
        Reference {
            projection_schema: PROJECTION_SCHEMA,
            cache_identity: identity,
            checksum: &format!("{checksum:x}"),
            private: self.private,
        }
        .install(workspace)
    }
}

pub(super) struct Cached {
    pub projection: Projection,
    pub prepared: Option<Rc<PreparedProjection>>,
    pub stage: &'static str,
    pub installed_from_batch: bool,
}

pub(super) struct Request<'a> {
    pub workspace: &'a Path,
    pub identity: &'a str,
    pub native_inputs: &'a str,
    pub sandbox: Containment,
    pub in_batch: bool,
    pub portable: bool,
}

impl Request<'_> {
    pub(super) fn lookup(
        &self,
        managed: bool,
    ) -> Result<(Option<Cached>, Option<Producer>), ProjectionError> {
        let path = self.workspace.join(LOCAL);
        let local = read(&path)?;
        if !managed {
            let install =
                self.portable && local_match(self.identity, local.as_deref()) == Some(false);
            return Ok((self.admit(&path, local, false, install)?, None));
        }
        // Never seed a managed entry (including via a batch) from a project
        // file. Preserve an exact remote artifact for offline use. Check the
        // old local contract for semantic drift before retiring a legacy copy.
        if let Some(bytes) = local
            && let Some(projection) = self.decode(&path, &bytes, false)?
            && projection.source == ProjectionSource::Remote
        {
            return Ok((Some(self.hit(projection, bytes, false)), None));
        }
        let private = !self.portable;
        let key = key(self.workspace, self.identity, private)
            .map_err(io_error("identify private projection workspace"))?;
        let entry = shared_cache::read(Kind::Projection, &key)
            .map_err(io_error("lease dependency projection"))?;
        if let Some(hit) = self.read_managed(&entry, private)? {
            return Ok((Some(hit), None));
        }
        // Never upgrade a live reader. A competing producer may have installed
        // a complete artifact in the gap; recheck before generating anything.
        drop(entry);
        let entry = shared_cache::lock(Kind::Projection, &key)
            .map_err(io_error("lock dependency projection"))?;
        if let Some(hit) = self.read_managed(&entry, private)? {
            return Ok((Some(hit), None));
        }
        Ok((None, Some(Producer { entry, private })))
    }

    fn read_managed(
        &self,
        entry: &Entry,
        private: bool,
    ) -> Result<Option<Cached>, ProjectionError> {
        let path = entry.path().join(PAYLOAD);
        let Some(mut bytes) = read(&path)? else {
            return Ok(None);
        };
        let Some(end) = bytes.len().checked_sub(32) else {
            return Ok(None);
        };
        let checksum = Sha256::digest(&bytes[..end]);
        if checksum[..] != bytes[end..] {
            return Ok(None);
        }
        bytes.truncate(end);
        let hit = self.admit(&path, Some(bytes), true, false)?;
        if hit.is_some() {
            // The resolved graph, not the reference, selected the slot. This
            // also repairs stale or interrupted references on a verified hit.
            Reference {
                projection_schema: PROJECTION_SCHEMA,
                cache_identity: self.identity,
                checksum: &format!("{checksum:x}"),
                private,
            }
            .install(self.workspace)?;
        }
        Ok(hit)
    }

    fn admit(
        &self,
        path: &Path,
        bytes: Option<Vec<u8>>,
        managed: bool,
        install: bool,
    ) -> Result<Option<Cached>, ProjectionError> {
        if self.in_batch
            && let Some((prepared, installed_from_batch)) =
                crate::check_batch::with_projection_cache(|batch| {
                    batch.reuse(self.identity, bytes.as_deref(), install)
                })
                .flatten()
        {
            if installed_from_batch {
                write_local(self.workspace, &prepared.bytes)?;
            }
            return Ok(Some(Cached {
                projection: prepared.projection.clone(),
                prepared: Some(prepared),
                stage: "using in-memory projection cache",
                installed_from_batch,
            }));
        }
        let Some(bytes) = bytes else { return Ok(None) };
        Ok(self
            .decode(path, &bytes, managed)?
            .map(|projection| self.hit(projection, bytes, managed)))
    }

    fn hit(&self, projection: Projection, bytes: Vec<u8>, managed: bool) -> Cached {
        let prepared = self
            .in_batch
            .then(|| PreparedProjection::new(&projection, Rc::new(bytes), managed && self.portable))
            .flatten();
        Cached {
            projection,
            prepared,
            stage: if managed && self.portable {
                "using shared projection cache"
            } else {
                "using exact projection cache"
            },
            installed_from_batch: false,
        }
    }

    fn decode(
        &self,
        path: &Path,
        bytes: &[u8],
        managed: bool,
    ) -> Result<Option<Projection>, ProjectionError> {
        let Ok(cached) = serde_json::from_slice::<Projection>(bytes) else {
            return Ok(None);
        };
        if cached.cache_identity != self.identity
            || (managed
                && (cached.source != ProjectionSource::Local
                    || cached.resolution.outcome != ResolutionOutcome::LocalRustdoc
                    || cached.containment != self.sandbox
                    || !cached.removed.is_empty()))
        {
            return Ok(None);
        }
        let actual_hash = projection_content_hash(&cached)?;
        if cached.content_hash != actual_hash {
            return Err(ProjectionError {
                message: format!(
                    "cached dependency projection `{}` failed its content hash: expected `{}`, computed `{actual_hash}`",
                    path.display(),
                    cached.content_hash
                ),
            });
        }
        if cached.native_build_identity
            != binding_build_identity(self.native_inputs, &cached.bound_dependencies)
        {
            return Err(ProjectionError {
                message: format!(
                    "cached dependency projection `{}` has a mismatched native build",
                    path.display()
                ),
            });
        }
        Ok(Some(cached))
    }
}
