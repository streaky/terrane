use super::{Admission, Backend, Document, Query, failure, indexed_offset, indexed_range};
use crate::status::Trace;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::Arc;
use terrane_compiler::SourceFile;
use terrane_compiler::tooling::{Availability, CallGroup, CallItem, Location};
use tower_lsp_server::jsonrpc::{Error, Result};
use tower_lsp_server::ls_types::{
    CallHierarchyIncomingCall, CallHierarchyIncomingCallsParams, CallHierarchyItem,
    CallHierarchyOutgoingCall, CallHierarchyOutgoingCallsParams, CallHierarchyPrepareParams,
    PositionEncodingKind, SymbolKind, Uri,
};

/// A library declaration reached from an application must expand in the
/// application's graph, even if the library file has never been opened.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Context {
    anchor: Uri,
    snapshot_id: String,
    identity: String,
}

pub(super) fn item_for(
    source: &SourceFile,
    item: &CallItem,
    encoding: &PositionEncodingKind,
) -> Result<CallHierarchyItem> {
    Ok(CallHierarchyItem {
        name: item.name.clone(),
        kind: if item.method {
            SymbolKind::METHOD
        } else {
            SymbolKind::FUNCTION
        },
        tags: None,
        detail: Some(item.identity.clone()),
        uri: item
            .selection
            .uri
            .parse()
            .map_err(|_| Error::internal_error())?,
        range: indexed_range(source, &item.declaration.span, encoding)?,
        selection_range: indexed_range(source, &item.selection.span, encoding)?,
        data: None,
    })
}

impl Query {
    pub(super) fn item(&self, item: &CallItem) -> Result<CallHierarchyItem> {
        let source = self
            .engine()?
            .snapshot_source(self.id(), &item.selection.uri)
            .map_err(|error| failure(&error))?;
        let mut selected = item_for(source, item, &self.encoding)?;
        selected.data = Some(
            json!({"anchor": self.anchor, "snapshotId": self.id(), "identity": item.identity}),
        );
        Ok(selected)
    }

    fn checked_item(&self, identity: &str, item: &CallHierarchyItem) -> Result<CallItem> {
        let engine = self.engine()?;
        let source = engine
            .exact_snapshot_source(self.id(), item.uri.as_str())
            .ok_or_else(Error::content_modified)?;
        let offset = indexed_offset(source, item.selection_range.start, &self.encoding)
            .ok_or_else(Error::content_modified)?;
        let fact = engine
            .call_item_cancellable(self.id(), item.uri.as_str(), offset, || {
                self.trace.canceled()
            })
            .map_err(|error| failure(&error))?;
        let Availability::Known(selected) = fact else {
            return Err(Error::content_modified());
        };
        if selected.identity != identity
            || selected.selection.uri != item.uri.as_str()
            || item_for(source, &selected, &self.encoding)? != *item
        {
            return Err(Error::content_modified());
        }
        Ok(selected)
    }

    fn site_ranges(&self, group: &CallGroup) -> Result<Vec<tower_lsp_server::ls_types::Range>> {
        group
            .sites
            .iter()
            .map(|site| self.location(site).map(|location| location.range))
            .collect()
    }

    fn incoming_groups(
        &self,
        selection: &Location,
    ) -> Result<Vec<(Location, CallHierarchyIncomingCall)>> {
        self.trace.phase("finding-callers");
        let calls = self.engine()?.incoming_calls_cancellable(
            self.id(),
            &selection.uri,
            selection.span.start,
            || self.trace.canceled(),
        );
        let Some(groups) = self.document.navigation(calls, self.report_blockers)? else {
            return Ok(Vec::new());
        };
        groups
            .into_iter()
            .map(|group| {
                let call = CallHierarchyIncomingCall {
                    from: self.item(&group.item)?,
                    from_ranges: self.site_ranges(&group)?,
                };
                Ok((group.item.selection, call))
            })
            .collect()
    }
}

