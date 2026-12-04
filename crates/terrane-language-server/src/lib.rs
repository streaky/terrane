mod analysis;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use terrane_compiler::highlight::{Highlight, HighlightKind, highlight};
use terrane_compiler::tooling::DiagnosticProjection;
#[cfg(test)]
use terrane_compiler::{Diagnostic as TerraneDiagnostic, Severity};
use terrane_compiler::{SourceFile, Span};
use tokio::sync::{OwnedMutexGuard, RwLock};
use tower_lsp_server::jsonrpc::{Error as JsonRpcError, Result};
use tower_lsp_server::ls_types::request::{GotoImplementationParams, GotoImplementationResponse};
use tower_lsp_server::ls_types::{
    CodeAction, CodeActionKind, CodeActionOrCommand, CodeActionParams,
    CodeActionProviderCapability, CodeActionResponse, CompletionItem, CompletionItemKind,
    CompletionOptions, CompletionParams, CompletionResponse, Diagnostic, DiagnosticSeverity,
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
    DocumentChanges, DocumentFormattingParams, DocumentSymbol, DocumentSymbolParams,
    DocumentSymbolResponse, Documentation, GotoDefinitionParams, GotoDefinitionResponse, Hover,
    HoverContents, HoverParams, HoverProviderCapability, ImplementationProviderCapability,
    InitializeParams, InitializeResult, InitializedParams, InlayHint, InlayHintKind,
    InlayHintOptions, InlayHintParams, InlayHintServerCapabilities, Location as LspLocation,
    MarkedString, MarkupContent, MarkupKind, MessageType, NumberOrString, OneOf,
    OptionalVersionedTextDocumentIdentifier, ParameterInformation, ParameterLabel, Position,
    PositionEncodingKind, Range, ReferenceParams, RenameParams, SemanticToken,
    SemanticTokenModifier, SemanticTokenType, SemanticTokens, SemanticTokensFullOptions,
    SemanticTokensLegend, SemanticTokensOptions, SemanticTokensParams, SemanticTokensResult,
    SemanticTokensServerCapabilities, ServerCapabilities, ServerInfo, SignatureHelp,
    SignatureHelpOptions, SignatureHelpParams, SignatureInformation, SymbolKind, TextDocumentEdit,
    TextDocumentIdentifier, TextDocumentSyncCapability, TextDocumentSyncKind, TextEdit, Uri,
    WorkspaceEdit,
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

#[derive(Clone, Debug)]
struct Document {
    text: Arc<str>,
    version: i32,
    snapshot_id: String,
    prepared_at: Option<std::time::Instant>,
    published_diagnostics: Option<Arc<[DiagnosticProjection]>>,
}

#[derive(Debug)]
struct Analysis {
    snapshot_id: String,
    source_texts: HashMap<String, String>,
    diagnostics: Vec<DiagnosticProjection>,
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
#[derive(Debug)]
pub struct Backend {
    client: Client,
    documents: Arc<RwLock<HashMap<Uri, Document>>>,
    tooling: Arc<Mutex<terrane_compiler::tooling::ToolingEngine>>,
    position_encoding: Arc<Mutex<PositionEncodingKind>>,
    allow_consumer_execution: AtomicBool,
    hover_markup: OnceLock<MarkupKind>,
    completion_markdown: AtomicBool,
    preparation: Arc<tokio::sync::Mutex<()>>,
    // Order diagnostic notifications (including the close clear) with document edits.
    publication: tokio::sync::Mutex<()>,
}

impl Backend {
    #[must_use]
    pub fn new(client: Client) -> Self {
        Self {
            client,
            documents: Arc::new(RwLock::new(HashMap::new())),
            tooling: Arc::new(Mutex::new(terrane_compiler::tooling::ToolingEngine::new(
                usize::MAX,
                usize::MAX,
            ))),
            position_encoding: Arc::new(Mutex::new(PositionEncodingKind::UTF16)),
            allow_consumer_execution: AtomicBool::new(false),
            hover_markup: OnceLock::new(),
            completion_markdown: AtomicBool::new(false),
            preparation: Arc::new(tokio::sync::Mutex::new(())),
            publication: tokio::sync::Mutex::new(()),
        }
    }

    async fn analyze(&self, uri: &Uri, text: &Arc<str>) -> Analysis {
        let mut overlays = self
            .documents
            .read()
            .await
            .iter()
            .map(|(uri, document)| (uri.to_string(), document.text.to_string()))
            .collect::<HashMap<_, _>>();
        overlays.insert(uri.to_string(), text.to_string());
        let uri = uri.clone();
        let text = Arc::clone(text);
        let tooling = Arc::clone(&self.tooling);
        let trusted = self.allow_consumer_execution.load(Ordering::Relaxed);
        tokio::task::spawn_blocking(move || {
            analysis::snapshot(&uri, &text, &overlays, &tooling, trusted)
        })
        .await
        .expect("editor analysis worker")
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
            let snapshot_id = documents
                .get(&uri)
                .map_or_else(String::new, |document| document.snapshot_id.clone());
            documents.insert(
                uri.clone(),
                Document {
                    text: Arc::clone(&text),
                    version,
                    snapshot_id,
                    prepared_at: None,
                    published_diagnostics: None,
                },
            );
        }
        let preparation = Arc::clone(&self.preparation).lock_owned().await;
        if self
            .documents
            .read()
            .await
            .get(&uri)
            .is_none_or(|document| !Arc::ptr_eq(&document.text, &text))
        {
            return;
        }
        let analysis = self.analyze(&uri, &text).await;
        self.install_analysis(&uri, &text, analysis, preparation)
            .await;
    }

    /// Consumer-owned inputs can change without a document notification. Reprepare at
    /// a bounded interval rather than loading the package on every semantic request.
    async fn semantic_document(&self, uri: &Uri) -> Option<Document> {
        let preparation = Arc::clone(&self.preparation).lock_owned().await;
        let document = self.documents.read().await.get(uri)?.clone();
        let stale = document
            .prepared_at
            .is_none_or(|last| last.elapsed() >= SEMANTIC_REFRESH_INTERVAL);
        if stale {
            let analysis = self.analyze(uri, &document.text).await;
            self.install_analysis(uri, &document.text, analysis, preparation)
                .await;
        }
        let documents = self.documents.read().await;
        let current = documents.get(uri)?;
        Arc::ptr_eq(&current.text, &document.text).then(|| current.clone())
    }

    fn imported_dependency_item<'doc>(
        &self,
        document: &'doc Document,
        uri: &Uri,
        name: &str,
    ) -> Option<(&'doc str, &'doc str)> {
        let tooling = self.tooling.lock().expect("tooling engine lock");
        imported_dependency_item(&document.text, name, |offset| {
            tooling
                .is_documentation(&document.snapshot_id, uri.as_str(), offset)
                .unwrap_or(false)
        })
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
                        && analysis.source_texts.get(peer.as_str()).map(String::as_str)
                            == Some(&*document.text)
                })
                .map(|(peer, _)| peer.to_string())
                .collect::<Vec<_>>()
        };
        if peer_uris.is_empty() {
            return Some(HashMap::new());
        }
        let tooling = Arc::clone(&self.tooling);
        let snapshot_id = analysis.snapshot_id.clone();
        Some(
            tokio::task::spawn_blocking(move || {
                let tooling = tooling.lock().expect("tooling engine lock");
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

    async fn install_analysis(
        &self,
        uri: &Uri,
        text: &Arc<str>,
        analysis: Analysis,
        preparation: OwnedMutexGuard<()>,
    ) {
        let Some(mut projections) = self.sibling_diagnostics(uri, text, &analysis).await else {
            self.retire_snapshots([analysis.snapshot_id], preparation)
                .await
                .expect("editor snapshot retirement worker");
            return;
        };
        projections.insert(uri.to_string(), analysis.diagnostics);
        let publication = self.publication.lock().await;
        let mut documents = self.documents.write().await;
        if !documents
            .get(uri)
            .is_some_and(|document| Arc::ptr_eq(&document.text, text))
        {
            drop(documents);
            drop(publication);
            self.retire_snapshots([analysis.snapshot_id], preparation)
                .await
                .expect("editor snapshot retirement worker");
            return;
        }
        let mut expired = HashSet::new();
        let mut publications = Vec::new();
        let prepared_at = std::time::Instant::now();
        for (open_uri, document) in &mut *documents {
            let key = open_uri.as_str();
            if open_uri != uri
                && analysis.source_texts.get(key).map(String::as_str) != Some(&*document.text)
            {
                continue;
            }
            if document.snapshot_id != analysis.snapshot_id {
                let previous =
                    std::mem::replace(&mut document.snapshot_id, analysis.snapshot_id.clone());
                if !previous.is_empty() {
                    expired.insert(previous);
                }
                document.prepared_at = None;
            } else if document.prepared_at.is_some() {
                document.prepared_at = Some(prepared_at);
            }
            if let Some(diagnostics) = projections.remove(key) {
                if document.published_diagnostics.as_deref() == Some(diagnostics.as_slice()) {
                    document.prepared_at = Some(prepared_at);
                    continue;
                }
                // Cancellation before send must not make the new snapshot look
                // as though these diagnostics have already been published.
                document.prepared_at = None;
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
            document.prepared_at = Some(prepared_at);
        }
        drop(publication);
        if let Some(retirement) = retirement {
            retirement.await.expect("editor snapshot retirement worker");
        }
    }

    fn retire_snapshots(
        &self,
        snapshots: impl IntoIterator<Item = String> + Send + 'static,
        preparation: OwnedMutexGuard<()>,
    ) -> tokio::task::JoinHandle<()> {
        let documents = Arc::clone(&self.documents);
        let tooling = Arc::clone(&self.tooling);
        tokio::task::spawn_blocking(move || {
            // Hold preparation even if the awaiting semantic request is cancelled.
            let _preparation = preparation;
            let expired = {
                let documents = documents.blocking_read();
                let retained: HashSet<_> = documents
                    .values()
                    .map(|document| document.snapshot_id.as_str())
                    .collect();
                snapshots
                    .into_iter()
                    .filter(|id| !retained.contains(id.as_str()))
                    .collect::<Vec<_>>()
            };
            if !expired.is_empty() {
                let mut tooling = tooling.lock().expect("tooling engine lock");
                for snapshot in expired {
                    let _ = tooling.close_snapshot(&snapshot);
                }
            }
        })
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
        let _preparation = self.preparation.lock().await;
        let uri = params.text_document.uri;
        let (document, overlays) = {
            let documents = self.documents.read().await;
            let Some(document) = documents.get(&uri).cloned() else {
                return Ok(None);
            };
            let overlays = documents
                .iter()
                .map(|(uri, document)| (uri.to_string(), document.text.to_string()))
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
        let tooling = Arc::clone(&self.tooling);
        let trusted = self.allow_consumer_execution.load(Ordering::Relaxed);
        tokio::task::spawn_blocking(move || {
            analysis::generated_rust(&uri, &document.text, &overlays, &tooling, trusted, offset)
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
        self.allow_consumer_execution.store(
            params
                .initialization_options
                .as_ref()
                .and_then(|options| options.get("allowConsumerExecution"))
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
                completion_provider: Some(CompletionOptions::default()),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                signature_help_provider: Some(SignatureHelpOptions {
                    trigger_characters: Some(vec![";".to_owned()]),
                    ..Default::default()
                }),
                inlay_hint_provider: Some(OneOf::Right(InlayHintServerCapabilities::Options(
                    InlayHintOptions::default(),
                ))),
                definition_provider: Some(OneOf::Left(true)),
                references_provider: Some(OneOf::Left(true)),
                rename_provider: Some(OneOf::Left(true)),
                implementation_provider: Some(ImplementationProviderCapability::Simple(true)),
                code_action_provider: Some(CodeActionProviderCapability::Simple(true)),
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
        let closed = self.documents.write().await.remove(&uri);
        self.client.publish_diagnostics(uri, Vec::new(), None).await;
        drop(publication);
        if let Some(document) = closed
            && !document.snapshot_id.is_empty()
        {
            // Recheck under preparation: an in-flight analysis may have found
            // this same content-addressed snapshot and shared it in the meantime.
            let preparation = Arc::clone(&self.preparation).lock_owned().await;
            self.retire_snapshots([document.snapshot_id], preparation)
                .await
                .expect("editor snapshot retirement worker");
        }
    }

    async fn semantic_tokens_full(
        &self,
        params: SemanticTokensParams,
    ) -> Result<Option<SemanticTokensResult>> {
        let uri = params.text_document.uri;
        let documents = self.documents.read().await;
        let Some(document) = documents.get(&uri) else {
            return Ok(None);
        };
        let source = source_file(&uri, &document.text);
        let output = highlight(&source);
        Ok(Some(SemanticTokensResult::Tokens(SemanticTokens {
            result_id: Some(document.version.to_string()),
            data: encode_semantic_tokens(source.text(), &output.highlights),
        })))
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
        let Some(namespace) = dependency_import_namespace(&document.text[..offset]) else {
            return Ok(None);
        };
        if self
            .tooling
            .lock()
            .expect("tooling engine lock")
            .is_documentation(&document.snapshot_id, uri.as_str(), offset)
            .unwrap_or(false)
        {
            return Ok(None);
        }
        let Some(projection) = projection_for_uri(&uri, &document.text).await else {
            return Ok(None);
        };
        let markdown = self.completion_markdown.load(Ordering::Relaxed);
        let mut items = projection
            .dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .filter(|item| item.namespace == namespace)
            .map(|item| CompletionItem {
                label: item.name.clone(),
                kind: Some(match item.kind {
                    terrane_compiler::rust_interop::projection::ProjectedKind::Function(_) => {
                        CompletionItemKind::FUNCTION
                    }
                    _ => CompletionItemKind::CLASS,
                }),
                detail: Some(projected_item_detail(item)),
                documentation: item.docs.clone().map(|docs| {
                    if markdown {
                        Documentation::MarkupContent(markdown_content(docs))
                    } else {
                        Documentation::String(docs)
                    }
                }),
                ..Default::default()
            })
            .collect::<Vec<_>>();
        for dependency in &projection.dependencies {
            items.extend(
                dependency
                    .declined
                    .iter()
                    .filter(|item| declined_namespace(dependency, &item.rust_path) == namespace)
                    .filter_map(|item| {
                        item.rust_path
                            .rsplit("::")
                            .next()
                            .map(|name| CompletionItem {
                                label: name.to_owned(),
                                kind: Some(CompletionItemKind::REFERENCE),
                                detail: Some(item.rust_path.clone()),
                                documentation: Some(Documentation::String(format!(
                                    "Not projected: {}",
                                    item.reason
                                ))),
                                ..Default::default()
                            })
                    }),
            );
        }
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
            let tooling = self.tooling.lock().expect("tooling engine lock");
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
        if let Some(object) = object
            && let Some(hover) = semantic_hover(object, &document.text, &encoding, markup)
        {
            return Ok(Some(hover));
        }
        let Some(name) = word_at(&document.text, offset) else {
            return Ok(None);
        };
        let Some(projection) = projection_for_uri(&uri, &document.text).await else {
            return Ok(None);
        };
        let namespace = self
            .imported_dependency_item(&document, &uri, name)
            .map(|(path, _)| path);
        let content = projected_hover_content(&projection, name, namespace, markup);
        Ok(content.map(|content| Hover {
            contents: hover_contents(content, markup),
            range: None,
        }))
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
        let (signature, context) = {
            let tooling = self.tooling.lock().expect("tooling engine lock");
            if tooling
                .is_documentation(&document.snapshot_id, uri.as_str(), offset)
                .unwrap_or(false)
            {
                return Ok(None);
            }
            (
                tooling
                    .signature_help(&document.snapshot_id, &uri.to_string(), offset)
                    .ok()
                    .flatten(),
                tooling
                    .call_argument_context(&document.snapshot_id, &uri.to_string(), offset)
                    .ok()
                    .flatten(),
            )
        };
        if let Some(signature) = signature {
            let active_parameter = signature
                .active_parameter
                .map(|active| u32::try_from(active).unwrap_or(u32::MAX));
            return Ok(Some(SignatureHelp {
                signatures: vec![SignatureInformation {
                    label: signature.label,
                    documentation: None,
                    parameters: Some(
                        signature
                            .parameters
                            .into_iter()
                            .map(|label| ParameterInformation {
                                label: ParameterLabel::Simple(label),
                                documentation: None,
                            })
                            .collect(),
                    ),
                    active_parameter,
                }],
                active_signature: Some(0),
                active_parameter,
            }));
        }
        let Some(context) = context else {
            return Ok(None);
        };
        let imported = self.imported_dependency_item(&document, &uri, &context.callee_name);
        Ok(projected_signature_help(&uri, &document.text, &context, imported).await)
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
        let hints = self
            .tooling
            .lock()
            .expect("tooling engine lock")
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
        let definition = self
            .tooling
            .lock()
            .expect("tooling engine lock")
            .definition(&document.snapshot_id, &uri.to_string(), offset)
            .ok();
        let Some(terrane_compiler::tooling::Availability::Known(location)) = definition else {
            return Ok(None);
        };
        Ok(lsp_location(&location, &self.documents, &encoding)
            .await
            .map(GotoDefinitionResponse::Scalar))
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
        let implementations = self
            .tooling
            .lock()
            .expect("tooling engine lock")
            .implementations(&document.snapshot_id, &uri.to_string(), offset)
            .ok();
        let Some(terrane_compiler::tooling::Availability::Known(implementations)) = implementations
        else {
            return Ok(None);
        };
        let mut locations = Vec::new();
        for implementation in implementations {
            if let Some(location) = lsp_location(&implementation, &self.documents, &encoding).await
            {
                locations.push(location);
            }
        }
        Ok(Some(GotoImplementationResponse::Array(locations)))
    }

    async fn references(&self, params: ReferenceParams) -> Result<Option<Vec<LspLocation>>> {
        let uri = params.text_document_position.text_document.uri;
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
            params.text_document_position.position,
            &encoding,
        ) else {
            return Ok(None);
        };
        let (references, definition) = {
            let tooling = self.tooling.lock().expect("tooling engine lock");
            (
                tooling
                    .references(&document.snapshot_id, &uri.to_string(), offset)
                    .ok(),
                tooling
                    .definition(&document.snapshot_id, &uri.to_string(), offset)
                    .ok(),
            )
        };
        let Some(terrane_compiler::tooling::Availability::Known(references)) = references else {
            return Ok(None);
        };
        let definition = match definition {
            Some(terrane_compiler::tooling::Availability::Known(location)) => Some(location),
            _ => None,
        };
        let mut locations = Vec::new();
        for location in references {
            if !params.context.include_declaration
                && definition
                    .as_ref()
                    .is_some_and(|definition| *definition == location)
            {
                continue;
            }
            if let Some(location) = lsp_location(&location, &self.documents, &encoding).await {
                locations.push(location);
            }
        }
        Ok(Some(locations))
    }

    async fn rename(&self, params: RenameParams) -> Result<Option<WorkspaceEdit>> {
        let uri = params.text_document_position.text_document.uri;
        let Some(document) = self.semantic_document(&uri).await else {
            return Ok(None);
        };
        let documents = self.documents.read().await;
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        let Some(offset) = byte_offset(
            &document.text,
            params.text_document_position.position,
            &encoding,
        ) else {
            return Ok(None);
        };
        let proposal = self
            .tooling
            .lock()
            .expect("tooling engine lock")
            .propose_rename(
                &document.snapshot_id,
                &uri.to_string(),
                offset,
                &params.new_name,
            )
            .map_err(|error| {
                JsonRpcError::invalid_params(format!("{}: {}", error.code, error.message))
            })?;
        let mut grouped = std::collections::BTreeMap::<String, Vec<_>>::new();
        for replacement in proposal.replacements {
            grouped
                .entry(replacement.uri.clone())
                .or_default()
                .push(replacement);
        }
        let mut edits = Vec::new();
        for (uri_text, replacements) in grouped {
            let Ok(edit_uri) = uri_text.parse::<Uri>() else {
                return Ok(None);
            };
            let disk_text;
            let (text, version) = if let Some(open) = documents.get(&edit_uri) {
                (open.text.as_ref(), Some(open.version))
            } else {
                let Some(path) = edit_uri.to_file_path() else {
                    return Ok(None);
                };
                let Ok(text) = std::fs::read_to_string(path) else {
                    return Ok(None);
                };
                disk_text = text;
                (disk_text.as_str(), None)
            };
            let text_edits = replacements
                .into_iter()
                .map(|replacement| {
                    OneOf::Left(TextEdit {
                        range: range_for_public_span(text, &replacement.span, &encoding),
                        new_text: replacement.text,
                    })
                })
                .collect();
            edits.push(TextDocumentEdit {
                text_document: OptionalVersionedTextDocumentIdentifier {
                    uri: edit_uri,
                    version,
                },
                edits: text_edits,
            });
        }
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
        let Some(document) = self.documents.read().await.get(&uri).cloned() else {
            return Ok(None);
        };
        let syntax = self
            .tooling
            .lock()
            .expect("tooling engine lock")
            .syntax(&document.snapshot_id, &uri.to_string(), None)
            .ok();
        let Some(syntax) = syntax else {
            return Ok(None);
        };
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        let mut symbols = Vec::new();
        collect_document_symbols(&syntax.root, &document.text, &encoding, &mut symbols);
        Ok(Some(DocumentSymbolResponse::Nested(symbols)))
    }
    async fn code_action(&self, params: CodeActionParams) -> Result<Option<CodeActionResponse>> {
        let uri = params.text_document.uri;
        let Some(document) = self.documents.read().await.get(&uri).cloned() else {
            return Ok(None);
        };
        let formatted = self
            .tooling
            .lock()
            .expect("tooling engine lock")
            .format(&document.snapshot_id, &uri.to_string())
            .ok();
        let Some(formatted) = formatted else {
            return Ok(None);
        };
        if !formatted.changed {
            return Ok(Some(Vec::new()));
        }
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        let edit = TextEdit {
            range: Range::new(
                Position::new(0, 0),
                position_for_offset(&document.text, document.text.len(), &encoding),
            ),
            new_text: formatted.text,
        };
        Ok(Some(vec![CodeActionOrCommand::CodeAction(CodeAction {
            title: "Format Terrane document".to_owned(),
            kind: Some(CodeActionKind::SOURCE),
            edit: Some(WorkspaceEdit {
                changes: Some(HashMap::from([(uri, vec![edit])])),
                ..WorkspaceEdit::default()
            }),
            ..CodeAction::default()
        })]))
    }

    async fn formatting(&self, params: DocumentFormattingParams) -> Result<Option<Vec<TextEdit>>> {
        let uri = params.text_document.uri;
        let Some(document) = self.documents.read().await.get(&uri).cloned() else {
            return Ok(None);
        };
        let formatted = self
            .tooling
            .lock()
            .expect("tooling engine lock")
            .format(&document.snapshot_id, &uri.to_string())
            .ok();
        let Some(formatted) = formatted else {
            return Ok(None);
        };
        if !formatted.changed {
            return Ok(Some(Vec::new()));
        }
        let encoding = self
            .position_encoding
            .lock()
            .expect("position encoding lock")
            .clone();
        Ok(Some(vec![TextEdit {
            range: Range::new(
                Position::new(0, 0),
                position_for_offset(&document.text, document.text.len(), &encoding),
            ),
            new_text: formatted.text,
        }]))
    }
}

fn projected_hover_content(
    projection: &terrane_compiler::rust_interop::projection::Projection,
    name: &str,
    namespace: Option<&str>,
    markup: Option<&MarkupKind>,
) -> Option<String> {
    let code = hover_code_delimiter(markup);
    projection
        .dependencies
        .iter()
        .flat_map(|dependency| &dependency.items)
        .find(|item| item.name == name && namespace.is_none_or(|value| item.namespace == value))
        .map(|item| {
            let mut text = format!("{code}{}{code}", item.rust_path);
            if let Some(requirements) = projected_execution_requirements(item) {
                text.push_str("\n\n");
                text.push_str(&requirements);
            }
            if let Some(docs) = &item.docs {
                text.push_str("\n\n");
                text.push_str(docs);
            }
            text
        })
        .or_else(|| {
            projection
                .dependencies
                .iter()
                .flat_map(|dependency| {
                    dependency
                        .declined
                        .iter()
                        .map(move |item| (dependency, item))
                })
                .find(|(dependency, item)| {
                    item.rust_path.rsplit("::").next() == Some(name)
                        && namespace.is_none_or(|value| {
                            declined_namespace(dependency, &item.rust_path) == value
                        })
                })
                .map(|(_, item)| {
                    format!(
                        "{code}{}{code}\n\nNot projected: {}",
                        item.rust_path, item.reason
                    )
                })
        })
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
type SnapshotInputs = (
    Vec<terrane_compiler::tooling::SourceInput>,
    Option<terrane_compiler::tooling::SourceInput>,
    bool,
);

fn snapshot_inputs(
    current_uri: &Uri,
    current_text: &str,
    overlays: &HashMap<String, String>,
) -> SnapshotInputs {
    package_snapshot_inputs(current_uri, current_text, overlays).unwrap_or_else(|| {
        (
            vec![terrane_compiler::tooling::SourceInput {
                uri: current_uri.to_string(),
                text: current_text.to_owned(),
            }],
            None,
            false,
        )
    })
}

fn package_snapshot_inputs(
    current_uri: &Uri,
    current_text: &str,
    overlays: &HashMap<String, String>,
) -> Option<SnapshotInputs> {
    let current_path = std::fs::canonicalize(current_uri.to_file_path()?).ok()?;
    let manifest_path = current_path
        .parent()?
        .ancestors()
        .map(|directory| directory.join(terrane_compiler::package::MANIFEST_FILE_NAME))
        .find(|candidate| candidate.is_file())?;
    let package = terrane_compiler::Package::load(&manifest_path).ok()?;
    let overlays_by_path = overlays
        .iter()
        .filter_map(|(uri, text)| {
            let parsed = uri.parse::<Uri>().ok()?;
            let path = std::fs::canonicalize(parsed.to_file_path()?).ok()?;
            Some((path, (uri, text)))
        })
        .collect::<HashMap<_, _>>();
    let source_input = |unit: &terrane_compiler::SourceUnit| {
        let path = std::fs::canonicalize(unit.source.path()).ok()?;
        let (uri, text) = if path == current_path {
            (current_uri.to_string(), current_text.to_owned())
        } else if let Some((uri, text)) = overlays_by_path.get(&path) {
            ((*uri).clone(), (*text).clone())
        } else {
            (
                Uri::from_file_path(path)?.to_string(),
                unit.source.text().to_owned(),
            )
        };
        Some(terrane_compiler::tooling::SourceInput { uri, text })
    };
    let sources = package
        .units
        .iter()
        .map(&source_input)
        .collect::<Option<Vec<_>>>()?;
    if sources
        .iter()
        .any(|source| source.uri == current_uri.to_string())
    {
        let manifest_path = std::fs::canonicalize(manifest_path).ok()?;
        let manifest = terrane_compiler::tooling::SourceInput {
            uri: Uri::from_file_path(&manifest_path)?.to_string(),
            text: std::fs::read_to_string(manifest_path).ok()?,
        };
        return Some((sources, Some(manifest), false));
    }
    let test_package = terrane_compiler::testing::TestPackage::load(&manifest_path).ok()?;
    let package = test_package.tier_packages.into_values().find(|package| {
        package.units.iter().any(|unit| {
            std::fs::canonicalize(unit.source.path()).is_ok_and(|path| path == current_path)
        })
    })?;
    let sources = package
        .units
        .iter()
        .map(source_input)
        .collect::<Option<Vec<_>>>()?;
    Some((sources, None, true))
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
    let line = line.trim_end_matches(['\r', '\n']);
    let target = usize::try_from(position.character).ok()?;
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

async fn lsp_location(
    location: &terrane_compiler::tooling::Location,
    documents: &RwLock<HashMap<Uri, Document>>,
    encoding: &PositionEncodingKind,
) -> Option<LspLocation> {
    let uri = location.uri.parse::<Uri>().ok()?;
    let text = if let Some(document) = documents.read().await.get(&uri) {
        Arc::clone(&document.text)
    } else {
        std::fs::read_to_string(uri.to_file_path()?).ok()?.into()
    };
    Some(LspLocation {
        uri,
        range: range_for_public_span(&text, &location.span, encoding),
    })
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

fn projected_item_detail(
    item: &terrane_compiler::rust_interop::projection::ProjectedItem,
) -> String {
    let mut details = vec![item.rust_path.clone()];
    if matches!(
        &item.kind,
        terrane_compiler::rust_interop::projection::ProjectedKind::Function(function)
            if function.is_unsafe
    ) || matches!(
        &item.kind,
        terrane_compiler::rust_interop::projection::ProjectedKind::Interface(interface)
            if interface.is_unsafe
    ) {
        details.push("unsafe contract; explicit acknowledgement required".to_owned());
    }
    if matches!(
        &item.kind,
        terrane_compiler::rust_interop::projection::ProjectedKind::Function(function)
            if function.chain_role.is_some()
    ) || matches!(
        &item.kind,
        terrane_compiler::rust_interop::projection::ProjectedKind::ForeignType { methods, .. }
            if methods.iter().any(|method| method.chain_role.is_some())
    ) {
        details.push("chain-only; must terminate within one expression".to_owned());
    }
    if let Some(requirements) = projected_execution_requirements(item) {
        details.push(requirements);
    }
    details.join(" — ")
}

fn projected_execution_requirements(
    item: &terrane_compiler::rust_interop::projection::ProjectedItem,
) -> Option<String> {
    let terrane_compiler::rust_interop::projection::ProjectedKind::Function(function) = &item.kind
    else {
        return None;
    };
    let requirements = function.execution_requirements?;
    Some(format!(
        "async Terrane task; runtime context {}; wake support {}; transfer {}",
        requirement_knowledge(requirements.runtime_context),
        requirement_knowledge(requirements.wake_support),
        requirement_knowledge(requirements.transfer)
    ))
}

fn requirement_knowledge(
    knowledge: terrane_compiler::rust_interop::projection::RequirementKnowledge,
) -> &'static str {
    match knowledge {
        terrane_compiler::rust_interop::projection::RequirementKnowledge::Required => "required",
        terrane_compiler::rust_interop::projection::RequirementKnowledge::NotRequired => {
            "not required"
        }
        terrane_compiler::rust_interop::projection::RequirementKnowledge::Unknown => "unknown",
    }
}

#[must_use]
pub fn encode_semantic_tokens(text: &str, highlights: &[Highlight]) -> Vec<SemanticToken> {
    let mut encoded = Vec::with_capacity(highlights.len());
    let mut previous_line = 0_u32;
    let mut previous_start = 0_u32;
    for highlight in highlights {
        for span in split_lines(text, highlight.span) {
            let (line, start, length) = utf16_range(text, span);
            let delta_line = line - previous_line;
            let delta_start = if delta_line == 0 {
                start - previous_start
            } else {
                start
            };
            encoded.push(SemanticToken {
                delta_line,
                delta_start,
                length,
                token_type: token_type(highlight.kind),
                token_modifiers_bitset: u32::from(highlight.declaration),
            });
            previous_line = line;
            previous_start = start;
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

fn utf16_range(text: &str, span: Span) -> (u32, u32, u32) {
    let start = utf16_position(text, span.start);
    let length = text[span.start..span.end].encode_utf16().count();
    (
        start.line,
        start.character,
        u32::try_from(length).expect("token length fits in LSP position"),
    )
}

fn utf16_position(text: &str, offset: usize) -> Position {
    let line = text[..offset].bytes().filter(|byte| *byte == b'\n').count();
    let line_start = text[..offset].rfind('\n').map_or(0, |index| index + 1);
    let character = text[line_start..offset].encode_utf16().count();
    Position::new(
        u32::try_from(line).expect("document line fits in LSP position"),
        u32::try_from(character).expect("document column fits in LSP position"),
    )
}

#[cfg(test)]
fn lsp_diagnostic(source: &SourceFile, diagnostic: &TerraneDiagnostic) -> Diagnostic {
    let range = diagnostic.primary.map_or_else(
        || Range::new(Position::new(0, 0), Position::new(0, 0)),
        |span| {
            Range::new(
                utf16_position(source.text(), span.start),
                utf16_position(source.text(), span.end),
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

type ProjectionStamp = Vec<(PathBuf, std::time::SystemTime)>;
type ProjectionDemands = BTreeSet<(String, String)>;
type CachedProjection = (
    ProjectionStamp,
    ProjectionDemands,
    terrane_compiler::rust_interop::projection::Projection,
);

static PROJECTIONS: LazyLock<Mutex<HashMap<PathBuf, CachedProjection>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn projection_stamp(paths: &[PathBuf]) -> Option<ProjectionStamp> {
    paths
        .iter()
        .map(|path| Some((path.clone(), path.metadata().ok()?.modified().ok()?)))
        .collect()
}

async fn projection_for_uri(
    uri: &Uri,
    document_text: &str,
) -> Option<terrane_compiler::rust_interop::projection::Projection> {
    let path = uri.to_file_path()?.into_owned();
    let document_text = document_text.to_owned();
    tokio::task::spawn_blocking(move || {
        let manifest = path
            .ancestors()
            .map(|directory| directory.join(terrane_compiler::MANIFEST_FILE_NAME))
            .find(|candidate| candidate.is_file())?;
        let mut package = terrane_compiler::Package::load(&manifest).ok()?;
        let canonical_path = path.canonicalize().unwrap_or_else(|_| path.clone());
        let unit = package.units.iter_mut().find(|unit| {
            unit.source
                .path()
                .canonicalize()
                .unwrap_or_else(|_| unit.source.path().to_path_buf())
                == canonical_path
        })?;
        unit.source = SourceFile::new(
            unit.source.id(),
            unit.source.path().to_path_buf(),
            document_text,
        );
        let demands = terrane_compiler::semantics::dependency_projection_demands(&package).ok()?;
        let mut stamp_paths = package.dependency_manifests.clone();
        stamp_paths.extend(
            package
                .units
                .iter()
                .map(|unit| unit.source.path().to_path_buf()),
        );
        let stamp = projection_stamp(&stamp_paths)?;
        if let Some((cached_stamp, cached_demands, projection)) = PROJECTIONS
            .lock()
            .expect("projection cache lock is not poisoned")
            .get(&manifest)
            .cloned()
            && cached_stamp == stamp
            && cached_demands == demands
        {
            return Some(projection);
        }
        let projection = terrane_compiler::rust_interop::projection::resolve(
            &package.root,
            &package.rust_dependencies,
            Some(&demands),
        )
        .ok()?;
        PROJECTIONS
            .lock()
            .expect("projection cache lock is not poisoned")
            .insert(manifest, (stamp, demands, projection.clone()));
        Some(projection)
    })
    .await
    .ok()
    .flatten()
}

fn declined_namespace(
    dependency: &terrane_compiler::rust_interop::projection::ProjectedDependency,
    rust_path: &str,
) -> String {
    terrane_compiler::rust_interop::projection::namespace_for_rust_path(dependency, rust_path)
}

fn dependency_import_namespace(prefix: &str) -> Option<&str> {
    let line = prefix.rsplit('\n').next()?.trim_start();
    let path = line.strip_prefix("from ")?.split(" import").next()?;
    path.starts_with("/deps/").then_some(path)
}

fn imported_dependency_item<'a>(
    text: &'a str,
    name: &str,
    mut is_documentation: impl FnMut(usize) -> bool,
) -> Option<(&'a str, &'a str)> {
    let mut start = 0;
    text.split_inclusive('\n').find_map(|line| {
        let trimmed = line.trim_start();
        let offset = start + line.len() - trimmed.len();
        start += line.len();
        let (path, imported) = trimmed.strip_prefix("from ")?.split_once(" import ")?;
        if !path.starts_with("/deps/") {
            return None;
        }
        imported
            .split(',')
            .map(str::trim)
            .find_map(|item| {
                let (original, local) = item.split_once(" as ").unwrap_or((item, item));
                (local == name).then_some((path, original))
            })
            .filter(|_| !is_documentation(offset))
    })
}

async fn projected_signature_help(
    uri: &Uri,
    text: &str,
    context: &terrane_compiler::tooling::CallArgumentContext,
    imported: Option<(&str, &str)>,
) -> Option<SignatureHelp> {
    use terrane_compiler::rust_interop::projection::{ProjectedKind, ProjectedType};
    let name = context.callee_name.as_str();
    let projection = projection_for_uri(uri, text).await?;
    let namespace = imported.map(|(namespace, _)| namespace);
    let projected_name = imported.map_or(name, |(_, original)| original);
    let item = projection
        .dependencies
        .iter()
        .flat_map(|dependency| &dependency.items)
        .find(|item| {
            item.name == projected_name && namespace.is_none_or(|value| item.namespace == value)
        })?;
    let parameter_information = |name: &str, ty: &ProjectedType| ParameterInformation {
        label: ParameterLabel::Simple(format!("{name} {}", signature_parameter_type(ty))),
        documentation: None,
    };
    let parameters = match &item.kind {
        ProjectedKind::ForeignType {
            fields,
            constructor,
            ..
        } if context.construction => constructor.as_ref().map_or_else(
            || {
                fields
                    .iter()
                    .map(|field| parameter_information(&field.name, &field.ty))
                    .collect::<Vec<_>>()
            },
            |constructor| {
                constructor
                    .parameters
                    .iter()
                    .map(|parameter| parameter_information(&parameter.name, &parameter.ty))
                    .collect()
            },
        ),
        ProjectedKind::Function(function) => function
            .parameters
            .iter()
            .map(|parameter| parameter_information(&parameter.name, &parameter.ty))
            .collect(),
        _ => return None,
    };
    let names = parameters
        .iter()
        .filter_map(|parameter| match &parameter.label {
            ParameterLabel::Simple(label) => label.split_once(' ').map(|(name, _)| name),
            ParameterLabel::LabelOffsets(_) => None,
        })
        .collect::<Vec<_>>();
    let active_parameter = context
        .argument_name
        .as_deref()
        .and_then(|name| names.iter().position(|candidate| *candidate == name))
        .or_else(|| {
            (!parameters.is_empty()).then_some(context.positional_index.min(parameters.len() - 1))
        })
        .map(|index| u32::try_from(index).unwrap_or(u32::MAX));
    let label = format!(
        "{name}; {}",
        parameters
            .iter()
            .filter_map(|parameter| match &parameter.label {
                ParameterLabel::Simple(label) => Some(label.as_str()),
                ParameterLabel::LabelOffsets(_) => None,
            })
            .collect::<Vec<_>>()
            .join(", ")
    );
    Some(SignatureHelp {
        signatures: vec![SignatureInformation {
            label,
            documentation: None,
            parameters: Some(parameters),
            active_parameter,
        }],
        active_signature: Some(0),
        active_parameter,
    })
}

fn signature_parameter_type(
    ty: &terrane_compiler::rust_interop::projection::ProjectedType,
) -> String {
    use terrane_compiler::rust_interop::projection::ProjectedType;
    match ty {
        ProjectedType::Generic(_) => "inferred".to_owned(),
        ProjectedType::Optional(inner) => format!("{}|none", signature_parameter_type(inner)),
        ProjectedType::Sequence { item, .. } => {
            format!("list of {}", signature_parameter_type(item))
        }
        _ => ty.terrane_name(),
    }
}

fn word_at(text: &str, offset: usize) -> Option<&str> {
    let is_name =
        |character: char| character.is_ascii_alphanumeric() || matches!(character, '_' | '-');
    let start = text[..offset]
        .char_indices()
        .rev()
        .find(|(_, character)| !is_name(*character))
        .map_or(0, |(index, character)| index + character.len_utf8());
    let end = text[offset..]
        .char_indices()
        .find(|(_, character)| !is_name(*character))
        .map_or(text.len(), |(index, _)| offset + index);
    (start < end).then_some(&text[start..end])
}

fn source_file(uri: &Uri, text: &str) -> SourceFile {
    let path = uri
        .to_file_path()
        .map_or_else(|| PathBuf::from(uri.as_str()), std::borrow::Cow::into_owned);
    SourceFile::new(0, path, text.to_owned())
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
    fn projected_async_completion_describes_execution_requirements() {
        use terrane_compiler::rust_interop::projection::{
            ProjectedExecutionRequirements, ProjectedFunction, ProjectedItem, ProjectedKind,
            ProjectedType, RequirementKnowledge,
        };

        let item = ProjectedItem {
            namespace: "/deps/witness".to_owned(),
            name: "wait".to_owned(),
            rust_path: "witness::wait".to_owned(),
            docs: None,
            kind: ProjectedKind::Function(ProjectedFunction {
                receiver_bounds: Vec::new(),
                native_owner: None,
                native_path: None,
                name: "wait".to_owned(),
                parameters: Vec::new(),
                generic_parameters: Vec::new(),
                operation_owner_generics: Vec::new(),
                rust_generic_arguments: Vec::new(),
                result: ProjectedType::None,
                destination_result: None,
                error: None,
                is_async: true,
                is_unsafe: false,
                into_future: false,
                execution_requirements: Some(ProjectedExecutionRequirements {
                    runtime_context: RequirementKnowledge::Unknown,
                    wake_support: RequirementKnowledge::Required,
                    transfer: RequirementKnowledge::Unknown,
                }),
                enum_operation: None,
                error_optional_depth: 0,
                chain_role: None,
                receiver_lifetime: None,
                receiver: None,
            }),
        };

        assert_eq!(
            projected_item_detail(&item),
            "witness::wait — async Terrane task; runtime context unknown; wake support required; transfer unknown"
        );
    }

    #[test]
    fn projected_unsafe_completion_exposes_call_contract() {
        use terrane_compiler::rust_interop::projection::{
            ProjectedFunction, ProjectedItem, ProjectedKind, ProjectedType,
        };

        let item = ProjectedItem {
            namespace: "/deps/witness".to_owned(),
            name: "unchecked".to_owned(),
            rust_path: "witness::unchecked".to_owned(),
            docs: None,
            kind: ProjectedKind::Function(ProjectedFunction {
                receiver_bounds: Vec::new(),
                native_owner: None,
                native_path: None,
                name: "unchecked".to_owned(),
                parameters: Vec::new(),
                generic_parameters: Vec::new(),
                operation_owner_generics: Vec::new(),
                rust_generic_arguments: Vec::new(),
                result: ProjectedType::None,
                destination_result: None,
                error: None,
                is_async: false,
                is_unsafe: true,
                into_future: false,
                execution_requirements: None,
                enum_operation: None,
                error_optional_depth: 0,
                chain_role: None,
                receiver_lifetime: None,
                receiver: None,
            }),
        };

        assert_eq!(
            projected_item_detail(&item),
            "witness::unchecked — unsafe contract; explicit acknowledgement required"
        );
    }

    #[test]
    fn projected_chain_completion_exposes_non_escaping_constraint() {
        use terrane_compiler::rust_interop::projection::{
            ChainRole, ProjectedFunction, ProjectedItem, ProjectedKind, ProjectedType,
        };

        let item = ProjectedItem {
            namespace: "/deps/witness".to_owned(),
            name: "builder".to_owned(),
            rust_path: "witness::builder".to_owned(),
            docs: None,
            kind: ProjectedKind::Function(ProjectedFunction {
                receiver_bounds: Vec::new(),
                native_owner: None,
                native_path: None,
                name: "builder".to_owned(),
                parameters: Vec::new(),
                generic_parameters: Vec::new(),
                operation_owner_generics: Vec::new(),
                rust_generic_arguments: Vec::new(),
                result: ProjectedType::None,
                destination_result: None,
                error: None,
                is_async: false,
                is_unsafe: false,
                into_future: false,
                execution_requirements: None,
                enum_operation: None,
                error_optional_depth: 0,
                chain_role: Some(ChainRole::Root),
                receiver_lifetime: None,
                receiver: None,
            }),
        };

        assert_eq!(
            projected_item_detail(&item),
            "witness::builder — chain-only; must terminate within one expression"
        );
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
        let child_text = format!("{disk_child}\n# unsaved editor overlay\n");
        let child_uri = format!("file://{}", child_path.display());
        let uri = child_uri.parse::<Uri>().expect("file URI");
        let (sources, manifest, _) = package_snapshot_inputs(&uri, &child_text, &HashMap::new())
            .expect("package snapshot inputs");
        assert_eq!(sources.len(), 2);
        assert_eq!(
            sources
                .iter()
                .find(|source| source.uri == child_uri)
                .map(|source| source.text.as_str()),
            Some(child_text.as_str())
        );

        let mut tooling = terrane_compiler::tooling::ToolingEngine::default();
        let snapshot = tooling
            .open_snapshot(
                sources,
                manifest,
                None,
                terrane_compiler::tooling::SnapshotOptions {
                    semantic: true,
                    ..terrane_compiler::tooling::SnapshotOptions::default()
                },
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
        let app_text = std::fs::read_to_string(&app_path).expect("application source");
        let app_uri = format!("file://{}", app_path.display());
        let uri = app_uri.parse::<Uri>().expect("file URI");
        let (sources, manifest, _) =
            package_snapshot_inputs(&uri, &app_text, &HashMap::new()).expect("package inputs");
        assert!(
            sources
                .iter()
                .any(|source| source.uri.ends_with("/library/src/library.trn"))
        );
        assert_eq!(sources.len(), 2);

        let mut tooling = terrane_compiler::tooling::ToolingEngine::default();
        tooling
            .open_snapshot(
                sources,
                manifest,
                None,
                terrane_compiler::tooling::SnapshotOptions {
                    semantic: true,
                    ..terrane_compiler::tooling::SnapshotOptions::default()
                },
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
        let overlays = HashMap::from([(value_uri.to_string(), overlay_value.to_owned())]);
        let (sources, manifest, _) =
            package_snapshot_inputs(&main_uri, main_text, &overlays).unwrap();
        let mut engine = terrane_compiler::tooling::ToolingEngine::default();
        let snapshot = engine
            .open_snapshot(
                sources,
                manifest,
                None,
                terrane_compiler::tooling::SnapshotOptions {
                    semantic: true,
                    ..Default::default()
                },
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
        let tooling = Mutex::new(terrane_compiler::tooling::ToolingEngine::default());
        let prepared = analysis::snapshot(&main_uri, main, &HashMap::new(), &tooling, true);
        assert!(
            prepared.diagnostics.is_empty(),
            "{:?}",
            prepared.diagnostics
        );
        {
            let tooling = tooling.lock().unwrap();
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
        let overlays = HashMap::from([(policy_uri.to_string(), broken)]);
        let blocked = analysis::snapshot(&main_uri, main, &overlays, &tooling, true);
        assert!(
            blocked.diagnostics.iter().any(|diagnostic| {
                diagnostic.span.is_none()
                    && diagnostic.message.contains("src/policy.trn")
                    && diagnostic.message.contains("missing-name")
            }),
            "{:?}",
            blocked.diagnostics
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
