mod analysis;
mod memory;
mod navigation;
mod preparation;
mod status;

pub use navigation::{BatchParams, ImpactParams, OwnershipParams};
use status::Readiness;
pub use status::StatusParams;

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use terrane_compiler::highlight::{Highlight, HighlightKind, highlight};
use terrane_compiler::rust_interop::projection::NativeInterfaceItem;
use terrane_compiler::tooling::{
    AnalysisState, AnalysisStatus, Availability, DiagnosticProjection, EditorPackage, EditorSource,
    EditorWorkspace, ProjectedSymbol, ProtocolError, ToolingEngine,
};
#[cfg(test)]
use terrane_compiler::{Diagnostic as TerraneDiagnostic, Severity};
use terrane_compiler::{SourceFile, Span};
use tokio::sync::{RwLock, Semaphore};
use tower_lsp_server::jsonrpc::{Error as JsonRpcError, ErrorCode, Result};
use tower_lsp_server::ls_types::request::{GotoImplementationParams, GotoImplementationResponse};
use tower_lsp_server::ls_types::{
    CallHierarchyIncomingCall, CallHierarchyIncomingCallsParams, CallHierarchyItem,
    CallHierarchyOptions, CallHierarchyOutgoingCall, CallHierarchyOutgoingCallsParams,
    CallHierarchyPrepareParams, CallHierarchyServerCapability, CodeAction, CodeActionKind,
    CodeActionOrCommand, CodeActionParams, CodeActionProviderCapability, CodeActionResponse,
    CompletionItem, CompletionItemKind, CompletionOptions, CompletionParams, CompletionResponse,
    Diagnostic, DiagnosticSeverity, DidChangeTextDocumentParams, DidChangeWorkspaceFoldersParams,
    DidCloseTextDocumentParams, DidOpenTextDocumentParams, DocumentChanges,
    DocumentFormattingParams, DocumentSymbol, DocumentSymbolParams, DocumentSymbolResponse,
    Documentation, GotoDefinitionParams, GotoDefinitionResponse, Hover, HoverContents, HoverParams,
    HoverProviderCapability, ImplementationProviderCapability, InitializeParams, InitializeResult,
    InitializedParams, InlayHint, InlayHintKind, InlayHintOptions, InlayHintParams,
    InlayHintServerCapabilities, Location as LspLocation, MarkedString, MarkupContent, MarkupKind,
    MessageType, NumberOrString, OneOf, OptionalVersionedTextDocumentIdentifier,
    ParameterInformation, ParameterLabel, Position, PositionEncodingKind, Range, ReferenceOptions,
    ReferenceParams, RenameParams, SemanticToken, SemanticTokenModifier, SemanticTokenType,
    SemanticTokens, SemanticTokensFullOptions, SemanticTokensLegend, SemanticTokensOptions,
    SemanticTokensParams, SemanticTokensResult, SemanticTokensServerCapabilities,
    ServerCapabilities, ServerInfo, SignatureHelp, SignatureHelpOptions, SignatureHelpParams,
    SignatureInformation, SymbolKind, TextDocumentEdit, TextDocumentIdentifier,
    TextDocumentSyncCapability, TextDocumentSyncKind, TextEdit, Uri, WorkDoneProgressOptions,
    WorkspaceEdit, WorkspaceFoldersServerCapabilities, WorkspaceServerCapabilities,
};
use tower_lsp_server::{Client, LanguageServer};

const TOKEN_TYPES: [SemanticTokenType; 11] = [
    SemanticTokenType::COMMENT,
    SemanticTokenType::KEYWORD,
    SemanticTokenType::NUMBER,
    SemanticTokenType::STRING,
    SemanticTokenType::OPERATOR,
    SemanticTokenType::NAMESPACE,
    SemanticTokenType::TYPE,
    SemanticTokenType::FUNCTION,
    SemanticTokenType::PARAMETER,
    SemanticTokenType::PROPERTY,
    SemanticTokenType::VARIABLE,
];
const SEMANTIC_REFRESH_INTERVAL: std::time::Duration = std::time::Duration::from_secs(1);

#[derive(Clone, Copy, Debug)]
struct Preparation {
    at: std::time::Instant,
    revision: usize,
}

#[derive(Clone, Debug)]
struct Document {
    text: Arc<str>,
    version: i32,
    snapshot_id: String,
    owner: Option<preparation::Owner>,
    prepared_at: Option<Preparation>,
    published_diagnostics: Option<Arc<[DiagnosticProjection]>>,
    readiness: Arc<Readiness>,
    status: Option<Arc<std::result::Result<AnalysisStatus, ProtocolError>>>,
    analyzed_version: Option<i32>,
    last_success: Option<Arc<str>>,
    view: Option<Arc<ToolingEngine>>,
    // Eviction must not make an open application disappear from incoming calls.
    evicted: Option<Arc<HashSet<String>>>,
    generated_source: bool,
}

impl Document {
    fn tooling(&self) -> Result<&ToolingEngine> {
        self.view.as_deref().ok_or_else(|| {
            self.status
                .as_deref()
                .and_then(|status| status.as_ref().err())
                .map_or_else(JsonRpcError::content_modified, navigation::failure)
        })
    }

    fn prepared_for(&self, revision: usize) -> bool {
        self.prepared_at.is_some_and(|last| {
            last.revision == revision && last.at.elapsed() < SEMANTIC_REFRESH_INTERVAL
        })
    }

    fn record_analysis(
        &mut self,
        published: &Arc<std::result::Result<AnalysisStatus, ProtocolError>>,
        success: Option<&Arc<str>>,
        view: Option<&Arc<ToolingEngine>>,
    ) {
        self.status = Some(published.clone());
        self.evicted = None;
        self.readiness.touch();
        self.view = view.cloned();
        self.analyzed_version = self.view.as_ref().map(|_| self.version);
        if let Some(success) = success {
            self.last_success = Some(success.clone());
        }
    }

    // An unavailable package graph is not evidence that a symbol has no uses.
    fn navigation<T>(
        &self,
        fact: std::result::Result<Availability<T>, ProtocolError>,
        report_blockers: bool,
    ) -> Result<Option<T>> {
        let failure = match fact {
            Ok(Availability::Known(value)) => return Ok(Some(value)),
            Ok(Availability::Invalid) => None,
            Err(error) => Some(error),
            Ok(_) => return Ok(None),
        };
        let blocker = self
            .published_diagnostics
            .as_deref()
            .and_then(|diagnostics| diagnostics.iter().find(|item| item.severity == "error"));
        // Editors may request definitions implicitly while the user types.
        // Published diagnostics already explain invalid code; don't turn it
        // into an error notification on every hover.
        if !report_blockers && (blocker.is_some() || failure.is_none()) {
            return Ok(None);
        }
        let (code, message) = if let Some(blocker) = blocker {
            (blocker.code.as_str(), blocker.message.as_str())
        } else if let Some(error) = &failure {
            (error.code.as_str(), error.message.as_str())
        } else {
            ("invalid-analysis", "package analysis is invalid")
        };
        Err(JsonRpcError {
            code: ErrorCode::ServerError(-32803), // LSP RequestFailed
            message: format!("Navigation unavailable ({code}): {message}").into(),
            data: None,
        })
    }
}