fn context_for(item: &mut CallHierarchyItem) -> Result<Context> {
    let data = item
        .data
        .take()
        .ok_or_else(|| Error::invalid_params("missing Terrane call hierarchy context"))?;
    serde_json::from_value(data).map_err(|error| Error::invalid_params(error.to_string()))
}

fn production_package(doc: &Document) -> bool {
    doc.status
        .as_deref()
        .and_then(|status| status.as_ref().ok())
        .is_some_and(|status| status.scope.tier.is_none() && status.scope.manifest.is_some())
}

impl Backend {
    async fn hierarchy_target(
        &self,
        context: Context,
        item: CallHierarchyItem,
        trace: Arc<Trace>,
    ) -> Result<(Query, CallItem)> {
        // A client-supplied anchor is not a request to prepare that package.
        // Validate the selection against retained facts before refreshing.
        let Context {
            anchor,
            snapshot_id,
            identity,
        } = context;
        let document = self
            .documents
            .read()
            .await
            .get(&anchor)
            .filter(|doc| doc.view.is_some() && doc.snapshot_id == snapshot_id)
            .cloned()
            .ok_or_else(Error::content_modified)?;
        let retained = self.query(anchor.clone(), document, trace.clone());
        trace.phase("resolving-target");
        let target = Self::run_worker(self.query_workers.clone(), Admission::Queue, move || {
            retained.checked_item(&identity, &item)
        })
        .await?;
        let query = self.current(&anchor, None, trace).await?;
        if query.id() != snapshot_id {
            return Err(Error::content_modified());
        }
        Ok((query, target))
    }

    pub(crate) async fn prepare_calls(
        &self,
        params: CallHierarchyPrepareParams,
    ) -> Result<Option<Vec<CallHierarchyItem>>> {
        let uri = &params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;
        self.tracked(
            uri,
            "Prepare call hierarchy",
            params.work_done_progress_params.work_done_token,
            |trace| async move {
                let query = self.current(uri, None, trace).await?;
                self.run(query, Admission::Queue, move |query| {
                    query.trace.phase("resolving-calls");
                    let offset = query.selected(position)?;
                    let fact = query.engine()?.call_item_cancellable(
                        query.id(),
                        query.anchor.as_str(),
                        offset,
                        || query.trace.canceled(),
                    );
                    let Some(item) = query.document.navigation(fact, query.report_blockers)? else {
                        return Ok(None);
                    };
                    Ok(Some(vec![query.item(&item)?]))
                })
                .await
            },
        )
        .await
    }

