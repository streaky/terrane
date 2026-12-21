//! One mutable compiler owner per canonical package (including its test tiers
//! and generated files). Queries pin immutable snapshots, not these locks.

use super::{Backend, ToolingEngine, Uri, nearest_manifest};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::{OwnedMutexGuard, OwnedSemaphorePermit};

pub(super) const WORKERS: usize = 4;
type Engine = tokio::sync::Mutex<ToolingEngine>;
pub(super) type Owner = Arc<Engine>;
pub(super) type Owners = Arc<Mutex<HashMap<Uri, Weak<Engine>>>>;

pub(super) struct Slot {
    pub(super) engine: OwnedMutexGuard<ToolingEngine>,
    _capacity: OwnedSemaphorePermit,
}

impl Slot {
    pub(super) fn owner(&self) -> &Owner {
        OwnedMutexGuard::mutex(&self.engine)
    }
}

impl Backend {
    pub(super) async fn preparation_for(&self, uri: &Uri) -> Slot {
        let key = if uri.as_str().starts_with("file:")
            && let Some(path) = uri.to_file_path()
        {
            let path = path.into_owned();
            tokio::task::spawn_blocking(move || {
                let file = path.canonicalize().unwrap_or(path);
                let manifest = nearest_manifest(&file)?.canonicalize().ok()?;
                Uri::from_file_path(manifest)
            })
            .await
            .expect("package discovery worker")
            .unwrap_or_else(|| uri.clone())
        } else {
            uri.clone()
        };
        let owner = {
            let mut owners = self.owners.lock().expect("compiler owners");
            if let Some(owner) = owners.get(&key).and_then(Weak::upgrade) {
                owner
            } else {
                owners.retain(|_, owner| owner.strong_count() != 0);
                let owner = Arc::new(Engine::new(ToolingEngine::new(usize::MAX, usize::MAX)));
                owners.insert(key, Arc::downgrade(&owner));
                owner
            }
        };
        self.acquire_owner(owner).await
    }

    pub(super) async fn acquire_owner(&self, owner: Owner) -> Slot {
        // Wait for the package first; siblings queued on one slow consumer
        // cannot occupy the other packages' worker capacity.
        let engine = owner.lock_owned().await;
        let capacity = self
            .preparation
            .clone()
            .acquire_owned()
            .await
            .expect("preparation capacity");
        Slot {
            engine,
            _capacity: capacity,
        }
    }

    pub(super) fn retire_closed(&self, owner: Owner, snapshot: String) {
        let backend = self.clone();
        tokio::spawn(async move {
            let slot = backend.acquire_owner(owner).await;
            backend
                .retire_snapshots([snapshot], slot)
                .await
                .expect("editor snapshot retirement worker");
        });
    }
}