#[derive(Debug)]
struct Analysis {
    snapshot_id: String,
    source_texts: HashMap<Uri, Arc<str>>,
    diagnostics: Vec<DiagnosticProjection>,
    status: std::result::Result<AnalysisStatus, ProtocolError>,
    view: Option<Arc<ToolingEngine>>,
    generated_source: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedRustParams {
    text_document: TextDocumentIdentifier,
    position: Position,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedRustResponse {
    availability:
        terrane_compiler::tooling::Availability<Vec<terrane_compiler::tooling::GeneratedLocation>>,
}

// Keep the formatter action for future work, but do not advertise fixes to
// clients until the server can actually address diagnostics.
const CODE_ACTIONS_ENABLED: bool = false;

#[derive(Debug, Clone)]
pub struct Backend {
    client: Client,
    documents: Arc<RwLock<HashMap<Uri, Document>>>,
    // Changes under the documents write lock, including on close. Matching a
    // single buffer is insufficient if another overlay changed during a pass.
    overlay_revision: Arc<AtomicUsize>,
    owners: preparation::Owners,
    workspace: Arc<EditorWorkspace>,
    position_encoding: Arc<Mutex<PositionEncodingKind>>,
    consumer_execution: OnceLock<analysis::ConsumerExecution>,
    hover_markup: OnceLock<MarkupKind>,
    completion_markdown: Arc<AtomicBool>,
    report_navigation_errors: Arc<AtomicBool>,
    query_workers: Arc<Semaphore>,
    syntax_workers: Arc<Semaphore>,
    preparation: Arc<Semaphore>,
    // Order diagnostic notifications (including the close clear) with document edits.
    publication: Arc<tokio::sync::Mutex<()>>,
}

impl Backend {
    #[must_use]
    pub fn new(client: Client) -> Self {
        Self {
            client,
            documents: Arc::new(RwLock::new(HashMap::new())),
            overlay_revision: Arc::new(AtomicUsize::new(0)),
            owners: Arc::default(),
            workspace: Arc::default(),
            position_encoding: Arc::new(Mutex::new(PositionEncodingKind::UTF16)),
            consumer_execution: OnceLock::new(),
            hover_markup: OnceLock::new(),
            completion_markdown: Arc::new(AtomicBool::new(false)),
            report_navigation_errors: Arc::new(AtomicBool::new(false)),
            query_workers: Arc::new(Semaphore::new(4)),
            syntax_workers: Arc::new(Semaphore::new(2)),
            preparation: Arc::new(Semaphore::new(preparation::WORKERS)),
            publication: Arc::new(tokio::sync::Mutex::new(())),
        }
    }

    async fn analyze(
        &self,
        uri: &Uri,
        text: &Arc<str>,
        mut preparation: preparation::Slot,
        tracker: &Arc<Readiness>,
    ) -> usize {
        let documents = self.documents.read().await;
        let revision = self.overlay_revision.load(Ordering::Relaxed);
        let overlays = documents
            .iter()
            .map(|(uri, document)| (uri.clone(), Arc::clone(&document.text)))
            .collect::<HashMap<_, _>>();
        drop(documents);
        let current_uri = uri.clone();
        let current_text = Arc::clone(text);
        let execution = self.consumer_execution.get().cloned().unwrap_or_default();
        let tracker = tracker.clone();
        let backend = self.clone();
        let (analysis, preparation, revision) = tokio::task::spawn_blocking(move || {
            let analysis = analysis::snapshot(
                &current_uri,
                &current_text,
                &overlays,
                &mut preparation.engine,
                &backend.workspace,
                &execution,
                &tracker,
            );
            let revision = backend.validated_revision(revision, &overlays, &analysis);
            (analysis, preparation, revision)
        })
        .await
        .expect("editor analysis worker");
        self.install_analysis(uri, text, analysis, revision, preparation)
            .await
    }

    fn overlay_changed(
        &self,
        documents: &mut HashMap<Uri, Document>,
        uri: &Uri,
        previous: Option<&Document>,
        replacement: Option<&str>,
    ) {
        let before = self.overlay_revision.fetch_add(1, Ordering::Relaxed);
        // A newly opened file can be an alias of a disk input, or a new
        // member of an existing source root. Discovery stays off this lock.
        if previous.is_none() && uri.as_str().starts_with("file:") {
            return;
        }
        let unchanged = previous.is_some_and(|old| replacement == Some(old.text.as_ref()));
        for document in documents.values_mut() {
            if let Some(pass) = &mut document.prepared_at
                && pass.revision == before
                && document.view.as_ref().is_some_and(|view| {
                    unchanged
                        || view
                            .exact_snapshot_source(&document.snapshot_id, uri.as_str())
                            .is_none()
                })
            {
                pass.revision = before.wrapping_add(1);
            }
        }
    }

    async fn update_document(&self, uri: Uri, text: String, version: i32) {
        // Each edit gets its own allocation, so a close/reopen with identical
        // text and version cannot make pending analysis current again.
        let text: Arc<str> = text.into();
        {
            let _publication = self.publication.lock().await;
            let mut documents = self.documents.write().await;
            if documents
                .get(&uri)
                .is_some_and(|document| document.version > version)
            {
                return;
            }
            let previous = documents.remove(&uri);
            self.overlay_changed(&mut documents, &uri, previous.as_ref(), Some(&text));
            let readiness = Readiness::for_edit(previous.as_ref());
            let last_success = previous
                .as_ref()
                .and_then(|document| document.last_success.clone());
            let analyzed_version = previous
                .as_ref()
                .and_then(|document| document.analyzed_version);
            let owner = previous.as_ref().and_then(|doc| doc.owner.clone());
            let snapshot_id = previous.map_or_else(String::new, |document| document.snapshot_id);
            documents.insert(
                uri.clone(),
                Document {
                    text,
                    version,
                    snapshot_id,
                    owner,
                    prepared_at: None,
                    published_diagnostics: None,
                    readiness: readiness.clone(),
                    status: None,
                    analyzed_version,
                    last_success,
                    view: None,
                    evicted: None,
                    generated_source: false,
                },
            );
            self.queue_preparation(&uri, &readiness);
        }
    }

    async fn sibling_diagnostics(
        &self,
        uri: &Uri,
        text: &Arc<str>,
        analysis: &Analysis,
    ) -> Option<HashMap<String, Vec<DiagnosticProjection>>> {
        let peer_uris = {
            let documents = self.documents.read().await;
            if !Arc::ptr_eq(&documents.get(uri)?.text, text) {
                return None;
            }
            documents
                .iter()
                .filter(|(peer, document)| {
                    *peer != uri
                        && (document.snapshot_id != analysis.snapshot_id
                            || document.prepared_at.is_none())
                        && analysis
                            .source_texts
                            .get(*peer)
                            .is_some_and(|text| Arc::ptr_eq(text, &document.text))
                })
                .map(|(peer, _)| peer.to_string())
                .collect::<Vec<_>>()
        };
        if peer_uris.is_empty() || analysis.view.is_none() {
            return Some(HashMap::new());
        }
        let tooling = analysis.view.clone()?;
        let snapshot_id = analysis.snapshot_id.clone();
        Some(
            tokio::task::spawn_blocking(move || {
                peer_uris
                    .into_iter()
                    .filter_map(|peer| {
                        let diagnostics = tooling.editor_diagnostics(&snapshot_id, &peer).ok()?;
                        Some((peer, diagnostics))
                    })
                    .collect()
            })
            .await
            .expect("editor diagnostics worker"),
        )
    }

    fn replace_owner(&self, document: &mut Document, owner: &preparation::Owner) {
        if let Some(previous) = document.owner.replace(owner.clone())
            && !Arc::ptr_eq(&previous, owner)
            && !document.snapshot_id.is_empty()
        {
            self.retire_closed(previous, std::mem::take(&mut document.snapshot_id));
        }
    }

    async fn install_analysis(
        &self,
        uri: &Uri,
        text: &Arc<str>,
        analysis: Analysis,
        revision: usize,
        preparation: preparation::Slot,
    ) -> usize {
        let Some(mut projections) = self.sibling_diagnostics(uri, text, &analysis).await else {
            self.retire_snapshots([analysis.snapshot_id], preparation)
                .await
                .expect("editor snapshot retirement worker");
            return revision;
        };
        let publication = self.publication.lock().await;
        let mut documents = self.documents.write().await;
        let current = self.overlay_revision.load(Ordering::Relaxed);
        if revision != current
            || !documents
                .get(uri)
                .is_some_and(|document| Arc::ptr_eq(&document.text, text))
        {
            drop(documents);
            drop(publication);
            self.retire_snapshots([analysis.snapshot_id], preparation)
                .await
                .expect("editor snapshot retirement worker");
            return revision;
        }
        projections.insert(uri.to_string(), analysis.diagnostics);
        let mut expired = HashSet::new();
        let mut publications = Vec::new();
        let prepared_at = Preparation {
            at: std::time::Instant::now(),
            revision: current,
        };
        let status = Arc::new(analysis.status);
        let success = matches!(status.as_ref(), Ok(s) if s.state == AnalysisState::Ready)
            .then(|| Arc::<str>::from(analysis.snapshot_id.as_str()));
        for (open_uri, document) in &mut *documents {
            let key = open_uri.as_str();
            if open_uri != uri
                && (analysis.view.is_none()
                    || !analysis
                        .source_texts
                        .get(open_uri)
                        .is_some_and(|text| Arc::ptr_eq(text, &document.text)))
            {
                continue;
            }
            self.replace_owner(document, preparation.owner());
            document.record_analysis(&status, success.as_ref(), analysis.view.as_ref());
            document.generated_source = analysis.generated_source;
            if document.snapshot_id != analysis.snapshot_id {
                let previous =
                    std::mem::replace(&mut document.snapshot_id, analysis.snapshot_id.clone());
                if !previous.is_empty() {
                    expired.insert(previous);
                }
            }
            // The graph becomes queryable when installed. Readiness must
            // not race a client acting on the diagnostics sent below.
            document.prepared_at = Some(prepared_at);
            if let Some(diagnostics) = projections.remove(key) {
                if document.published_diagnostics.as_deref() == Some(diagnostics.as_slice()) {
                    continue;
                }
                // Cancellation before send must not make the new snapshot look
                // as though these diagnostics have already been published.
                publications.push((
                    open_uri.clone(),
                    Arc::clone(&document.text),
                    document.version,
                    diagnostics,
                ));
            }
        }
        drop(documents);
        // Queue cleanup before the first send so cancellation cannot orphan
        // the snapshots that were just displaced.
        let retirement = (!expired.is_empty()).then(|| self.retire_snapshots(expired, preparation));

        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        for (uri, text, version, diagnostics) in publications {
            let projected = diagnostics
                .iter()
                .map(|diagnostic| tooling_lsp_diagnostic(&text, diagnostic, &encoding))
                .collect();
            self.client
                .publish_diagnostics(uri.clone(), projected, Some(version))
                .await;
            // The publication gate still excludes edits and close for this URI.
            let mut documents = self.documents.write().await;
            let document = documents
                .get_mut(&uri)
                .expect("published document remains open");
            document.published_diagnostics = Some(diagnostics.into());
        }
        drop(publication);
        if let Some(retirement) = retirement {
            retirement.await.expect("editor snapshot retirement worker");
        }
        current
    }

    fn retire_snapshots(
        &self,
        snapshots: impl IntoIterator<Item = String> + Send + 'static,
        mut preparation: preparation::Slot,
    ) -> tokio::task::JoinHandle<()> {
        let documents = Arc::clone(&self.documents);
        tokio::task::spawn_blocking(move || {
            // Hold preparation even if the awaiting semantic request is cancelled.
            let expired = {
                let documents = documents.blocking_read();
                let retained: HashSet<_> = documents
                    .values()
                    .filter(|doc| {
                        doc.owner
                            .as_ref()
                            .is_some_and(|owner| Arc::ptr_eq(owner, preparation.owner()))
                    })
                    .map(|document| document.snapshot_id.as_str())
                    .collect();
                snapshots
                    .into_iter()
                    .filter(|id| !retained.contains(id.as_str()))
                    .collect::<Vec<_>>()
            };
            if !expired.is_empty() {
                for snapshot in expired {
                    let _ = preparation.engine.close_snapshot(&snapshot);
                }
            }
        })
    }

    // Syntax requests normally use the published view without triggering
    // external-input checks. A cold document has to recover that view first.
    async fn syntax_document(&self, uri: &Uri) -> Option<Document> {
        {
            let documents = self.documents.read().await;
            let document = documents.get(uri)?;
            if document.evicted.is_none() {
                document.readiness.touch();
                return Some(document.clone());
            }
        }
        self.semantic_document(uri).await
    }

    async fn format_edits(&self, uri: Uri) -> Result<Option<Vec<TextEdit>>> {
        let Some(document) = self.syntax_document(&uri).await else {
            return Ok(None);
        };
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        self.syntax_worker(
            uri,
            document.version,
            document.text.clone(),
            move |uri, text| {
                let formatted = document
                    .tooling()
                    .ok()?
                    .format(&document.snapshot_id, uri.as_str())
                    .ok()?;
                if !formatted.changed {
                    return Some(Vec::new());
                }
                Some(vec![TextEdit {
                    range: Range::new(
                        Position::new(0, 0),
                        position_for_offset(text, text.len(), &encoding),
                    ),
                    new_text: formatted.text,
                }])
            },
        )
        .await
    }

    fn configure_client(&self, params: &InitializeParams) {
        let _ = self
            .consumer_execution
            .set(analysis::ConsumerExecution::from_client(params));
        self.report_navigation_errors.store(
            params
                .initialization_options
                .as_ref()
                .and_then(|options| options.get("reportNavigationErrors"))
                .is_some_and(|value| value.as_bool() == Some(true)),
            Ordering::Relaxed,
        );
        if let Some(capabilities) = &params.capabilities.text_document {
            if let Some(kind) = capabilities
                .hover
                .as_ref()
                .and_then(|hover| hover.content_format.as_ref())
                .and_then(|formats| formats.first())
            {
                let _ = self.hover_markup.set(kind.clone());
            }
            self.completion_markdown.store(
                capabilities
                    .completion
                    .as_ref()
                    .and_then(|completion| completion.completion_item.as_ref())
                    .and_then(|item| item.documentation_format.as_ref())
                    .and_then(|formats| formats.first())
                    == Some(&MarkupKind::Markdown),
                Ordering::Relaxed,
            );
        }
    }

    /// Finds generated Rust associated with the Terrane syntax at a document position.
    ///
    /// # Errors
    ///
    /// Returns an LSP error when snapshot lookup fails.
    ///
    /// # Panics
    ///
    /// Panics if an internal language-server state lock is poisoned.
    pub async fn generated_rust(
        &self,
        params: GeneratedRustParams,
    ) -> Result<Option<GeneratedRustResponse>> {
        let uri = params.text_document.uri;
        let mut preparation = self.preparation_for(&uri).await;
        let (document, overlays) = {
            let documents = self.documents.read().await;
            let Some(document) = documents.get(&uri).cloned() else {
                return Ok(None);
            };
            let overlays = documents
                .iter()
                .map(|(uri, document)| (uri.clone(), Arc::clone(&document.text)))
                .collect::<HashMap<_, _>>();
            (document, overlays)
        };
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        let Some(offset) = byte_offset(&document.text, params.position, &encoding) else {
            return Ok(None);
        };
        let execution = self.consumer_execution.get().cloned().unwrap_or_default();
        let workspace = self.workspace.clone();
        tokio::task::spawn_blocking(move || {
            analysis::generated_rust(
                &uri,
                &document.text,
                &overlays,
                &mut preparation.engine,
                &workspace,
                &execution,
                offset,
            )
        })
        .await
        .map_err(|_| JsonRpcError::internal_error())
    }
}

impl LanguageServer for Backend {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "the language-server trait declares lifecycle handlers as async"
    )]
    async fn initialize(&self, params: InitializeParams) -> Result<InitializeResult> {
        self.configure_client(&params);
        let encoding = params
            .capabilities
            .general
            .as_ref()
            .and_then(|general| general.position_encodings.as_ref())
            .and_then(|encodings| {
                encodings
                    .iter()
                    .find(|encoding| {
                        **encoding == PositionEncodingKind::UTF8
                            || **encoding == PositionEncodingKind::UTF16
                            || **encoding == PositionEncodingKind::UTF32
                    })
                    .cloned()
            })
            .unwrap_or(PositionEncodingKind::UTF16);
        *self
            .position_encoding
            .lock()
            .expect("position encoding lock") = encoding.clone();
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                position_encoding: Some(encoding),
                workspace: Some(WorkspaceServerCapabilities {
                    workspace_folders: Some(WorkspaceFoldersServerCapabilities {
                        supported: Some(true),
                        change_notifications: Some(OneOf::Left(true)),
                    }),
                    ..Default::default()
                }),
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                semantic_tokens_provider: Some(
                    SemanticTokensServerCapabilities::SemanticTokensOptions(
                        SemanticTokensOptions {
                            legend: SemanticTokensLegend {
                                token_types: TOKEN_TYPES.to_vec(),
                                token_modifiers: vec![SemanticTokenModifier::DECLARATION],
                            },
                            full: Some(SemanticTokensFullOptions::Bool(true)),
                            ..Default::default()
                        },
                    ),
                ),
                completion_provider: Some(CompletionOptions {
                    trigger_characters: Some(vec![".".to_owned(), ":".to_owned()]),
                    ..Default::default()
                }),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                signature_help_provider: Some(SignatureHelpOptions {
                    trigger_characters: Some(vec![";".to_owned(), ",".to_owned(), "=".to_owned()]),
                    ..Default::default()
                }),
                inlay_hint_provider: Some(OneOf::Right(InlayHintServerCapabilities::Options(
                    InlayHintOptions::default(),
                ))),
                definition_provider: Some(OneOf::Left(true)),
                references_provider: Some(OneOf::Right(ReferenceOptions {
                    work_done_progress_options: WorkDoneProgressOptions {
                        work_done_progress: Some(true),
                    },
                })),
                call_hierarchy_provider: Some(CallHierarchyServerCapability::Options(
                    CallHierarchyOptions {
                        work_done_progress_options: WorkDoneProgressOptions {
                            work_done_progress: Some(true),
                        },
                    },
                )),
                experimental: Some(serde_json::json!({
                    "terrane": { "analysisStatus": true, "batchQuery": true, "explainOwnership": true, "changeImpact": true }
                })),
                rename_provider: Some(OneOf::Left(true)),
                implementation_provider: Some(ImplementationProviderCapability::Simple(true)),
                code_action_provider: CODE_ACTIONS_ENABLED
                    .then_some(CodeActionProviderCapability::Simple(true)),
                document_symbol_provider: Some(OneOf::Left(true)),
                document_formatting_provider: Some(OneOf::Left(true)),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "Terrane Language Server".to_owned(),
                version: Some(terrane_compiler::VERSION.to_owned()),
            }),
            ..Default::default()
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "Terrane language server initialized")
            .await;
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "the language-server trait declares lifecycle handlers as async"
    )]
    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_change_workspace_folders(&self, _: DidChangeWorkspaceFoldersParams) {
        // No index to update: the document URI selects the package and the
        // initial roots alone grant execution. Neither input changed.
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri;
        let text = params.text_document.text;
        let version = params.text_document.version;
        self.update_document(uri, text, version).await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let Some(change) = params.content_changes.into_iter().last() else {
            return;
        };
        let uri = params.text_document.uri;
        let text = change.text;
        let version = params.text_document.version;
        self.update_document(uri, text, version).await;
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        let uri = params.text_document.uri;
        let publication = self.publication.lock().await;
        let closed = {
            let mut documents = self.documents.write().await;
            let closed = documents.remove(&uri);
            if let Some(document) = &closed {
                document.readiness.supersede();
                self.overlay_changed(&mut documents, &uri, Some(document), None);
            }
            closed
        };
        self.client.publish_diagnostics(uri, Vec::new(), None).await;
        drop(publication);
        if let Some(document) = closed
            && !document.snapshot_id.is_empty()
            && let Some(owner) = document.owner
        {
            self.retire_closed(owner, document.snapshot_id);
        }
    }

    async fn semantic_tokens_full(
        &self,
        params: SemanticTokensParams,
    ) -> Result<Option<SemanticTokensResult>> {
        let uri = params.text_document.uri;
        let (version, text) = {
            let documents = self.documents.read().await;
            let Some(document) = documents.get(&uri) else {
                return Ok(None);
            };
            document.readiness.touch();
            (document.version, document.text.clone())
        };
        self.syntax_worker(uri, version, text, move |uri, text| {
            let source = source_file(uri, text.clone());
            let output = highlight(&source);
            Some(SemanticTokensResult::Tokens(SemanticTokens {
                result_id: Some(version.to_string()),
                data: encode_semantic_tokens(text, &output.highlights),
            }))
        })
        .await
    }

    async fn completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let uri = params.text_document_position.text_document.uri;
        let Some(document) = self.semantic_document(&uri).await else {
            return Ok(None);
        };
        let Some(offset) = byte_offset(
            &document.text,
            params.text_document_position.position,
            &self
                .position_encoding
                .lock()
                .expect("position encoding lock"),
        ) else {
            return Ok(None);
        };
        let tooling = document.tooling()?;
        let markdown = self.completion_markdown.load(Ordering::Relaxed);
        if let Ok(Some(members)) =
            tooling.projected_members_at(&document.snapshot_id, uri.as_str(), offset)
        {
            return Ok(Some(CompletionResponse::Array(
                members
                    .map(|member| projected_completion_item(member, markdown))
                    .collect(),
            )));
        }
        let Ok(Some((inventory, namespace))) =
            tooling.projected_import_at(&document.snapshot_id, uri.as_str(), offset)
        else {
            return Ok(None);
        };
        let mut items = inventory
            .items(namespace)
            .iter()
            .map(|item| projected_completion_item(item, markdown))
            .collect::<Vec<_>>();
        items.extend(
            inventory
                .declines(namespace)
                .iter()
                .map(|item| CompletionItem {
                    label: item.name.clone(),
                    kind: Some(CompletionItemKind::REFERENCE),
                    detail: Some(item.origin.clone()),
                    documentation: Some(Documentation::String(format!(
                        "Not projected: {}",
                        item.reason
                    ))),
                    ..Default::default()
                }),
        );
        Ok(Some(CompletionResponse::Array(items)))
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let uri = params.text_document_position_params.text_document.uri;
        let Some(document) = self.semantic_document(&uri).await else {
            return Ok(None);
        };
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        let position = params.text_document_position_params.position;
        let Some(offset) = byte_offset(&document.text, position, &encoding) else {
            return Ok(None);
        };
        let object = {
            let tooling = document.tooling()?;
            if tooling
                .is_documentation(&document.snapshot_id, uri.as_str(), offset)
                .unwrap_or(false)
            {
                return Ok(None);
            }
            tooling
                .locate(&document.snapshot_id, uri.as_str(), offset)
                .ok()
                .flatten()
        };
        let markup = self.hover_markup.get();
        let semantic = |object| semantic_hover(object, &document.text, &encoding, markup);
        if object.as_ref().is_some_and(|object| {
            let known = |value: &terrane_compiler::tooling::Availability<String>| {
                matches!(value, terrane_compiler::tooling::Availability::Known(_))
            };
            known(&object.symbol_identity) || known(&object.value_type)
        }) {
            return Ok(object.and_then(semantic));
        }
        let projected = (|| {
            let tooling = document.view.as_ref()?;
            let symbol = tooling
                .projected_symbol_at(&document.snapshot_id, uri.as_str(), offset)
                .ok()
                .flatten()?;
            let content = projected_hover_content(&symbol, markup);
            Some(Hover {
                contents: hover_contents(content, markup),
                range: None,
            })
        })();
        Ok(projected.or_else(|| object.and_then(semantic)))
    }

    async fn signature_help(&self, params: SignatureHelpParams) -> Result<Option<SignatureHelp>> {
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;
        let Some(document) = self.semantic_document(&uri).await else {
            return Ok(None);
        };
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        let Some(offset) = byte_offset(&document.text, position, &encoding) else {
            return Ok(None);
        };
        let tooling = document.tooling()?;
        let Ok(Some(signature)) =
            tooling.signature_help(&document.snapshot_id, uri.as_str(), offset)
        else {
            return Ok(None);
        };
        let active_parameter = signature
            .active_parameter
            .and_then(|active| u32::try_from(active).ok());
        Ok(Some(SignatureHelp {
            signatures: vec![SignatureInformation {
                label: signature.label,
                documentation: signature.documentation.map(Documentation::String),
                // With parameter metadata but no active index, clients
                // default to the first parameter. Keep just the signature
                // label and documentation for an unmapped argument.
                parameters: active_parameter.map(|_| {
                    signature
                        .parameters
                        .into_iter()
                        .map(|label| ParameterInformation {
                            label: ParameterLabel::Simple(label),
                            documentation: None,
                        })
                        .collect()
                }),
                active_parameter,
            }],
            active_signature: Some(0),
            active_parameter,
        }))
    }

    async fn inlay_hint(&self, params: InlayHintParams) -> Result<Option<Vec<InlayHint>>> {
        let uri = params.text_document.uri;
        let Some(document) = self.semantic_document(&uri).await else {
            return Ok(None);
        };
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        let (Some(start), Some(end)) = (
            byte_offset(&document.text, params.range.start, &encoding),
            byte_offset(&document.text, params.range.end, &encoding),
        ) else {
            return Ok(None);
        };
        let hints = document
            .tooling()?
            .parameter_inlay_hints(&document.snapshot_id, &uri.to_string(), start, end)
            .unwrap_or_default();
        Ok(Some(
            hints
                .into_iter()
                .map(|hint| InlayHint {
                    position: position_for_offset(&document.text, hint.offset, &encoding),
                    label: hint.label.into(),
                    kind: Some(InlayHintKind::PARAMETER),
                    text_edits: None,
                    tooltip: None,
                    padding_left: None,
                    padding_right: None,
                    data: None,
                })
                .collect(),
        ))
    }

    async fn goto_definition(
        &self,
        params: GotoDefinitionParams,
    ) -> Result<Option<GotoDefinitionResponse>> {
        let uri = params.text_document_position_params.text_document.uri;
        let Some(document) = self.semantic_document(&uri).await else {
            return Ok(None);
        };
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        let Some(offset) = byte_offset(
            &document.text,
            params.text_document_position_params.position,
            &encoding,
        ) else {
            return Ok(None);
        };
        let definition = document
            .view
            .as_ref()
            .map_or(Ok(Availability::Invalid), |view| {
                view.definition(&document.snapshot_id, uri.as_str(), offset)
            });
        let Some(location) = document.navigation(
            definition,
            self.report_navigation_errors.load(Ordering::Relaxed),
        )?
        else {
            return Ok(None);
        };
        Ok(Some(GotoDefinitionResponse::Scalar(navigation::location(
            &document, &location, &encoding,
        )?)))
    }

    async fn goto_implementation(
        &self,
        params: GotoImplementationParams,
    ) -> Result<Option<GotoImplementationResponse>> {
        let uri = params.text_document_position_params.text_document.uri;
        let Some(document) = self.semantic_document(&uri).await else {
            return Ok(None);
        };
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        let Some(offset) = byte_offset(
            &document.text,
            params.text_document_position_params.position,
            &encoding,
        ) else {
            return Ok(None);
        };
        let implementations = document
            .view
            .as_ref()
            .map_or(Ok(Availability::Invalid), |view| {
                view.implementations(&document.snapshot_id, uri.as_str(), offset)
            });
        let Some(implementations) = document.navigation(
            implementations,
            self.report_navigation_errors.load(Ordering::Relaxed),
        )?
        else {
            return Ok(None);
        };
        let locations = implementations
            .iter()
            .map(|location| navigation::location(&document, location, &encoding))
            .collect::<Result<_>>()?;
        Ok(Some(GotoImplementationResponse::Array(locations)))
    }

    async fn references(&self, params: ReferenceParams) -> Result<Option<Vec<LspLocation>>> {
        self.find_references(params).await
    }

    async fn prepare_call_hierarchy(
        &self,
        params: CallHierarchyPrepareParams,
    ) -> Result<Option<Vec<CallHierarchyItem>>> {
        self.prepare_calls(params).await
    }

    async fn incoming_calls(
        &self,
        params: CallHierarchyIncomingCallsParams,
    ) -> Result<Option<Vec<CallHierarchyIncomingCall>>> {
        self.incoming(params).await
    }

    async fn outgoing_calls(
        &self,
        params: CallHierarchyOutgoingCallsParams,
    ) -> Result<Option<Vec<CallHierarchyOutgoingCall>>> {
        self.outgoing(params).await
    }

    async fn rename(&self, params: RenameParams) -> Result<Option<WorkspaceEdit>> {
        let uri = params.text_document_position.text_document.uri;
        let revision = self.overlay_revision.load(Ordering::Relaxed);
        let Some(document) = self.semantic_document(&uri).await else {
            if self.overlay_revision.load(Ordering::Relaxed) != revision {
                return Err(JsonRpcError::content_modified());
            }
            return Ok(None);
        };
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        // Preview can run a package consumer. Serialize with other mutations,
        // without holding the documents lock while queued or on the worker.
        let owner = document
            .owner
            .clone()
            .ok_or_else(JsonRpcError::content_modified)?;
        let mut preparation = self.acquire_owner(owner).await;
        if self.overlay_revision.load(Ordering::Relaxed) != revision {
            return Err(JsonRpcError::content_modified());
        }
        let documents = Arc::clone(&self.documents);
        let result = tokio::task::spawn_blocking(move || {
            let Some(offset) = byte_offset(
                &document.text,
                params.text_document_position.position,
                &encoding,
            ) else {
                return Ok(None);
            };
            let mut proposal = preparation
                .engine
                .propose_rename(
                    &document.snapshot_id,
                    uri.as_str(),
                    offset,
                    &params.new_name,
                )
                .map_err(|error| {
                    JsonRpcError::invalid_params(format!("{}: {}", error.code, error.message))
                })?;
            // From here on we only use the pinned view. Disk checks must
            // not hold up preparation for other documents.
            drop(preparation);
            // Validation orders replacements by URI and offset. Convert spans
            // against those exact source bytes, including for unopened files.
            let mut edits = Vec::with_capacity(proposal.affected_files.len());
            for group in proposal.replacements.chunk_by_mut(|a, b| a.uri == b.uri) {
                let target = &group[0].uri;
                let uri = target
                    .parse::<Uri>()
                    .map_err(|_| JsonRpcError::internal_error())?;
                let source = document
                    .tooling()?
                    .snapshot_source(&document.snapshot_id, target)
                    .map_err(|error| navigation::failure(&error))?;
                // Only open buffers can carry a version. Check all other
                // targets after preview, without holding the documents lock
                // across disk I/O. The revision check covers opens and closes.
                let version = documents.blocking_read().get(&uri).map(|doc| doc.version);
                if version.is_none() && !matches_disk(&uri, source.text()) {
                    return Err(JsonRpcError::content_modified());
                }
                let mut text_edits = Vec::with_capacity(group.len());
                for replacement in group {
                    text_edits.push(OneOf::Left(TextEdit {
                        range: navigation::indexed_range(source, &replacement.span, &encoding)?,
                        new_text: std::mem::take(&mut replacement.text),
                    }));
                }
                edits.push(TextDocumentEdit {
                    text_document: OptionalVersionedTextDocumentIdentifier { uri, version },
                    edits: text_edits,
                });
            }
            Ok::<_, JsonRpcError>(Some(edits))
        })
        .await
        .map_err(|_| JsonRpcError::internal_error())?;
        if self.overlay_revision.load(Ordering::Relaxed) != revision {
            return Err(JsonRpcError::content_modified());
        }
        let Some(edits) = result? else {
            return Ok(None);
        };
        Ok(Some(WorkspaceEdit {
            document_changes: Some(DocumentChanges::Edits(edits)),
            ..Default::default()
        }))
    }

    async fn document_symbol(
        &self,
        params: DocumentSymbolParams,
    ) -> Result<Option<DocumentSymbolResponse>> {
        let uri = params.text_document.uri;
        let Some(document) = self.syntax_document(&uri).await else {
            return Ok(None);
        };
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        self.syntax_worker(
            uri,
            document.version,
            document.text.clone(),
            move |uri, text| {
                let syntax = document
                    .tooling()
                    .ok()?
                    .syntax(&document.snapshot_id, uri.as_str(), None)
                    .ok()?;
                let mut symbols = Vec::new();
                collect_document_symbols(&syntax.root, text, &encoding, &mut symbols);
                Some(DocumentSymbolResponse::Nested(symbols))
            },
        )
        .await
    }
    async fn code_action(&self, params: CodeActionParams) -> Result<Option<CodeActionResponse>> {
        if !CODE_ACTIONS_ENABLED {
            return Err(JsonRpcError::method_not_found());
        }
        let uri = params.text_document.uri;
        let Some(edits) = self.format_edits(uri.clone()).await? else {
            return Ok(None);
        };
        if edits.is_empty() {
            return Ok(Some(Vec::new()));
        }
        Ok(Some(vec![CodeActionOrCommand::CodeAction(CodeAction {
            title: "Format Terrane document".to_owned(),
            kind: Some(CodeActionKind::SOURCE),
            edit: Some(WorkspaceEdit {
                changes: Some(HashMap::from([(uri, edits)])),
                ..WorkspaceEdit::default()
            }),
            ..CodeAction::default()
        })]))
    }

    async fn formatting(&self, params: DocumentFormattingParams) -> Result<Option<Vec<TextEdit>>> {
        self.format_edits(params.text_document.uri).await
    }
}

