//! Retire cold compiler graphs, not the buffers, versions or dependency edges
//! needed to reconstruct them. One budget covers all package and query workers.

use super::{Backend, Document, Uri, preparation};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

type Documents = RwLock<HashMap<Uri, Document>>;

// The disk freshness window is not an indication that a user has stopped
// working in a package. Keep recently used views warm across short pauses.
const IDLE_GRACE: Duration = Duration::from_secs(5);

#[derive(Default)]
struct Pressure {
    over_limit: bool,
}

impl Pressure {
    fn sample(&mut self, documents: &Documents, revision: usize, now: Instant, above_limit: bool) {
        // Ignore a single transient allocation spike. Retire at most one graph
        // per sample so the next decision sees the heap after its destruction.
        let sustained = self.over_limit && above_limit;
        self.over_limit = above_limit;
        if sustained && let Some(cutoff) = now.checked_sub(IDLE_GRACE) {
            evict_one(documents, revision, cutoff);
        }
    }
}

impl Backend {
    /// Start the stdio server's memory monitor. The executable supplies the
    /// allocator measurement; embedders need not use the same allocator.
    ///
    /// # Panics
    /// Requires a running Tokio runtime. A failed measurement or cleanup
    /// worker panics in the monitor task, not in a request handler.
    pub fn monitor_memory(&self, limit: u64, active_bytes: fn() -> u64) {
        let documents = Arc::downgrade(&self.documents);
        let revision = self.overlay_revision.clone();
        tokio::spawn(async move {
            let mut pressure = Pressure::default();
            loop {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let Some(documents) = documents.upgrade() else {
                    return;
                };
                let revision = revision.clone();
                pressure = tokio::task::spawn_blocking(move || {
                    pressure.sample(
                        &documents,
                        revision.load(Ordering::Relaxed),
                        Instant::now(),
                        active_bytes() > limit,
                    );
                    pressure
                })
                .await
                .expect("editor memory worker");
            }
        });
    }
}

struct Candidate<'a> {
    owner: &'a preparation::Owner,
    id: &'a str,
    last_use: Instant,
    current: bool,
    pinned: bool,
}

