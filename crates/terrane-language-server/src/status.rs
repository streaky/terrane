//! Preparation is document-owned. A request joins it but never owns the worker:
//! cancellation or a short wait cannot strand sibling publication or retirement.

use super::{Backend, Document, SEMANTIC_REFRESH_INTERVAL};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use terrane_compiler::tooling::AnalysisState;
use tokio::sync::watch;
use tower_lsp_server::jsonrpc::{Error, Result};
use tower_lsp_server::ls_types::{ProgressToken, TextDocumentIdentifier, Uri};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StatusParams {
    text_document: TextDocumentIdentifier,
}

#[derive(Clone, Copy, Debug, Default)]
struct Pass {
    // Edits can share a queue slot, but not the requests waiting on its text.
    generation: u64,
    phase: Option<&'static str>,
    started: Option<Instant>,
    queued: Duration,
    elapsed: Duration,
}

#[derive(Debug)]
pub(super) struct Readiness {
    pass: watch::Sender<Pass>,
    queries: Mutex<Queries>,
    last_use: Mutex<Instant>,
}

impl Default for Readiness {
    fn default() -> Self {
        Self {
            pass: watch::channel(Pass::default()).0,
            queries: Mutex::default(),
            last_use: Mutex::new(Instant::now()),
        }
    }
}

impl Readiness {
    pub(super) fn touch(&self) {
        *self.last_use.lock().expect("last use") = Instant::now();
    }

    pub(super) fn last_use(&self) -> Instant {
        *self.last_use.lock().expect("last use")
    }

    pub(super) fn has_waiters(&self) -> bool {
        self.pass.receiver_count() != 0
    }

    // The documents write lock excludes the worker's transition from queued
    // to running. Keep the queue position, but never reuse a running pass:
    // it already owns the old text and reports progress against that edit.
    pub(super) fn for_edit(previous: Option<&Document>) -> Arc<Self> {
        if let Some(document) = previous {
            document.readiness.supersede();
            if document.readiness.pass.borrow().phase == Some("queued") {
                return document.readiness.clone();
            }
        }
        Arc::default()
    }

    pub(super) fn supersede(&self) {
        self.pass.send_modify(|pass| pass.generation += 1);
    }

    fn queue(&self) -> bool {
        self.pass.send_if_modified(|pass| {
            if pass.phase.is_some() {
                return false;
            }
            *pass = Pass {
                generation: pass.generation,
                phase: Some("queued"),
                started: Some(Instant::now()),
                ..Pass::default()
            };
            true
        })
    }

    pub(super) fn phase(&self, phase: &'static str) {
        self.pass.send_if_modified(|pass| {
            if pass.phase == Some("queued") {
                pass.queued = pass.started.map_or(Duration::ZERO, |time| time.elapsed());
            }
            pass.phase = Some(phase);
            true
        });
    }

    fn finish(&self) {
        self.pass.send_if_modified(|pass| {
            pass.phase = None;
            pass.elapsed = pass
                .started
                .take()
                .map_or(Duration::ZERO, |time| time.elapsed());
            true
        });
    }
}

struct PreparationGuard(Arc<Readiness>);

impl Drop for PreparationGuard {
    fn drop(&mut self) {
        self.0.finish();
    }
}

#[derive(Debug, Default)]
struct Queries {
    active: Vec<Arc<Trace>>,
    last: Option<Value>,
}

#[derive(Debug)]
pub(super) struct Trace {
    operation: &'static str,
    started: Instant,
    phase: watch::Sender<&'static str>,
    canceled: AtomicBool,
    timings: Mutex<Timings>,
}

#[derive(Default, Debug)]
struct Timings {
    prepared: Option<Duration>,
    searched: Option<Duration>,
}

impl Trace {
    pub(super) fn phase(&self, phase: &'static str) {
        let mut timings = self.timings.lock().expect("query timings");
        let elapsed = self.started.elapsed();
        timings.prepared.get_or_insert(elapsed);
        if phase == "converting-locations" {
            timings.searched = Some(elapsed);
        }
        // A blocking worker can finish a phase just as its waiting request is dropped.
        self.phase.send_if_modified(|current| {
            if *current == "finished" {
                return false;
            }
            *current = phase;
            true
        });
    }

    pub(super) fn canceled(&self) -> bool {
        self.canceled.load(Ordering::Relaxed)
    }