    /// Consider only open package graphs that actually contained this source,
    /// never every directory on disk. Refresh a stale graph before using it.
    /// Convert each graph to its answer before requesting the next one. A
    /// large workspace search must not pin every compiler graph at once.
    pub(super) async fn map_dependants<R: Send + 'static>(
        &self,
        root: &Query,
        target: Arc<Location>,
        work: impl Fn(Query, &Location) -> Result<R> + Clone + Send + 'static,
    ) -> Result<Vec<R>> {
        let mut candidates = {
            let documents = self.documents.read().await;
            documents
                .iter()
                .filter_map(|(uri, doc)| {
                    if doc.snapshot_id == root.id() || !production_package(doc) {
                        return None;
                    }
                    let included = doc.evicted.as_ref().map_or_else(
                        || {
                            doc.view.as_ref().is_some_and(|engine| {
                                engine.is_dependency_source(&doc.snapshot_id, &target.uri)
                            })
                        },
                        |dependencies| dependencies.contains(&target.uri),
                    );
                    included.then(|| (doc.snapshot_id.clone(), uri.clone()))
                })
                .collect::<Vec<_>>()
        };
        candidates.sort_unstable_by(|a, b| a.1.as_str().cmp(b.1.as_str()));
        let mut visited = BTreeSet::new();
        let mut answers = Vec::new();
        for (id, anchor) in candidates {
            if visited.contains(&id) {
                continue;
            }
            root.trace.phase("checking-dependants");
            let doc = self
                .semantic_document(&anchor)
                .await
                .ok_or_else(Error::content_modified)?;
            if doc.snapshot_id != root.id()
                && doc.view.as_ref().is_none_or(|view| {
                    production_package(&doc)
                        && view.is_dependency_source(&doc.snapshot_id, &target.uri)
                })
            {
                visited.insert(id);
                if let Some(view) = doc.view.as_ref() {
                    let original = root
                        .engine()?
                        .snapshot_source(root.id(), &target.uri)
                        .map_err(|error| failure(&error))?;
                    let other = view
                        .snapshot_source(&doc.snapshot_id, &target.uri)
                        .map_err(|error| failure(&error))?;
                    if original.text() != other.text() {
                        return Err(Error::content_modified());
                    }
                }
                let query = self.query(anchor, doc, root.trace.clone());
                let target = target.clone();
                let work = work.clone();
                answers.push(
                    self.run(query, Admission::Queue, move |query| work(query, &target))
                        .await?,
                );
            }
        }
        // A shared source could have changed while the last application was
        // being prepared, after the root's own query had already completed.
        let documents = self.documents.read().await;
        if !documents.get(&root.anchor).is_some_and(|doc| {
            doc.prepared_at.is_some_and(|pass| {
                pass.revision
                    == self
                        .overlay_revision
                        .load(std::sync::atomic::Ordering::Relaxed)
            }) && doc.snapshot_id == root.id()
        }) {
            return Err(Error::content_modified());
        }
        Ok(answers)
    }

    pub(crate) async fn incoming(
        &self,
        mut params: CallHierarchyIncomingCallsParams,
    ) -> Result<Option<Vec<CallHierarchyIncomingCall>>> {
        let context = context_for(&mut params.item)?;
        let anchor = context.anchor.clone();
        self.tracked(
            &anchor,
            "Find incoming calls",
            params.work_done_progress_params.work_done_token,
            |trace| async move {
                let (query, target) = self.hierarchy_target(context, params.item, trace).await?;
                let selection = Arc::new(target.selection);
                let selected = selection.clone();
                let primary = self
                    .run(query.clone(), Admission::Queue, move |query| {
                        query.incoming_groups(&selected)
                    })
                    .await?;
                let others = self
                    .map_dependants(&query, selection, |query, location| {
                        query.incoming_groups(location)
                    })
                    .await?;
                let mut seen = BTreeSet::new();
                let incoming = primary
                    .into_iter()
                    .chain(others.into_iter().flatten())
                    .filter_map(|(location, call)| seen.insert(location).then_some(call))
                    .collect();
                Ok(Some(incoming))
            },
        )
        .await
    }

    pub(crate) async fn outgoing(
        &self,
        mut params: CallHierarchyOutgoingCallsParams,
    ) -> Result<Option<Vec<CallHierarchyOutgoingCall>>> {
        let context = context_for(&mut params.item)?;
        let anchor = context.anchor.clone();
        self.tracked(
            &anchor,
            "Find outgoing calls",
            params.work_done_progress_params.work_done_token,
            |trace| async move {
                let (query, target) = self.hierarchy_target(context, params.item, trace).await?;
                self.run(query, Admission::Queue, move |query| {
                    query.trace.phase("finding-callees");
                    let selected = target.selection;
                    let calls = query.engine()?.outgoing_calls_cancellable(
                        query.id(),
                        &selected.uri,
                        selected.span.start,
                        || query.trace.canceled(),
                    );
                    let Some(groups) = query.document.navigation(calls, query.report_blockers)?
                    else {
                        return Ok(None);
                    };
                    let outgoing = groups
                        .iter()
                        .map(|group| {
                            Ok(CallHierarchyOutgoingCall {
                                to: query.item(&group.item)?,
                                from_ranges: query.site_ranges(group)?,
                            })
                        })
                        .collect::<Result<_>>()?;
                    Ok(Some(outgoing))
                })
                .await
            },
        )
        .await
    }
}