fn projected_completion_item(item: &NativeInterfaceItem, markdown: bool) -> CompletionItem {
    let mut detail = item.origin.clone();
    if let Some(call_form) = item.call_form() {
        detail.push_str(" — ");
        detail.push_str(&call_form);
    }
    for requirement in item.requirements() {
        detail.push_str(" — ");
        detail.push_str(requirement);
    }
    CompletionItem {
        label: item.name.clone(),
        kind: Some(if item.is_callable {
            CompletionItemKind::FUNCTION
        } else {
            CompletionItemKind::CLASS
        }),
        detail: Some(detail),
        documentation: item.docs.clone().map(|docs| {
            if markdown {
                Documentation::MarkupContent(markdown_content(docs))
            } else {
                Documentation::String(docs)
            }
        }),
        ..Default::default()
    }
}

fn projected_hover_content(symbol: &ProjectedSymbol<'_>, markup: Option<&MarkupKind>) -> String {
    let code = hover_code_delimiter(markup);
    match symbol {
        ProjectedSymbol::Item(item) => {
            let mut text = format!("{code}{}{code}", item.origin);
            for detail in item.requirements().chain(item.docs.as_deref()) {
                text.push_str("\n\n");
                text.push_str(detail);
            }
            text
        }
        ProjectedSymbol::Declined { origin, reason } => {
            format!("{code}{origin}{code}\n\nNot projected: {reason}")
        }
    }
}