    fn report(&self, outcome: Option<&str>) -> Value {
        let timings = self.timings.lock().expect("query timings");
        let elapsed = self.started.elapsed();
        let prepared = timings.prepared.unwrap_or(elapsed);
        let searched = timings.searched.unwrap_or(elapsed);
        json!({
            "operation": self.operation, "phase": *self.phase.borrow(), "outcome": outcome,
            "elapsedMs": elapsed.as_millis(), "waitMs": prepared.as_millis(),
            "searchMs": searched.saturating_sub(prepared).as_millis(),
            "conversionMs": elapsed.saturating_sub(searched).as_millis(),
        })
    }
}

struct RequestGuard {
    tracker: Arc<Readiness>,
    trace: Arc<Trace>,
    outcome: &'static str,
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        self.trace.canceled.store(true, Ordering::Relaxed);
        let mut queries = self.tracker.queries.lock().expect("active queries");
        queries
            .active
            .retain(|trace| !Arc::ptr_eq(trace, &self.trace));
        queries.last = Some(self.trace.report(Some(self.outcome)));
        self.trace.phase.send_replace("finished");
    }
}

impl Backend {
    /// Read-only status; never acquires a preparation gate or a compiler lock.
    ///
    /// # Errors
    /// Returns a JSON-RPC error if reporting fails.
    pub async fn analysis_status(&self, params: StatusParams) -> Result<Value> {
        Ok(self.status_for(&params.text_document.uri).await)
    }

    pub(super) async fn status_for(&self, uri: &Uri) -> Value {
        let documents = self.documents.read().await;
        let Some(document) = documents.get(uri) else {
            return json!({ "state": "not-open", "retry": "open-document" });
        };
        let revision = self.overlay_revision.load(Ordering::Relaxed);
        let pass = *document.readiness.pass.borrow();
        let prepared = document.prepared_at;
        let outdated = prepared.is_none_or(|previous| previous.revision != revision);
        let analysis = document.status.as_deref();
        let status = analysis.and_then(|result| result.as_ref().ok());
        let phase = pass.phase.filter(|_| !document.prepared_for(revision));
        let (state, retry) = match phase {
            Some("queued") => ("queued", "wait"),
            Some(_) => ("preparing", "wait"),
            None if outdated => ("stale", "refresh"),
            None => match status.map(|status| status.state) {
                Some(AnalysisState::Ready) => ("ready", "none"),
                Some(AnalysisState::Blocked) => ("blocked", "fix-input"),
                Some(AnalysisState::NotYetAnalyzed) => ("not-yet-analyzed", "refresh"),
                None => ("failed", "check-error"),
            },
        };
        let queries = document.readiness.queries.lock().expect("active queries");
        json!({
            "state": state, "retry": retry, "phase": phase,
            "elapsedMs": pass.started.map_or(pass.elapsed, |time| time.elapsed()).as_millis(),
            "queuedMs": pass.queued.as_millis(),
            "requestedVersion": document.version, "analyzedVersion": document.analyzed_version,
            "snapshotId": document.view.as_ref().map(|_| &document.snapshot_id),
            "evicted": document.evicted.is_some(),
            "lastSuccessfulSnapshotId": document.last_success.as_deref(),
            "scope": status.map(|status| &status.scope),
            "blocker": status.and_then(|status| status.blocker.as_ref()),
            "error": analysis.and_then(|result| result.as_ref().err()),
            "refreshDue": prepared.is_some_and(|last| last.at.elapsed() >= SEMANTIC_REFRESH_INTERVAL),
            "queries": queries.active.iter().map(|trace| trace.report(None)).collect::<Vec<_>>(),
            "lastQuery": queries.last,
        })
    }

    pub(super) fn queue_preparation(&self, uri: &Uri, tracker: &Arc<Readiness>) {
        if tracker.queue() {
            let backend = self.clone();
            let uri = uri.clone();
            let tracker = tracker.clone();
            tokio::spawn(async move { backend.prepare_queued(uri, tracker).await });
        }
    }

