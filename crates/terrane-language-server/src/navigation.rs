//! LSP projection of compiler queries. Never read a new copy of a file to
//! interpret an old byte span: even an unopened source may have changed on disk.

mod batch;
mod calls;
mod impact;

pub use batch::BatchParams;
pub use impact::ImpactParams;

use super::{Backend, Document, line_offset, position_units, status::Trace};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use terrane_compiler::SourceFile;
use terrane_compiler::tooling::{Availability, Location, ProtocolError, PublicSpan, ToolingEngine};
use tower_lsp_server::jsonrpc::{Error, ErrorCode, Result};
use tower_lsp_server::ls_types::{
    Location as LspLocation, Position, PositionEncodingKind, ProgressToken, Range, ReferenceParams,
    TextDocumentIdentifier, Uri,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnershipParams {
    text_document: TextDocumentIdentifier,
    position: Position,
    version: Option<i32>,
    work_done_token: Option<ProgressToken>,
}

pub(super) fn failure(error: &ProtocolError) -> Error {
    if error.code == "canceled" {
        return Error::request_cancelled();
    }
    Error {
        code: ErrorCode::ServerError(-32803),
        message: format!("{}: {}", error.code, error.message).into(),
        data: Some(json!(error)),
    }
}

fn indexed_position(
    source: &SourceFile,
    offset: usize,
    encoding: &PositionEncodingKind,
) -> Position {
    let lines = source.line_starts();
    let line = lines.partition_point(|&start| start <= offset) - 1;
    let prefix = &source.text()[lines[line]..offset];
    let column = if *encoding == PositionEncodingKind::UTF8 {
        prefix.len()
    } else {
        prefix.chars().map(|ch| position_units(ch, encoding)).sum()
    };
    Position::new(
        u32::try_from(line).expect("LSP line"),
        u32::try_from(column).expect("LSP column"),
    )
}

pub(super) fn indexed_range(
    source: &SourceFile,
    span: &PublicSpan,
    encoding: &PositionEncodingKind,
) -> Result<Range> {
    if source.text().get(span.start..span.end).is_none() {
        return Err(Error::content_modified());
    }
    Ok(Range::new(
        indexed_position(source, span.start, encoding),
        indexed_position(source, span.end, encoding),
    ))
}

fn indexed_offset(
    source: &SourceFile,
    position: Position,
    encoding: &PositionEncodingKind,
) -> Option<usize> {
    let start = *source
        .line_starts()
        .get(usize::try_from(position.line).ok()?)?;
    let line = source.text()[start..].split('\n').next()?;
    line_offset(line, start, position.character, encoding)
}

fn source_location(
    source: &SourceFile,
    location: &Location,
    encoding: &PositionEncodingKind,
) -> Result<LspLocation> {
    let uri = location
        .uri
        .parse::<Uri>()
        .map_err(|_| Error::internal_error())?;
    Ok(LspLocation::new(
        uri,
        indexed_range(source, &location.span, encoding)?,
    ))
}

pub(super) fn location(
    document: &Document,
    location: &Location,
    encoding: &PositionEncodingKind,
) -> Result<LspLocation> {
    let source = document
        .tooling()?
        .snapshot_source(&document.snapshot_id, &location.uri)
        .map_err(|error| failure(&error))?;
    source_location(source, location, encoding)
}

#[derive(Clone)]
struct Query {
    anchor: Uri,
    document: Document,
    encoding: PositionEncodingKind,
    report_blockers: bool,
    trace: Arc<Trace>,
}

impl Query {
    fn engine(&self) -> Result<&ToolingEngine> {
        self.document.tooling()
    }

    fn id(&self) -> &str {
        &self.document.snapshot_id
    }

    fn offset(&self, uri: &str, position: Position) -> std::result::Result<usize, ProtocolError> {
        let view = self
            .document
            .view
            .as_ref()
            .ok_or_else(|| ProtocolError::new("no-analysis", "snapshot unavailable"))?;
        let source = view.snapshot_source(self.id(), uri)?;
        indexed_offset(source, position, &self.encoding).ok_or_else(|| {
            ProtocolError::new(
                "invalid-position",
                "position is outside the document or splits a character",
            )
        })
    }

    fn selected(&self, position: Position) -> Result<usize> {
        self.offset(self.anchor.as_str(), position)
            .map_err(|error| Error::invalid_params(error.message))
    }

    fn location(&self, item: &Location) -> Result<LspLocation> {
        if self.trace.canceled() {
            return Err(Error::request_cancelled());
        }
        location(&self.document, item, &self.encoding)
    }

    fn locations(&self, items: &[Location]) -> Result<Vec<LspLocation>> {
        items.iter().map(|item| self.location(item)).collect()
    }

    fn header(&self) -> Value {
        json!({
            "snapshotId": self.id(), "version": self.document.version,
            "analysis": self.document.status.as_deref().and_then(|result| result.as_ref().ok()),
        })
    }
}

fn available<T>(fact: Availability<T>, project: impl FnOnce(T) -> Result<Value>) -> Result<Value> {
    match fact {
        Availability::Known(value) => {
            let mut map = serde_json::Map::new();
            map.insert("known".to_owned(), project(value)?);
            Ok(Value::Object(map))
        }
        Availability::Invalid => Ok(json!("invalid")),
        Availability::NotYetAnalyzed => Ok(json!("not-yet-analyzed")),
        Availability::Unresolved => Ok(json!("unresolved")),
        Availability::Unsupported => Ok(json!("unsupported")),
    }
}

enum Admission {
    Queue,
    Immediate,
}

impl Backend {
    /// Shared overload response for transport and query worker admission.
    #[must_use]
    pub fn server_busy() -> Error {
        Error {
            code: ErrorCode::ServerError(-32000),
            message: "Server busy; retry after outstanding requests finish".into(),
            data: None,
        }
    }

    fn query(&self, anchor: Uri, document: Document, trace: Arc<Trace>) -> Query {
        Query {
            anchor,
            document,
            trace,
            encoding: self
                .position_encoding
                .lock()
                .expect("position encoding lock")
                .clone(),
            report_blockers: self.report_navigation_errors.load(Ordering::Relaxed),
        }
    }

    async fn query_worker<R: Send + 'static>(
        &self,
        admission: Admission,
        work: impl FnOnce() -> Result<R> + Send + 'static,
    ) -> Result<R> {
        // Waiters for document preparation do not spend worker capacity.
        // The worker owns the permit even if its request is canceled.
        let workers = self.query_workers.clone();
        let permit = match admission {
            Admission::Queue => workers
                .acquire_owned()
                .await
                .map_err(|_| Error::internal_error())?,
            Admission::Immediate => workers
                .try_acquire_owned()
                .map_err(|_| Self::server_busy())?,
        };
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            work()
        })
        .await
        .map_err(|_| Error::internal_error())?
    }

    /// Run syntax work with the same bounded admission as semantic queries,
    /// without requiring a prepared graph for lexical highlighting.
    pub(super) async fn syntax_worker<R: Send + 'static>(
        &self,
        uri: Uri,
        version: i32,
        text: Arc<str>,
        work: impl FnOnce(&Uri, &Arc<str>) -> Option<R> + Send + 'static,
    ) -> Result<Option<R>> {
        let documents = self.documents.clone();
        self.query_worker(Admission::Queue, move || {
            let current = || {
                documents
                    .blocking_read()
                    .get(&uri)
                    .is_some_and(|doc| doc.version == version && Arc::ptr_eq(&doc.text, &text))
            };
            if !current() {
                return Err(Error::content_modified());
            }
            let result = work(&uri, &text);
            if !current() {
                return Err(Error::content_modified());
            }
            Ok(result)
        })
        .await
    }

    async fn run<R: Send + 'static>(
        &self,
        query: Query,
        admission: Admission,
        work: impl FnOnce(Query) -> Result<R> + Send + 'static,
    ) -> Result<R> {
        let revision = query
            .document
            .prepared_at
            .ok_or_else(Error::content_modified)?
            .revision;
        let current = self.overlay_revision.clone();
        let documents = self.documents.clone();
        let anchor = query.anchor.clone();
        let view = query.document.view.clone();
        // A change outside this graph can advance the workspace revision
        // without displacing this view. Only lock documents on contention.
        let unchanged =
            |document: Option<&Document>, view: Option<&Arc<ToolingEngine>>, current: usize| {
                document.is_some_and(|doc| {
                    doc.prepared_at.is_some_and(|last| last.revision == current)
                        && doc
                            .view
                            .as_ref()
                            .zip(view)
                            .is_some_and(|(a, b)| Arc::ptr_eq(a, b))
                })
            };
        let result = self
            .query_worker(admission, move || {
                if current.load(Ordering::Relaxed) != revision
                    && !unchanged(
                        documents.blocking_read().get(&query.anchor),
                        query.document.view.as_ref(),
                        current.load(Ordering::Relaxed),
                    )
                {
                    return Err(Error::content_modified());
                }
                work(query)
            })
            .await;
        if self.overlay_revision.load(Ordering::Relaxed) != revision
            && !unchanged(
                self.documents.read().await.get(&anchor),
                view.as_ref(),
                self.overlay_revision.load(Ordering::Relaxed),
            )
        {
            return Err(Error::content_modified());
        }
        result
    }

    async fn current(&self, uri: &Uri, version: Option<i32>, trace: Arc<Trace>) -> Result<Query> {
        let document = self
            .semantic_document(uri)
            .await
            .ok_or_else(Error::content_modified)?;
        if version.is_some_and(|expected| document.version != expected) {
            return Err(Error::content_modified());
        }
        document.tooling()?;
        Ok(self.query(uri.clone(), document, trace))
    }

    pub(super) async fn find_references(
        &self,
        params: ReferenceParams,
    ) -> Result<Option<Vec<LspLocation>>> {
        let position = params.text_document_position.position;
        let uri = &params.text_document_position.text_document.uri;
        let include_declaration = params.context.include_declaration;
        self.tracked(
            uri,
            "Find references",
            params.work_done_progress_params.work_done_token,
            |trace| async move {
                let Some(document) = self.semantic_document(uri).await else {
                    return Ok(None);
                };
                let query = self.query(uri.clone(), document, trace);
                self.run(query, Admission::Queue, move |query| {
                    let Some(view) = query.document.view.as_ref() else {
                        return query
                            .document
                            .navigation(Ok(Availability::Invalid), query.report_blockers);
                    };
                    let Ok(offset) = query.selected(position) else {
                        return Ok(None);
                    };
                    query.trace.phase("finding-references");
                    let Some(references) = query.document.navigation(
                        view.reference_locations(
                            query.id(),
                            query.anchor.as_str(),
                            offset,
                            include_declaration,
                            || query.trace.canceled(),
                        ),
                        query.report_blockers,
                    )?
                    else {
                        return Ok(None);
                    };
                    query.trace.phase("converting-locations");
                    query.locations(&references).map(Some)
                })
                .await
            },
        )
        .await
    }

    /// Explain the compiler decision at one specific value use.
    ///
    /// # Errors
    /// Returns a request error if the position or requested revision is invalid.
    pub async fn explain_ownership(&self, params: OwnershipParams) -> Result<Value> {
        let uri = &params.text_document.uri;
        self.tracked(uri, "Explain ownership", params.work_done_token, |trace| async move {
            let query = self.current(uri, params.version, trace).await?;
            self.run(query, Admission::Queue, move |query| {
                let offset = query.selected(params.position)?;
                query.trace.phase("explaining-ownership");
                let fact = query.engine()?.explain_ownership(query.id(), query.anchor.as_str(), offset).map_err(|error| failure(&error))?;
                let mut response = query.header();
                response["explanation"] = available(fact, |explanation| {
                    let evidence = explanation.evidence.iter().map(|item| {
                        Ok(json!({ "role": item.role, "location": query.location(&item.location)? }))
                    }).collect::<Result<Vec<_>>>()?;
                    Ok(json!({
                        "action": explanation.action, "reason": explanation.reason,
                        "implicit": explanation.implicit, "location": query.location(&explanation.location)?,
                        "evidence": evidence,
                    }))
                })?;
                Ok(response)
            }).await
        }).await
    }
}