fn markdown_content(value: String) -> MarkupContent {
    MarkupContent {
        kind: MarkupKind::Markdown,
        value,
    }
}

fn hover_contents(value: String, markup: Option<&MarkupKind>) -> HoverContents {
    match markup {
        Some(kind) => HoverContents::Markup(MarkupContent {
            kind: kind.clone(),
            value,
        }),
        // Clients that do not advertise MarkupContent can still consume the legacy hover shape.
        None => HoverContents::Scalar(MarkedString::String(value)),
    }
}

fn hover_code_delimiter(markup: Option<&MarkupKind>) -> &'static str {
    if markup == Some(&MarkupKind::PlainText) {
        ""
    } else {
        "`"
    }
}

fn semantic_hover(
    object: terrane_compiler::tooling::SemanticObject,
    text: &str,
    encoding: &PositionEncodingKind,
    markup: Option<&MarkupKind>,
) -> Option<Hover> {
    let name = object.name?;
    let code = hover_code_delimiter(markup);
    let mut content = format!("{code}{name}{code}");
    if let terrane_compiler::tooling::Availability::Known(value_type) = object.value_type {
        let _ = write!(content, "\n\nType: {code}{value_type}{code}");
    }
    if let terrane_compiler::tooling::Availability::Known(parameters) = object.generic_parameters
        && !parameters.is_empty()
    {
        let _ = write!(
            content,
            "\n\nType parameters: {code}{}{code}",
            parameters.join(", ")
        );
    }
    if let terrane_compiler::tooling::Availability::Known(arguments) = object.type_arguments
        && !arguments.is_empty()
    {
        let _ = write!(
            content,
            "\n\nSelected types: {code}{}{code}",
            arguments.join(", ")
        );
    }
    if let Some(native_target) = object.native_target {
        let _ = write!(content, "\n\nNative bridge: {code}{native_target}{code}");
    }
    if let terrane_compiler::tooling::Availability::Known(safety) = object.safety {
        let _ = write!(content, "\n\nSafety: {safety}");
    }
    if let terrane_compiler::tooling::Availability::Known(ownership) = object.ownership {
        let _ = write!(content, "\n\nOwnership: {ownership}");
    }
    if let terrane_compiler::tooling::Availability::Known(identity) = object.symbol_identity {
        let _ = write!(content, "\n\nSymbol: {code}{identity}{code}");
    }
    if let terrane_compiler::tooling::Availability::Known(metadata) = object.declaration_metadata {
        if !metadata.annotations.is_empty() {
            content.push_str("\n\nAnnotations: ");
            for (index, annotation) in metadata.annotations.iter().enumerate() {
                if index != 0 {
                    content.push_str(", ");
                }
                let _ = write!(content, "{code}{}{code}", annotation.identity);
            }
        }
        // Raw Markdown may leave a code fence open, so it must follow all metadata.
        if let Some(documentation) = metadata.documentation {
            let _ = write!(content, "\n\n{documentation}");
        }
    }
    Some(Hover {
        contents: hover_contents(content, markup),
        range: Some(range_for_public_span(text, &object.span, encoding)),
    })
}