    async fn prepare_queued(&self, uri: Uri, tracker: Arc<Readiness>) {
        let pass = PreparationGuard(tracker.clone());
        loop {
            let preparation = self.preparation_for(&uri).await;
            // Only claim the latest text once admitted. A sibling may have
            // prepared it in the meantime. Finish or claim the slot under the
            // read lock so a concurrent edit cannot inherit a retiring worker.
            let text = {
                let documents = self.documents.read().await;
                let Some(document) = documents.get(&uri) else {
                    return;
                };
                if !Arc::ptr_eq(&document.readiness, &tracker) {
                    return;
                }
                if document.prepared_for(self.overlay_revision.load(Ordering::Relaxed)) {
                    drop(pass);
                    return;
                }
                tracker.phase("waiting-for-compiler");
                document.text.clone()
            };
            let revision = self.analyze(&uri, &text, preparation, &tracker).await;
            if revision == self.overlay_revision.load(Ordering::Relaxed) {
                return;
            }
            // A different document can invalidate this pass. An edit to
            // this document already scheduled its own successor.
            let documents = self.documents.read().await;
            if !documents
                .get(&uri)
                .is_some_and(|doc| Arc::ptr_eq(&doc.readiness, &tracker))
            {
                return;
            }
            tracker.phase("queued");
        }
    }

    /// Refresh on a document edit or after the external-input check interval.
    /// A hot snapshot needs no global lock, even while another package prepares.
    pub(super) async fn semantic_document(&self, uri: &Uri) -> Option<Document> {
        self.wait_for_document(uri, None).await
    }

    pub(super) async fn wait_for_document(
        &self,
        uri: &Uri,
        wait_ms: Option<u32>,
    ) -> Option<Document> {
        let (text, mut watch, generation) = {
            let documents = self.documents.read().await;
            let document = documents.get(uri)?;
            document.readiness.touch();
            if document.prepared_for(self.overlay_revision.load(Ordering::Relaxed)) {
                return Some(document.clone());
            }
            let tracker = &document.readiness;
            self.queue_preparation(uri, tracker);
            if wait_ms == Some(0) {
                return None;
            }
            // Subscribe and capture the generation under the documents lock.
            // A later edit must be observable even if several updates coalesce.
            let generation = tracker.pass.borrow().generation;
            (document.text.clone(), tracker.pass.subscribe(), generation)
        };
        let ready = async {
            let pass = watch
                .wait_for(|pass| pass.generation != generation || pass.phase.is_none())
                .await
                .ok()?;
            (pass.generation == generation).then_some(())
        };
        if let Some(ms) = wait_ms {
            tokio::time::timeout(Duration::from_millis(ms.into()), ready)
                .await
                .ok()??;
        } else {
            ready.await?;
        }
        let documents = self.documents.read().await;
        let current = documents.get(uri)?;
        (Arc::ptr_eq(&text, &current.text)
            && current
                .prepared_at
                .is_some_and(|pass| pass.revision == self.overlay_revision.load(Ordering::Relaxed)))
        .then(|| current.clone())
    }

    pub(super) async fn tracked<R, F, Fut>(
        &self,
        uri: &Uri,
        operation: &'static str,
        token: Option<ProgressToken>,
        request: F,
    ) -> Result<R>
    where
        F: FnOnce(Arc<Trace>) -> Fut,
        Fut: Future<Output = Result<R>>,
    {
        let tracker = self
            .documents
            .read()
            .await
            .get(uri)
            .map_or_else(Arc::default, |doc| doc.readiness.clone());
        let trace = Arc::new(Trace {
            operation,
            started: Instant::now(),
            phase: watch::channel("waiting-for-analysis").0,
            canceled: AtomicBool::new(false),
            timings: Mutex::default(),
        });
        tracker
            .queries
            .lock()
            .expect("active queries")
            .active
            .push(trace.clone());
        let mut guard = RequestGuard {
            tracker,
            trace: trace.clone(),
            outcome: "canceled",
        };
        // The progress task also finishes the token if tower drops the request
        // future on $/cancelRequest. A canceled waiter does not cancel the pass.
        let progress = token.map(|token| {
            let client = self.client.clone();
            let mut phases = trace.phase.subscribe();
            let mut pass = guard.tracker.pass.subscribe();
            tokio::spawn(async move {
                let progress = client.progress(token, operation).begin().await;
                loop {
                    let operation = *phases.borrow_and_update();
                    if operation == "finished" {
                        break;
                    }
                    let preparation = pass.borrow_and_update().phase;
                    progress.report(preparation.unwrap_or(operation)).await;
                    tokio::select! {
                        changed = phases.changed() => if changed.is_err() { break; },
                        changed = pass.changed() => if changed.is_err() { break; },
                    }
                }
                progress.finish().await;
            })
        });
        let result = request(trace).await;
        guard.outcome = if result.is_ok() {
            "completed"
        } else {
            "failed"
        };
        drop(guard);
        if let Some(progress) = progress {
            progress.await.map_err(|_| Error::internal_error())?;
        }
        result
    }
}