// A package can have several graphs (production, test tiers, URI aliases).
// All documents using a graph must release it together, including their query
// views. Never wait for a busy compiler while holding the documents lock.
fn evict_one(documents: &Documents, revision: usize, cutoff: Instant) -> bool {
    let mut documents = documents.blocking_write();
    let mut graphs = HashMap::new();
    for document in documents.values() {
        let Some(owner) = &document.owner else {
            continue;
        };
        let id = document.snapshot_id.as_str();
        if id.is_empty() {
            continue;
        }
        let used = document.readiness.last_use();
        let graph = graphs.entry((Arc::as_ptr(owner), id)).or_insert(Candidate {
            owner,
            id,
            last_use: used,
            current: false,
            pinned: false,
        });
        graph.last_use = graph.last_use.max(used);
        graph.current |= document
            .prepared_at
            .is_some_and(|pass| pass.revision == revision);
        // A missing pass means nothing is prepared for this edit. Publication
        // itself installs the pass before sending diagnostics. A live request
        // or preparation pins the readiness tracker; generated inputs still
        // need their original owner even after all requests finish.
        graph.pinned |= document.prepared_at.is_none()
            || document.generated_source
            || Arc::strong_count(&document.readiness) > 1
            || document.readiness.has_waiters();
    }
    let mut idle: Vec<_> = graphs
        .into_values()
        .filter(|graph| !graph.pinned && graph.last_use <= cutoff)
        .collect();
    idle.sort_unstable_by_key(|graph| (graph.current, graph.last_use));
    let Some((mut engine, id)) = idle.into_iter().find_map(|graph| {
        let engine = graph.owner.clone().try_lock_owned().ok()?;
        Some((engine, graph.id.to_owned()))
    }) else {
        return false;
    };
    let owner = tokio::sync::OwnedMutexGuard::mutex(&engine);
    let dependencies = Arc::new(
        engine
            .dependency_sources(&id)
            .map(str::to_owned)
            .collect::<HashSet<_>>(),
    );
    let mut views = Vec::new();
    for document in documents.values_mut() {
        if document.snapshot_id == id
            && document
                .owner
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(current, owner))
        {
            document.evicted = Some(dependencies.clone());
            document.prepared_at = None;
            document.owner = None;
            views.extend(document.view.take());
        }
    }
    drop(documents);
    drop(views);
    let _ = engine.close_snapshot(&id);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn evict(backend: &Backend) -> bool {
        let documents = backend.documents.clone();
        let revision = backend.overlay_revision.load(Ordering::Relaxed);
        tokio::task::spawn_blocking(move || evict_one(&documents, revision, Instant::now()))
            .await
            .unwrap()
    }

    #[tokio::test(flavor = "current_thread")]
    async fn spikes_spare_recent_graphs_and_pressure_evicts_one_at_a_time() {
        let (service, _socket) = tower_lsp_server::LspService::new(Backend::new);
        let backend = service.inner();
        let first = "untitled:first.trn".parse::<Uri>().unwrap();
        let second = "untitled:second.trn".parse::<Uri>().unwrap();
        for uri in [&first, &second] {
            backend
                .update_document(
                    uri.clone(),
                    "namespace app\nfunction main;\n    print; 1\n".into(),
                    1,
                )
                .await;
            backend.semantic_document(uri).await.unwrap();
        }
        let docs = backend.documents.clone();
        let revision = backend.overlay_revision.load(Ordering::Relaxed);
        let first_uri = first.clone();
        let second_uri = second.clone();
        tokio::task::spawn_blocking(move || {
            let mut pressure = Pressure::default();
            let now = Instant::now();
            let idle = now + IDLE_GRACE;
            let count = || {
                docs.blocking_read()
                    .values()
                    .filter(|doc| doc.view.is_some())
                    .count()
            };
            pressure.sample(&docs, revision, now, true);
            pressure.sample(&docs, revision, now + Duration::from_secs(2), true);
            assert_eq!(count(), 2);
            pressure.sample(&docs, revision, idle, false);
            pressure.sample(&docs, revision, idle, true);
            assert_eq!(count(), 2);
            pressure.sample(&docs, revision, idle, true);
            assert_eq!(count(), 1);
            let docs = docs.blocking_read();
            assert!(docs[&first_uri].evicted.is_some());
            assert!(docs[&second_uri].view.is_some());
        })
        .await
        .unwrap();
        let status = backend.status_for(&first).await;
        assert_eq!(status["state"], "stale");
        assert_eq!(status["retry"], "refresh");
        assert_eq!(status["snapshotId"], serde_json::Value::Null);
        assert!(status["lastSuccessfulSnapshotId"].is_string());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn pressure_preserves_queries_and_reloads_unsaved_buffers() {
        let (service, _socket) = tower_lsp_server::LspService::new(Backend::new);
        let backend = service.inner();
        let pinned = "untitled:pinned.trn".parse::<Uri>().unwrap();
        let cold = "untitled:cold.trn".parse::<Uri>().unwrap();
        let source = "namespace app\nfunction main;\n    print; 'unsaved'\n";
        backend
            .update_document(pinned.clone(), source.into(), 7)
            .await;
        let active = backend.semantic_document(&pinned).await.unwrap();
        backend
            .update_document(cold.clone(), source.into(), 8)
            .await;
        let idle = backend.semantic_document(&cold).await.unwrap();
        let previous = Arc::downgrade(idle.view.as_ref().unwrap());
        drop(idle);
        assert!(evict(backend).await);
        assert!(previous.upgrade().is_none());
        assert_eq!(backend.status_for(&cold).await["evicted"], true);
        assert!(!evict(backend).await);
        assert_eq!(backend.status_for(&pinned).await["state"], "ready");
        drop(active);
        let restored = backend.syntax_document(&cold).await.unwrap();
        assert_eq!(restored.analyzed_version, Some(8));
        assert_eq!(
            restored
                .tooling()
                .unwrap()
                .snapshot_source(&restored.snapshot_id, cold.as_str())
                .unwrap()
                .text(),
            source
        );
        assert_eq!(backend.status_for(&cold).await["state"], "ready");
        assert!(evict(backend).await);
        assert_eq!(backend.status_for(&pinned).await["evicted"], true);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cold_caller_survives_a_shared_library_edit() {
        use std::fs;
        let root = std::env::temp_dir().join(format!("terrane-cold-caller-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let app = root.join("app/src/main.trn");
        let lib = root.join("lib/src/value.trn");
        fs::create_dir_all(app.parent().unwrap()).unwrap();
        fs::create_dir_all(lib.parent().unwrap()).unwrap();
        fs::write(
            root.join("lib/package.toml"),
            "package = 'example/lib'\nartifact = 'library'\n[namespaces]\n'example/lib' = 'src'\n",
        )
        .unwrap();
        fs::write(root.join("app/package.toml"),
            "package = 'app'\n[namespaces]\napp = 'src'\n[terrane-dependencies.example.lib]\npath = '../lib'\n").unwrap();
        let library = "namespace example/lib\npublic function value int;\n    return 1\n";
        let caller =
            "namespace app\nfrom /example/lib import value\nfunction main;\n    _ = value;\n";
        fs::write(&lib, library).unwrap();
        fs::write(&app, caller).unwrap();
        let app = Uri::from_file_path(app).unwrap();
        let lib = Uri::from_file_path(lib).unwrap();
        let (service, _socket) = tower_lsp_server::LspService::new(Backend::new);
        let backend = service.inner();
        for (uri, text) in [(&lib, library), (&app, caller)] {
            backend.update_document(uri.clone(), text.into(), 1).await;
            backend.semantic_document(uri).await.unwrap();
        }
        let previous = backend.status_for(&app).await["snapshotId"].clone();
        backend
            .update_document(lib.clone(), format!("# unsaved\n{library}"), 2)
            .await;
        let _active = backend.semantic_document(&lib).await.unwrap();
        assert_eq!(backend.status_for(&app).await["state"], "stale");
        assert!(evict(backend).await);
        assert_eq!(backend.status_for(&app).await["evicted"], true);
        let request = serde_json::from_value(serde_json::json!({
            "textDocument": {"uri": lib}, "position": {"line": 2, "character": 17},
            "includeTests": false,
        }))
        .unwrap();
        let result = backend.change_impact(request).await.unwrap();
        assert_eq!(result["dependants"][0]["anchor"], app.as_str(), "{result}");
        assert_eq!(
            result["dependants"][0]["impact"]["known"]["callers"][0]["item"]["name"],
            "main"
        );
        let loaded = backend.status_for(&app).await;
        assert_ne!(loaded["snapshotId"], previous);
        assert_eq!(loaded["state"], "ready");
        fs::remove_dir_all(root).unwrap();
    }
}