fn matches_disk(uri: &Uri, expected: &str) -> bool {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt as _;

    let Some(path) = uri.to_file_path() else {
        return false;
    };
    // Checking the path before opening leaves a race with a FIFO swap.
    // Open without waiting for a writer, then inspect that same descriptor.
    let Ok(mut file) = std::fs::File::options()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)
    else {
        return false;
    };
    if !file.metadata().is_ok_and(|metadata| metadata.is_file()) {
        return false;
    }
    let mut buffer = [0; 8192];
    for chunk in expected.as_bytes().chunks(buffer.len()) {
        let bytes = &mut buffer[..chunk.len()];
        if file.read_exact(bytes).is_err() || bytes != chunk {
            return false;
        }
    }
    matches!(file.read(&mut buffer[..1]), Ok(0))
}

struct SnapshotInputs {
    sources: Vec<EditorSource>,
    package: Option<EditorPackage>,
    testing: bool,
    source_texts: HashMap<Uri, Arc<str>>,
}

fn snapshot_inputs(
    current_uri: &Uri,
    current_text: &Arc<str>,
    overlays: &HashMap<Uri, Arc<str>>,
) -> std::result::Result<SnapshotInputs, ProtocolError> {
    let standalone = || {
        Ok(SnapshotInputs {
            sources: vec![EditorSource::overlay(
                current_uri.to_string(),
                Arc::clone(current_text),
            )],
            package: None,
            testing: false,
            source_texts: HashMap::new(),
        })
    };
    let Some(current_path) = current_uri
        .to_file_path()
        .and_then(|path| std::fs::canonicalize(path).ok())
    else {
        return standalone();
    };
    let Some(manifest_path) = nearest_manifest(&current_path) else {
        return standalone();
    };
    let capture = EditorPackage::load(&manifest_path)?;
    let package = capture.package();
    let source_tier = |path: &std::path::Path| {
        package
            .testing
            .tier_for_source(path.strip_prefix(&package.root).ok()?)
    };
    let test_tier = if package
        .units
        .iter()
        .any(|unit| unit.source.path() == current_path)
    {
        None
    } else if let Some(tier) = source_tier(&current_path) {
        Some(tier)
    } else {
        return standalone();
    };
    let overlays_by_path = overlays
        .iter()
        .filter_map(|(uri, text)| {
            let path = std::fs::canonicalize(uri.to_file_path()?).ok()?;
            Some((path, (uri, text)))
        })
        .collect::<HashMap<_, _>>();
    let mut source_texts = HashMap::new();
    let mut sources = vec![EditorSource::overlay(
        current_uri.to_string(),
        Arc::clone(current_text),
    )];
    for unit in &package.units {
        let path = unit.source.path();
        if path != current_path
            && let Some((uri, text)) = overlays_by_path.get(path)
        {
            // Visibility is not ownership: a namespace root can descend into
            // another package. Its overlays are inputs, not prepared siblings.
            if test_tier.is_none()
                && !package.library_source_ids.contains(&unit.source.id())
                && nearest_manifest(path).as_ref() == Some(&manifest_path)
            {
                source_texts.insert((*uri).clone(), Arc::clone(text));
            }
            sources.push(EditorSource::overlay(uri.to_string(), Arc::clone(text)));
        }
    }
    if let Some(tier) = test_tier {
        // The compiler discovers the tier once and supplies unopened files.
        // Only the active buffer and open peers override its disk inputs.
        for (path, (uri, text)) in overlays_by_path {
            if path != current_path && source_tier(&path) == Some(tier) {
                sources.push(EditorSource::overlay(uri.to_string(), Arc::clone(text)));
                if nearest_manifest(&path).as_ref() == Some(&manifest_path) {
                    source_texts.insert(uri.clone(), Arc::clone(text));
                }
            }
        }
    }
    Ok(SnapshotInputs {
        sources,
        package: Some(capture),
        testing: test_tier.is_some(),
        source_texts,
    })
}

fn nearest_manifest(path: &std::path::Path) -> Option<PathBuf> {
    path.parent()?
        .ancestors()
        .map(|directory| directory.join(terrane_compiler::package::MANIFEST_FILE_NAME))
        .find(|candidate| candidate.is_file())
}

fn byte_offset(text: &str, position: Position, encoding: &PositionEncodingKind) -> Option<usize> {
    let line = text
        .split_inclusive('\n')
        .nth(usize::try_from(position.line).ok()?)?;
    let line_start = text
        .split_inclusive('\n')
        .take(usize::try_from(position.line).ok()?)
        .map(str::len)
        .sum::<usize>();
    line_offset(line, line_start, position.character, encoding)
}

fn line_offset(
    line: &str,
    line_start: usize,
    column: u32,
    encoding: &PositionEncodingKind,
) -> Option<usize> {
    let line = line.trim_end_matches(['\r', '\n']);
    let target = usize::try_from(column).ok()?;
    if target == 0 {
        return Some(line_start);
    }
    let mut units = 0;
    for (byte, character) in line.char_indices() {
        if units == target {
            return Some(line_start + byte);
        }
        units += position_units(character, encoding);
        if units > target {
            return None;
        }
    }
    (units == target).then_some(line_start + line.len())
}

fn position_for_offset(text: &str, offset: usize, encoding: &PositionEncodingKind) -> Position {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let line = text[..offset].bytes().filter(|byte| *byte == b'\n').count();
    let line_start = text[..offset].rfind('\n').map_or(0, |index| index + 1);
    let character = text[line_start..offset]
        .chars()
        .map(|character| position_units(character, encoding))
        .sum::<usize>();
    Position::new(
        u32::try_from(line).expect("document line fits in LSP position"),
        u32::try_from(character).expect("document column fits in LSP position"),
    )
}

fn position_units(character: char, encoding: &PositionEncodingKind) -> usize {
    if *encoding == PositionEncodingKind::UTF8 {
        character.len_utf8()
    } else if *encoding == PositionEncodingKind::UTF32 {
        1
    } else {
        character.len_utf16()
    }
}

fn range_for_public_span(
    text: &str,
    span: &terrane_compiler::tooling::PublicSpan,
    encoding: &PositionEncodingKind,
) -> Range {
    Range::new(
        position_for_offset(text, span.start, encoding),
        position_for_offset(text, span.end, encoding),
    )
}

fn tooling_lsp_diagnostic(
    text: &str,
    diagnostic: &terrane_compiler::tooling::DiagnosticProjection,
    encoding: &PositionEncodingKind,
) -> Diagnostic {
    let range = diagnostic.span.as_ref().map_or_else(
        || Range::new(Position::new(0, 0), Position::new(0, 0)),
        |span| range_for_public_span(text, span, encoding),
    );
    let message = diagnostic.help.as_ref().map_or_else(
        || diagnostic.message.clone(),
        |help| format!("{}\n\nhelp: {help}", diagnostic.message),
    );
    Diagnostic {
        range,
        severity: Some(if diagnostic.severity == "warning" {
            DiagnosticSeverity::WARNING
        } else {
            DiagnosticSeverity::ERROR
        }),
        code: Some(NumberOrString::String(diagnostic.code.clone())),
        source: Some("terrane".to_owned()),
        message,
        ..Default::default()
    }
}

#[allow(deprecated)]
fn collect_document_symbols(
    node: &terrane_compiler::tooling::SyntaxNodeProjection,
    text: &str,
    encoding: &PositionEncodingKind,
    output: &mut Vec<DocumentSymbol>,
) {
    let kind = match node.kind.as_str() {
        "FunctionDeclaration" => Some(SymbolKind::FUNCTION),
        "ClassDeclaration" => Some(SymbolKind::CLASS),
        "InterfaceDeclaration" => Some(SymbolKind::INTERFACE),
        "TraitDeclaration" => Some(SymbolKind::STRUCT),
        "Binding" => Some(SymbolKind::VARIABLE),
        _ => None,
    };
    if let Some(kind) = kind
        && let Some(name) = node.children.iter().find(|child| child.field == "name")
        && let Some(name_text) = text.get(name.node.span.start..name.node.span.end)
    {
        let is_unsafe = node.children.iter().any(|child| {
            child.node.kind == "DeclarationQualifier"
                && text.get(child.node.span.start..child.node.span.end) == Some("unsafe")
        });
        output.push(DocumentSymbol {
            name: name_text.to_owned(),
            detail: is_unsafe.then(|| "unsafe contract".to_owned()),
            kind,
            tags: None,
            deprecated: None,
            range: range_for_public_span(text, &node.span, encoding),
            selection_range: range_for_public_span(text, &name.node.span, encoding),
            children: None,
        });
    }
    for child in &node.children {
        collect_document_symbols(&child.node, text, encoding, output);
    }
}

/// Encode source-ordered highlights as UTF-16 deltas.
///
/// # Panics
/// Panics if a span is out of order or not on valid text boundaries, or if a
/// token's length or position cannot be represented by the protocol.
#[must_use]
pub fn encode_semantic_tokens(text: &str, highlights: &[Highlight]) -> Vec<SemanticToken> {
    let mut encoded = Vec::with_capacity(highlights.len());
    let mut previous_start = 0;
    for highlight in highlights {
        for span in split_lines(text, highlight.span) {
            // The wire format is relative to the previous token's start.
            // Scan that interval once instead of the entire document prefix.
            let gap = &text[previous_start..span.start];
            let delta = position_for_offset(gap, gap.len(), &PositionEncodingKind::UTF16);
            let length = text[span.start..span.end].encode_utf16().count();
            encoded.push(SemanticToken {
                delta_line: delta.line,
                delta_start: delta.character,
                length: u32::try_from(length).expect("token length fits in LSP position"),
                token_type: token_type(highlight.kind),
                token_modifiers_bitset: u32::from(highlight.declaration),
            });
            previous_start = span.start;
        }
    }
    encoded
}

fn split_lines(text: &str, span: Span) -> impl Iterator<Item = Span> + '_ {
    let file = span.file;
    text[span.start..span.end]
        .split_inclusive('\n')
        .scan(span.start, move |start, part| {
            let content_end = *start + part.trim_end_matches(['\n', '\r']).len();
            let result = (*start < content_end).then_some(Span::new(file, *start, content_end));
            *start += part.len();
            Some(result)
        })
        .flatten()
}

#[cfg(test)]
fn lsp_diagnostic(source: &SourceFile, diagnostic: &TerraneDiagnostic) -> Diagnostic {
    let range = diagnostic.primary.map_or_else(
        || Range::new(Position::new(0, 0), Position::new(0, 0)),
        |span| {
            Range::new(
                position_for_offset(source.text(), span.start, &PositionEncodingKind::UTF16),
                position_for_offset(source.text(), span.end, &PositionEncodingKind::UTF16),
            )
        },
    );
    let message = diagnostic.help.as_ref().map_or_else(
        || diagnostic.message.clone(),
        |help| format!("{}\n\nhelp: {help}", diagnostic.message),
    );
    Diagnostic {
        range,
        severity: Some(match diagnostic.severity {
            Severity::Error => DiagnosticSeverity::ERROR,
            Severity::Warning => DiagnosticSeverity::WARNING,
        }),
        code: Some(NumberOrString::String(diagnostic.code.to_string())),
        source: Some("terrane".to_owned()),
        message,
        ..Default::default()
    }
}

fn source_file(uri: &Uri, text: Arc<str>) -> SourceFile {
    let path = uri
        .to_file_path()
        .map_or_else(|| PathBuf::from(uri.as_str()), std::borrow::Cow::into_owned);
    SourceFile::from_shared(0, path, text)
}

const fn token_type(kind: HighlightKind) -> u32 {
    match kind {
        HighlightKind::Comment => 0,
        HighlightKind::Keyword => 1,
        HighlightKind::Number => 2,
        HighlightKind::String => 3,
        HighlightKind::Operator => 4,
        HighlightKind::Namespace => 5,
        HighlightKind::Type => 6,
        HighlightKind::Function => 7,
        HighlightKind::Parameter => 8,
        HighlightKind::Property => 9,
        HighlightKind::Variable => 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[tokio::test(flavor = "current_thread")]
    async fn queued_syntax_rejects_replaced_buffers_without_blocking_edits() {
        let (service, _socket) = tower_lsp_server::LspService::new(Backend::new);
        let backend = service.inner();
        let uri = "untitled:queued.trn".parse::<Uri>().unwrap();
        let source = "namespace app\nfunction main;\n  print; 1\n";
        backend.update_document(uri.clone(), source.into(), 1).await;
        backend.semantic_document(&uri).await.unwrap();
        let gate = backend.syntax_workers.acquire_many(2).await.unwrap();
        let params =
            serde_json::from_value(serde_json::json!({"textDocument":{"uri":uri}})).unwrap();
        let (tokens, edits, ()) = tokio::join!(biased;
            backend.semantic_tokens_full(params),
            backend.format_edits(uri.clone()),
            async {
                backend.update_document(uri.clone(), source.replace('1', "2"), 2).await;
                assert_eq!(backend.status_for(&uri).await["requestedVersion"], 2);
                drop(gate);
            },
        );
        assert_eq!(
            tokens.unwrap_err().code,
            JsonRpcError::content_modified().code
        );
        assert_eq!(
            edits.unwrap_err().code,
            JsonRpcError::content_modified().code
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn queued_edits_keep_one_waiter_and_analyze_the_latest_text() {
        let (service, _socket) = tower_lsp_server::LspService::new(Backend::new);
        let backend = service.inner();
        let gate = backend
            .preparation
            .acquire_many(u32::try_from(preparation::WORKERS).unwrap())
            .await
            .unwrap();
        let uri = "untitled:burst.trn".parse::<Uri>().unwrap();
        // This runtime belongs to the test. While the gate is held no
        // preparation can finish, so a task per edit would stay observable.
        let metrics = tokio::runtime::Handle::current().metrics();
        let baseline = metrics.num_alive_tasks();
        for version in 1..=128 {
            let text = format!("namespace burst\nfunction main;\n    print; {version}\n");
            backend.update_document(uri.clone(), text, version).await;
        }
        assert_eq!(metrics.num_alive_tasks() - baseline, 1);
        drop(gate);
        let document = backend.semantic_document(&uri).await.unwrap();
        assert_eq!(document.analyzed_version, Some(128));
        let source = document
            .tooling()
            .unwrap()
            .snapshot_source(&document.snapshot_id, uri.as_str())
            .unwrap();
        assert!(source.text().ends_with("print; 128\n"));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn queued_references_survive_only_unrelated_edits() {
        let (service, _socket) = tower_lsp_server::LspService::new(Backend::new);
        let backend = service.inner();
        let other = "untitled:other.trn".parse::<Uri>().unwrap();
        let main = "untitled:main.trn".parse::<Uri>().unwrap();
        let source =
            "namespace app\nfunction run int;\n    return 1\nfunction main;\n    _ = run;\n";
        for uri in [&other, &main] {
            backend.update_document(uri.clone(), source.into(), 1).await;
            backend.semantic_document(uri).await.unwrap();
        }
        for edited in [&other, &main] {
            let gate = backend.query_workers.acquire_many(4).await.unwrap();
            let params = serde_json::from_value(serde_json::json!({
                "textDocument":{"uri":main}, "position":{"line":4,"character":9},
                "context":{"includeDeclaration":false}
            }))
            .unwrap();
            let (result, ()) = tokio::join!(biased;
                backend.references(params),
                async {
                    backend.update_document(edited.clone(), source.replace("run", "next"), 2).await;
                    drop(gate);
                },
            );
            if edited == &main {
                assert_eq!(
                    result.unwrap_err().code,
                    JsonRpcError::content_modified().code
                );
            } else {
                let sites = result.unwrap().unwrap();
                assert_eq!(sites.len(), 1);
                assert_eq!(sites[0].uri, main);
                assert_eq!(sites[0].range.start, Position::new(4, 8));
            }
        }
    }

    fn write_nested_packages(root: &std::path::Path) -> PathBuf {
        let nested = root.join("src/inner");
        fs::create_dir_all(nested.join("src")).unwrap();
        fs::write(
            root.join("package.toml"),
            "package = 'outer'\n[namespaces]\nouter = 'src'\n",
        )
        .unwrap();
        fs::write(
            nested.join("package.toml"),
            r#"package = "nested"
[namespaces]
"outer/inner/src" = "src"
[consumers.result]
command = "/bin/sh"
args = ["-c", "printf x >> runs; cat > request.json; cat response.json"]
declarations = ["/outer/inner/src::run"]
"#,
        )
        .unwrap();
        nested
    }

    #[tokio::test]
    async fn nested_overlays_keep_their_consumer_owner() {
        let root = std::env::temp_dir().join(format!("terrane-lsp-owner-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let nested = write_nested_packages(&root);
        let response = nested.join("response.json");
        let valid = r#"{"format":1,"diagnostics":[],"generated_sources":[]}"#;
        fs::write(&response, valid).unwrap();
        let source = |path: &str, text: &str| {
            let path = root.join(path);
            fs::write(&path, text).unwrap();
            Uri::from_file_path(path).unwrap()
        };
        let outer = "namespace outer\nfunction main;\n    print; 1\n";
        let inner =
            "namespace outer/inner/src\n@[doc; unsaved-marker]\nfunction run int;\n    return 1\n";
        let peer = "namespace outer/inner/src\nfunction main;\n    _ = run;\n";
        let outer_uri = source("src/main.trn", outer);
        let inner_uri = source(
            "src/inner/src/run.trn",
            &inner.replace("unsaved-marker", "disk"),
        );
        let peer_uri = source("src/inner/src/main.trn", peer);
        let (service, _socket) = tower_lsp_server::LspService::new(Backend::new);
        let backend = service.inner();
        backend
            .consumer_execution
            .set(analysis::ConsumerExecution::Workspace(
                vec![nested.canonicalize().unwrap()].into(),
            ))
            .unwrap();

        // Queue all three edits before starting the outer pass. Its namespace
        // discovery really includes both inner files, but it cannot prepare them.
        let guard = backend
            .preparation
            .acquire_many(u32::try_from(preparation::WORKERS).unwrap())
            .await
            .unwrap();
        tokio::join!(biased;
            backend.update_document(outer_uri.clone(), outer.into(), 1),
            backend.update_document(inner_uri.clone(), inner.into(), 1),
            backend.update_document(peer_uri.clone(), peer.into(), 1),
            async { drop(guard); },
        );
        tokio::join!(
            backend.semantic_document(&outer_uri),
            backend.semantic_document(&inner_uri),
            backend.semantic_document(&peer_uri),
        );
        let documents = backend.documents.read().await;
        let nested_snapshot = &documents[&inner_uri].snapshot_id;
        assert_ne!(nested_snapshot, &documents[&outer_uri].snapshot_id);
        assert_eq!(nested_snapshot, &documents[&peer_uri].snapshot_id);
        assert!(
            documents[&inner_uri]
                .published_diagnostics
                .as_ref()
                .unwrap()
                .is_empty(),
            "{:?}",
            documents[&inner_uri].published_diagnostics
        );
        assert_eq!(fs::read_to_string(nested.join("runs")).unwrap(), "x");
        let request = fs::read_to_string(nested.join("request.json")).unwrap();
        assert!(request.contains("unsaved-marker"), "{request}");
        drop(documents);

        // Closing an overlay invalidates even a very recent sibling pass. A
        // consumer input not tracked by document versions must be read again.
        fs::write(&response, "broken").unwrap();
        backend
            .did_close(DidCloseTextDocumentParams {
                text_document: TextDocumentIdentifier { uri: peer_uri },
            })
            .await;
        let blocked = backend.semantic_document(&inner_uri).await.unwrap();
        assert!(
            blocked
                .published_diagnostics
                .unwrap()
                .iter()
                .any(|item| item.code == "S2060")
        );
        fs::write(&response, valid).unwrap();
        backend
            .update_document(inner_uri.clone(), inner.into(), 2)
            .await;
        backend.semantic_document(&inner_uri).await.unwrap();
        assert!(
            backend.documents.read().await[&inner_uri]
                .published_diagnostics
                .as_ref()
                .unwrap()
                .is_empty()
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn navigation_without_a_diagnostic_does_not_claim_an_edit() {
        let document = Document {
            text: Arc::from("function main;\n"),
            version: 1,
            snapshot_id: String::new(),
            owner: None,
            prepared_at: None,
            published_diagnostics: None,
            readiness: Arc::default(),
            status: None,
            analyzed_version: None,
            last_success: None,
            view: None,
            evicted: None,
            generated_source: false,
        };
        let invalid = document
            .navigation::<()>(Ok(Availability::Invalid), true)
            .unwrap_err();
        assert_eq!(invalid.code, ErrorCode::ServerError(-32803));
        assert!(invalid.message.contains("invalid-analysis"));
        let mut tooling = terrane_compiler::tooling::ToolingEngine::default();
        let expired = tooling.references("expired", "file:///main.trn", 0);
        let error = document.navigation(expired, false).unwrap_err();
        assert_eq!(error.code, ErrorCode::ServerError(-32803));
        assert!(error.message.contains("expired-snapshot"));
        let snapshot = tooling
            .open_snapshot(
                vec![terrane_compiler::tooling::SourceInput {
                    uri: "file:///main.trn".to_owned(),
                    text: document.text.to_string(),
                }],
                None,
                None,
                terrane_compiler::tooling::SnapshotOptions::default(),
            )
            .unwrap();
        let unknown = tooling.references(&snapshot.snapshot_id, "file:///other.trn", 0);
        let error = document.navigation(unknown, true).unwrap_err();
        assert_eq!(error.code, ErrorCode::ServerError(-32803));
        assert!(error.message.contains("unknown-source"), "{error}");
    }

    #[test]
    fn negotiated_position_encodings_round_trip_unicode_offsets() {
        let text = "a🙂é\nnext";
        let offset = text.find('é').expect("unicode character");
        for (encoding, character) in [
            (PositionEncodingKind::UTF8, 5),
            (PositionEncodingKind::UTF16, 3),
            (PositionEncodingKind::UTF32, 2),
        ] {
            let position = position_for_offset(text, offset, &encoding);
            assert_eq!(position, Position::new(0, character));
            assert_eq!(byte_offset(text, position, &encoding), Some(offset));
        }
    }

    #[test]
    fn diagnostic_offsets_are_bounded_to_valid_document_positions() {
        let text = "a🙂\nnext";
        assert_eq!(
            position_for_offset(text, 2, &PositionEncodingKind::UTF16),
            Position::new(0, 1)
        );
        assert_eq!(
            position_for_offset(text, usize::MAX, &PositionEncodingKind::UTF16),
            Position::new(1, 4)
        );
    }

    #[test]
    fn document_symbols_come_from_compiler_snapshot_fields() {
        let text = "namespace symbols\n\npublic unsafe function inspect;\n\nasync function main;\n    value int = 1\n";
        let uri = "file:///workspace/symbols.trn";
        let mut tooling = terrane_compiler::tooling::ToolingEngine::default();
        let snapshot = tooling
            .open_snapshot(
                vec![terrane_compiler::tooling::SourceInput {
                    uri: uri.to_owned(),
                    text: text.to_owned(),
                }],
                None,
                None,
                terrane_compiler::tooling::SnapshotOptions::default(),
            )
            .expect("snapshot");
        let syntax = tooling
            .syntax(&snapshot.snapshot_id, uri, None)
            .expect("syntax");
        let mut symbols = Vec::new();
        collect_document_symbols(
            &syntax.root,
            text,
            &PositionEncodingKind::UTF16,
            &mut symbols,
        );

        assert!(symbols.iter().any(|symbol| symbol.name == "main"));
        assert!(symbols.iter().any(|symbol| symbol.name == "value"));
        assert!(!symbols.iter().any(|symbol| symbol.name == "async"));
        assert!(symbols.iter().any(|symbol| {
            symbol.name == "inspect" && symbol.detail.as_deref() == Some("unsafe contract")
        }));
    }

    #[test]
    fn diagnostics_use_utf16_positions_at_both_ends_of_multiline_spans() {
        let source = SourceFile::new(0, "editor.trn".into(), "🙂 start\nend".to_owned());
        let diagnostic =
            TerraneDiagnostic::error("S0000", "multiline", Span::new(0, 0, source.text().len()));

        let converted = lsp_diagnostic(&source, &diagnostic);

        assert_eq!(converted.range.start, Position::new(0, 0));
        assert_eq!(converted.range.end, Position::new(1, 3));
    }

    #[test]
    fn diagnostics_retain_compiler_help() {
        let source = SourceFile::new(0, "editor.trn".into(), "bad".to_owned());
        let diagnostic = TerraneDiagnostic::error("S0000", "invalid source", Span::new(0, 0, 3))
            .with_help("replace it");

        let converted = lsp_diagnostic(&source, &diagnostic);

        assert_eq!(converted.message, "invalid source\n\nhelp: replace it");
    }

    #[test]
    fn package_snapshots_resolve_definitions_across_source_units() {
        let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repository root");
        let child_path = repository
            .join("tests/conformance/check/parent-namespace-function/app/child/child.trn")
            .canonicalize()
            .expect("child fixture");
        let disk_child = std::fs::read_to_string(&child_path).expect("child source");
        let child_text: Arc<str> = format!("{disk_child}\n# unsaved editor overlay\n").into();
        let child_uri = format!("file://{}", child_path.display());
        let uri = child_uri.parse::<Uri>().expect("file URI");
        let SnapshotInputs {
            sources, package, ..
        } = snapshot_inputs(&uri, &child_text, &HashMap::new()).expect("package snapshot inputs");
        assert_eq!(package.as_ref().unwrap().package().units.len(), 2);
        assert_eq!(
            sources
                .iter()
                .find(|source| source.uri() == child_uri)
                .map(EditorSource::text),
            Some(child_text.as_ref())
        );

        let mut tooling = terrane_compiler::tooling::ToolingEngine::default();
        let snapshot = EditorWorkspace::default()
            .open(
                &mut tooling,
                sources,
                package,
                terrane_compiler::tooling::SnapshotOptions {
                    semantic: true,
                    ..terrane_compiler::tooling::SnapshotOptions::default()
                },
                |_| {},
            )
            .expect("semantic package snapshot");
        assert_eq!(snapshot.profile, "default");
        assert!(matches!(
            snapshot.build_id,
            terrane_compiler::tooling::Availability::NotYetAnalyzed
        ));
        assert!(matches!(
            snapshot.dependency_projection,
            terrane_compiler::tooling::Availability::Known(_)
        ));
        let use_offset = child_text.find("double").expect("parent function use");
        let terrane_compiler::tooling::Availability::Known(definition) = tooling
            .definition(&snapshot.snapshot_id, &child_uri, use_offset)
            .expect("cross-file definition")
        else {
            panic!("cross-file definition should be known");
        };
        assert_ne!(definition.uri, child_uri);
        assert!(definition.uri.ends_with("/app/main.trn"));
    }

    #[test]
    fn package_snapshots_include_and_analyze_terrane_library_sources() {
        let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repository root");
        let app_path = repository
            .join("tests/conformance/check/terrane-library-package/src/main.trn")
            .canonicalize()
            .expect("library consumer fixture");
        let app_text: Arc<str> = std::fs::read_to_string(&app_path)
            .expect("application source")
            .into();
        let app_uri = format!("file://{}", app_path.display());
        let uri = app_uri.parse::<Uri>().expect("file URI");
        let SnapshotInputs {
            sources, package, ..
        } = snapshot_inputs(&uri, &app_text, &HashMap::new()).expect("package inputs");
        let graph = package.as_ref().unwrap().package();
        assert!(
            graph
                .units
                .iter()
                .any(|unit| unit.source.path().ends_with("library/src/library.trn"))
        );
        assert_eq!(graph.units.len(), 2);

        let mut tooling = terrane_compiler::tooling::ToolingEngine::default();
        EditorWorkspace::default()
            .open(
                &mut tooling,
                sources,
                package,
                terrane_compiler::tooling::SnapshotOptions {
                    semantic: true,
                    ..terrane_compiler::tooling::SnapshotOptions::default()
                },
                |_| {},
            )
            .expect("semantic library snapshot");
    }

    #[cfg(unix)]
    #[test]
    fn package_inputs_keep_encoded_alias_overlays() {
        let root = std::env::temp_dir().join(format!("terrane-lsp-alias-{}", std::process::id()));
        std::fs::create_dir_all(root.join("real/src")).unwrap();
        std::fs::write(
            root.join("real/package.toml"),
            "package = 'alias-app'\n[namespaces]\nalias-app = 'src'\n",
        )
        .unwrap();
        let main_text = "namespace alias-app\nfunction main;\n    print; (answer;)\n";
        let disk_value = "namespace alias-app\nfunction answer int;\n    return 1\n";
        let overlay_value = "namespace alias-app\nfunction answer string;\n    return 'overlay'\n";
        std::fs::write(root.join("real/src/main.trn"), main_text).unwrap();
        std::fs::write(root.join("real/src/value.trn"), disk_value).unwrap();
        std::os::unix::fs::symlink(root.join("real"), root.join("alias space #")).unwrap();
        let main_uri = Uri::from_file_path(root.join("alias space #/src/main.trn")).unwrap();
        let value_uri = Uri::from_file_path(root.join("alias space #/src/value.trn")).unwrap();
        let overlays = HashMap::from([(value_uri.clone(), Arc::from(overlay_value))]);
        let SnapshotInputs {
            sources, package, ..
        } = snapshot_inputs(&main_uri, &Arc::from(main_text), &overlays).unwrap();
        let mut engine = terrane_compiler::tooling::ToolingEngine::default();
        let snapshot = EditorWorkspace::default()
            .open(
                &mut engine,
                sources,
                package,
                terrane_compiler::tooling::SnapshotOptions {
                    semantic: true,
                    ..Default::default()
                },
                |_| {},
            )
            .unwrap();
        let proposal = engine
            .propose_rename(
                &snapshot.snapshot_id,
                main_uri.as_str(),
                main_text.find("answer").unwrap() + 1,
                "renamed",
            )
            .unwrap();
        assert!(
            proposal.preview_diagnostics.is_empty(),
            "{:?}",
            proposal.preview_diagnostics
        );
        assert_eq!(proposal.replacements.len(), 2);
        assert!(
            proposal
                .replacements
                .iter()
                .any(|edit| edit.uri == main_uri.as_str())
        );
        assert!(
            proposal
                .replacements
                .iter()
                .any(|edit| edit.uri == value_uri.as_str())
        );
        let syntax = engine
            .syntax(&snapshot.snapshot_id, value_uri.as_str(), None)
            .unwrap();
        assert!(syntax.diagnostics.is_empty(), "{:?}", syntax.diagnostics);
        std::fs::remove_dir_all(root).unwrap();
    }

    fn assert_clean(analysis: &Analysis) {
        assert!(
            analysis.diagnostics.is_empty(),
            "{:?}",
            analysis.diagnostics
        );
    }

    #[test]
    fn trusted_package_navigates_unopened_policy_helper() {
        use terrane_compiler::tooling::Availability;

        let root = std::env::temp_dir().join(format!("terrane-lsp-policy-{}", std::process::id()));
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(
            root.join("package.toml"),
            "package = 'service'\n[namespaces]\nservice = 'src'\n",
        )
        .unwrap();
        let main = "namespace service\nfunction main;\n    _ = environment-setting; 'APP_DEBUG'\n";
        let policy = "namespace service\nfunction environment-setting string; name string\n    return name\nfunction policy;\n    _ = environment-setting; 'APP_TOKEN'\n";
        let main_path = root.join("src/main.trn");
        let policy_path = root.join("src/policy.trn");
        std::fs::write(&main_path, main).unwrap();
        std::fs::write(&policy_path, policy).unwrap();
        let main_uri = Uri::from_file_path(&main_path).unwrap();
        let policy_uri = Uri::from_file_path(&policy_path).unwrap();
        let mut tooling = ToolingEngine::default();
        let execution = analysis::ConsumerExecution::Enabled;
        let main: Arc<str> = main.into();
        let tracker = Readiness::default();
        let workspace = EditorWorkspace::default();
        let mut snapshot = |overlays: &HashMap<_, _>| {
            analysis::snapshot(
                &main_uri,
                &main,
                overlays,
                &mut tooling,
                &workspace,
                &execution,
                &tracker,
            )
        };
        let prepared = snapshot(&HashMap::new());
        assert_clean(&prepared);
        {
            let tooling = prepared.view.as_ref().unwrap();
            let main_call = main.find("environment-setting").unwrap();
            let definition = tooling
                .definition(&prepared.snapshot_id, main_uri.as_str(), main_call)
                .unwrap();
            let Availability::Known(definition) = definition else {
                panic!("unopened same-namespace declaration should resolve");
            };
            assert_eq!(definition.uri, policy_uri.as_str());
            assert_eq!(
                definition.span.start,
                policy.find("environment-setting").unwrap()
            );
            let Availability::Known(references) = tooling
                .references(&prepared.snapshot_id, main_uri.as_str(), main_call)
                .unwrap()
            else {
                panic!("both call sites and declaration should resolve");
            };
            assert_eq!(references.len(), 3);
            assert!(
                references
                    .iter()
                    .any(|site| { site.uri == main_uri.as_str() && site.span.start == main_call })
            );
            assert!(references.iter().any(|site| {
                site.uri == policy_uri.as_str()
                    && site.span.start == policy.rfind("environment-setting").unwrap()
            }));
        }

        let broken = policy.replace("return name", "return missing-name");
        let overlays = HashMap::from([(policy_uri, Arc::from(broken.as_str()))]);
        let blocked = snapshot(&overlays);
        assert!(
            blocked.diagnostics.iter().any(|diagnostic| {
                diagnostic.span.is_none()
                    && diagnostic.message.contains("src/policy.trn")
                    && diagnostic.message.contains("missing-name")
            }),
            "{:?}",
            blocked.diagnostics
        );
        // Closing the overlay must restore the loaded helper. Its provenance
        // only covers this preparation, not the next read after an external edit.
        let mut refresh = || snapshot(&HashMap::new());
        let restored = refresh();
        assert_clean(&restored);
        std::fs::write(&policy_path, broken).unwrap();
        let changed = refresh();
        assert!(
            changed.diagnostics.iter().any(|diagnostic| {
                diagnostic.message.contains("src/policy.trn")
                    && diagnostic.message.contains("missing-name")
            }),
            "{:?}",
            changed.diagnostics
        );
        std::fs::write(&policy_path, policy).unwrap();
        let recovered = refresh();
        assert_clean(&recovered);
        std::fs::remove_dir_all(root).unwrap();
    }
}
