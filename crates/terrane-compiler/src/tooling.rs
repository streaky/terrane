use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::package::{
    BuildToolchain, CapabilityProfile, ExecutorProfile, Package, PanicProfile, ReflectionProfile,
    SourceUnit,
};
use crate::syntax::{SyntaxKind, SyntaxNode, SyntaxTree};
use crate::{Diagnostic, SourceFile, Span};
use terrane_lexer::tokens::{Token, TokenKind, TriviaKind};

mod batch;
mod call_arguments;
mod calls;
mod consumer_preparation;
mod diagnostic_origins;
mod editor;
mod import_rename;
mod navigation;
mod ownership;
mod projected_interfaces;
mod query_index;
mod rename;

pub use crate::rust_interop::projection::NativeInterfaceInventory;
pub use batch::{BatchAnswer, BatchDiagnostics, BatchItem, BatchResult, MAX_BATCH_ITEMS};
pub use call_arguments::{CallArgumentContext, ParameterInlayHint};
pub use calls::{CallGroup, CallItem, ChangeImpact, ImpactedCaller, ImpactedTest};
pub use editor::{EditorPackage, EditorWorkspace};
pub use navigation::{
    AnalysisScope, AnalysisState, AnalysisStatus, ImpactOverlays, ImpactReport, TierImpact,
};
pub use ownership::{OwnershipEvidence, OwnershipExplanation};
pub use projected_interfaces::ProjectedSymbol;
use query_index::QueryIndex;
pub const SCHEMA_VERSION: &str = "1.0";
const DEFAULT_MAX_SNAPSHOTS: usize = 32;
const DEFAULT_MAX_BYTES: usize = 64 * 1024 * 1024;
const DEFAULT_PAGE_SIZE: usize = 100;
const MAX_PAGE_SIZE: usize = 1_000;

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Availability<T> {
    Known(T),
    Unresolved,
    Invalid,
    NotYetAnalyzed,
    Unsupported,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, Ord, PartialEq, PartialOrd)]
pub struct PublicSpan {
    pub start: usize,
    pub end: usize,
}

impl From<Span> for PublicSpan {
    fn from(span: Span) -> Self {
        Self {
            start: span.start,
            end: span.end,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SourceInput {
    pub uri: String,
    pub text: String,
}

/// In-process editor input. Only an intact compiler source can carry the
/// package loader's disk provenance; protocol strings are always overlays.
pub struct EditorSource {
    uri: String,
    source: SourceFile,
}

impl EditorSource {
    #[must_use]
    pub fn overlay(uri: String, text: std::sync::Arc<str>) -> Self {
        let path = uri_path(&uri).unwrap_or_else(|| PathBuf::from(&uri));
        Self {
            uri,
            source: SourceFile::from_shared(0, path, text),
        }
    }

    #[must_use]
    pub fn from_file(source: SourceFile) -> Self {
        Self {
            uri: path_uri(source.path()),
            source,
        }
    }

    #[must_use]
    pub fn uri(&self) -> &str {
        &self.uri
    }

    #[must_use]
    pub fn text(&self) -> &str {
        self.source.text()
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "independent protocol options include explicit execution permission, not lifecycle states"
)]
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SnapshotOptions {
    #[serde(default)]
    pub semantic: bool,
    #[serde(default)]
    pub allow_consumer_execution: bool,
    #[serde(default)]
    pub generated: bool,
    #[serde(default)]
    pub testing: bool,
    #[serde(default = "default_target")]
    pub target: String,
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default = "default_generated_entrypoint")]
    pub generated_entrypoint: String,
}

fn default_target() -> String {
    "host".to_owned()
}

fn default_profile() -> String {
    "development".to_owned()
}

fn default_generated_entrypoint() -> String {
    "src/main.rs".to_owned()
}

impl Default for SnapshotOptions {
    fn default() -> Self {
        Self {
            semantic: false,
            allow_consumer_execution: false,
            generated: false,
            target: default_target(),
            testing: false,
            profile: default_profile(),
            capabilities: Vec::new(),
            generated_entrypoint: default_generated_entrypoint(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct SnapshotMetadata {
    pub compiler_version: String,
    pub schema_version: String,
    pub snapshot_id: String,
    pub sources: Vec<SourceIdentity>,
    pub manifest_hash: Availability<String>,
    pub lock_hash: Availability<String>,
    pub target: String,
    pub profile: String,
    pub capabilities: Vec<String>,
    pub generated_entrypoint: String,
    pub build_id: Availability<String>,
    pub dependency_projection: Availability<DependencyProjectionIdentity>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct DependencyProjectionIdentity {
    pub cache_identity: String,
    pub content_hash: String,
    pub dependencies: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct SourceIdentity {
    pub uri: String,
    pub content_hash: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct DiagnosticProjection {
    pub severity: String,
    pub code: String,
    pub message: String,
    pub span: Option<PublicSpan>,
    pub help: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct TokenProjection {
    pub kind: String,
    pub text: String,
    pub span: PublicSpan,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct TriviaProjection {
    pub kind: String,
    pub text: String,
    pub span: PublicSpan,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum SyntaxState {
    Complete,
    Error,
    ContainsRecovery,
    Recovery,
    Unsupported,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct SyntaxChild {
    pub field: String,
    pub node: SyntaxNodeProjection,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct SyntaxNodeProjection {
    pub id: u64,
    pub kind: String,
    pub span: PublicSpan,
    pub state: SyntaxState,
    pub children: Vec<SyntaxChild>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct SyntaxProjection {
    pub source: SourceIdentity,
    pub diagnostics: Vec<DiagnosticProjection>,
    pub root: SyntaxNodeProjection,
    pub tokens: Vec<TokenProjection>,
    pub trivia: Vec<TriviaProjection>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct SemanticObject {
    pub source_uri: String,
    pub span: PublicSpan,
    pub syntax_node_id: u64,
    pub kind: String,
    pub state: SyntaxState,
    pub name: Option<String>,
    pub symbol_identity: Availability<String>,
    pub descriptor_identity: Availability<String>,
    pub value_type: Availability<String>,
    pub ownership: Availability<String>,
    pub safety: Availability<String>,
    pub effects: Availability<Vec<String>>,
    pub capabilities: Availability<Vec<String>>,
    pub declaration: Availability<Location>,
    pub declaration_metadata: Availability<crate::DeclarationMetadata>,
    pub invocation_mode: Availability<String>,
    pub members: Availability<Vec<MemberFact>>,
    pub inheritance: Availability<Vec<String>>,
    pub generic_parameters: Availability<Vec<String>>,
    pub type_arguments: Availability<Vec<String>>,
    /// Exact Rust target of a proven native bridge, at its source callee.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct CallableSignature {
    pub label: String,
    pub parameters: Vec<String>,
    pub active_parameter: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub documentation: Option<String>,
    #[serde(default)]
    pub checked: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct MemberFact {
    pub name: String,
    pub identity: String,
    pub kind: String,
    pub value_type: Availability<String>,
    pub declaration: Availability<Location>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq, Ord, PartialOrd)]
pub struct Location {
    pub uri: String,
    pub span: PublicSpan,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Selector {
    pub kind: Option<String>,
    pub child_field: Option<String>,
    pub containing: Option<PublicSpan>,
    pub text: Option<String>,
    pub token_kind: Option<String>,
    pub symbol_identity: Option<String>,
    pub descriptor_identity: Option<String>,
    #[serde(default)]
    pub include_recovery: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct QueryPage {
    pub matches: Vec<SemanticObject>,
    pub complete: bool,
    pub continuation: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct GeneratedLocation {
    pub build_id: String,
    pub path: String,
    pub span: PublicSpan,
    /// The exact rendered Rust associated with this span in this build.
    #[serde(default)]
    pub rust: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Replacement {
    pub uri: String,
    pub span: PublicSpan,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct AffectedFile {
    pub uri: String,
    pub content_hash: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct EditProposal {
    pub proposal_id: String,
    pub snapshot_id: String,
    pub affected_files: Vec<AffectedFile>,
    pub replacements: Vec<Replacement>,
    pub preview_diagnostics: Vec<DiagnosticProjection>,
    pub semantic_reanalysis: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ApplyReport {
    pub committed: Vec<String>,
    pub uncommitted: Vec<String>,
    pub recovery_files: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct FormatResult {
    pub uri: String,
    pub changed: bool,
    pub text: String,
    pub edits: Vec<Replacement>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RequestEnvelope {
    pub schema_version: String,
    pub request_id: String,
    #[serde(flatten)]
    pub request: Request,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SymbolPosition {
    pub snapshot_id: String,
    pub uri: String,
    pub offset: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "kebab-case")]
#[serde(deny_unknown_fields)]
pub enum Request {
    OpenSnapshot {
        sources: Vec<SourceInput>,
        #[serde(default)]
        manifest: Option<SourceInput>,
        #[serde(default)]
        lock: Option<SourceInput>,
        #[serde(default)]
        options: SnapshotOptions,
    },
    CloseSnapshot {
        snapshot_id: String,
    },
    AnalysisStatus {
        snapshot_id: String,
    },
    BatchQuery {
        snapshot_id: String,
        #[serde(default)]
        items: Vec<BatchItem>,
        #[serde(default)]
        diagnostics: Vec<String>,
        limit: Option<usize>,
    },
    PrepareCallHierarchy(SymbolPosition),
    IncomingCalls(SymbolPosition),
    OutgoingCalls(SymbolPosition),
    ExplainOwnership(SymbolPosition),
    ChangeImpact {
        snapshot_id: String,
        uri: String,
        offset: usize,
        include_tests: Option<bool>,
    },
    Syntax {
        snapshot_id: String,
        uri: String,
        node_id: Option<u64>,
    },
    Locate {
        snapshot_id: String,
        uri: String,
        offset: usize,
    },
    SignatureHelp {
        snapshot_id: String,
        uri: String,
        offset: usize,
    },
    Definition {
        snapshot_id: String,
        uri: String,
        offset: usize,
    },
    References {
        snapshot_id: String,
        uri: String,
        offset: usize,
    },
    Implementations {
        snapshot_id: String,
        uri: String,
        offset: usize,
    },
    Find {
        snapshot_id: String,
        selector: Selector,
        page_size: Option<usize>,
        continuation: Option<String>,
    },
    GeneratedRust {
        snapshot_id: String,
        uri: String,
        node_id: u64,
        build_id: String,
    },
    ProposeEdits {
        snapshot_id: String,
        replacements: Vec<Replacement>,
    },
    ProposeRename {
        snapshot_id: String,
        uri: String,
        offset: usize,
        new_name: String,
    },
    ApplyEdits {
        proposal_id: String,
    },
    Format {
        snapshot_id: String,
        uri: String,
    },
    Cancel {
        request_id: String,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ResponseEnvelope {
    pub compiler_version: String,
    pub schema_version: String,
    pub request_id: String,
    pub snapshot_id: Option<String>,
    pub source_uri: Option<String>,
    pub source_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ProtocolError>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ProtocolError {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub retry_fresh_query: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apply_report: Option<Box<ApplyReport>>,
}

impl ProtocolError {
    #[must_use]
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
            retry_fresh_query: false,
            apply_report: None,
        }
    }

    fn stale(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
            retry_fresh_query: true,
            apply_report: None,
        }
    }
}

#[derive(Clone, Debug)]
struct ParsedDocument {
    source: SourceFile,
    syntax: Arc<ParsedSyntax>,
    diagnostics: Vec<Diagnostic>,
}

#[derive(Debug)]
struct ParsedSyntax {
    text: Arc<str>,
    identity: SourceIdentity,
    tree: Arc<SyntaxTree>,
}

impl std::ops::Deref for ParsedDocument {
    type Target = ParsedSyntax;

    fn deref(&self) -> &Self::Target {
        &self.syntax
    }
}

impl ParsedDocument {
    fn reuse(previous: Option<&Snapshot>, uri: &str, source: &SourceFile) -> Option<Self> {
        let document = previous?.documents.get(uri)?;
        // Diagnostics may belong to the old semantic graph, not the syntax.
        (document.source.id() == source.id()
            && document.diagnostics.is_empty()
            && document.source.text() == source.text())
        .then(|| Self {
            // Reuse only syntax, not the previous request's provenance or lease.
            source: source.clone(),
            syntax: document.syntax.clone(),
            diagnostics: Vec::new(),
        })
    }

    fn parse(source: SourceFile, uri: String, generated_projection: bool) -> Self {
        let lexed = crate::lexer::lex_recovering(&source);
        let mut diagnostics = lexed.diagnostics;
        let parsed = crate::parser::parse_with_generated_projection(
            &source,
            lexed.lexed,
            generated_projection,
        );
        diagnostics.extend(parsed.diagnostics);
        if generated_projection {
            // The report itself is not an authored compilation unit.
            diagnostics.retain(|diagnostic| {
                !matches!(diagnostic.code.as_ref(), "S0005" | "S2002" | "S2017")
            });
        }
        Self {
            syntax: Arc::new(ParsedSyntax {
                text: source.shared_text(),
                identity: SourceIdentity {
                    uri,
                    content_hash: hash_text(source.text()),
                },
                tree: parsed.tree.into(),
            }),
            source,
            diagnostics,
        }
    }

    fn is_documentation(&self, offset: usize) -> bool {
        let tokens = &self.tree.lexed.tokens;
        let i = tokens.partition_point(|token| token.span.end <= offset);
        tokens.get(i).is_some_and(|token| {
            token.span.start <= offset
                && matches!(
                    token.kind,
                    TokenKind::Documentation | TokenKind::DocumentationRecovery
                )
        })
    }
}

#[derive(Clone, Debug)]
struct GeneratedSnapshot {
    build_id: String,
    files: Vec<crate::rust_ir::RenderedFile>,
}

/// Source composition is distinct from checking. A test view starts with the
/// captured package graph, not another discovery of its production roots.
struct ComposedSources {
    id: String,
    documents: BTreeMap<String, ParsedDocument>,
    package: Package,
    manifest: Option<SourceInput>,
    lock: Option<SourceInput>,
    options: SnapshotOptions,
}

#[derive(Debug)]
struct Snapshot {
    metadata: SnapshotMetadata,
    documents: BTreeMap<String, ParsedDocument>,
    package: Package,
    manifest: Option<SourceInput>,
    reference_index: QueryIndex<batch::ReferenceIndex>,
    call_graph: QueryIndex<calls::CallGraph>,
    semantic: Option<crate::SemanticPackage>,
    // Only read-only navigation may use unverified bindings. In particular,
    // they never transition analysis to Ready or enable a rename.
    recovered: Option<Box<crate::SemanticPackage>>,
    // Available even when checking the caller fails after projection succeeded.
    projection: Option<std::sync::Arc<crate::rust_interop::projection::Projection>>,
    projection_inputs: Option<String>,
    source_inputs: Option<String>,
    semantic_invalid: bool,
    analysis_blocker: Option<DiagnosticProjection>,
    generated: Option<GeneratedSnapshot>,
    allow_consumer_execution: bool,
    bytes: usize,
}

impl Snapshot {
    fn navigation_bindings(&self) -> Option<&crate::SemanticPackage> {
        self.semantic.as_ref().or(self.recovered.as_deref())
    }

    fn navigation_root<'a>(
        &self,
        document: &'a ParsedDocument,
        unit: &'a crate::SemanticUnit,
    ) -> &'a SyntaxNode {
        if self.recovered.is_some() {
            &unit.tree.root
        } else {
            &document.tree.root
        }
    }
}

#[derive(Clone, Debug)]
struct SemanticTarget {
    name: String,
    identity: String,
    declaration_span: Option<Span>,
    descriptor_identity: Option<String>,
    value_type: Option<crate::ValueType>,
    function: Option<crate::FunctionContract>,
    descriptor: Option<crate::semantics::DescriptorContract>,
}

#[derive(Clone, Debug)]
struct Continuation {
    snapshot_id: String,
    selector_hash: String,
    matches: Vec<SemanticObject>,
}

#[derive(Debug)]
pub struct ToolingEngine {
    snapshots: HashMap<String, Arc<Snapshot>>,
    snapshot_order: VecDeque<String>,
    retained_bytes: usize,
    max_snapshots: usize,
    max_bytes: usize,
    continuation_order: VecDeque<String>,
    continuations: HashMap<String, Continuation>,
    proposals: HashMap<String, EditProposal>,
    canceled: BTreeSet<String>,
    canceled_order: VecDeque<String>,
    nonce: u64,
    editor_outputs: consumer_preparation::PublishedSources,
}

impl Default for ToolingEngine {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_SNAPSHOTS, DEFAULT_MAX_BYTES)
    }
}

impl ToolingEngine {
    #[must_use]
    pub fn new(max_snapshots: usize, max_bytes: usize) -> Self {
        Self {
            snapshots: HashMap::new(),
            snapshot_order: VecDeque::new(),
            retained_bytes: 0,
            max_snapshots: max_snapshots.max(1),
            max_bytes: max_bytes.max(1),
            continuations: HashMap::new(),
            continuation_order: VecDeque::new(),
            proposals: HashMap::new(),
            canceled: BTreeSet::new(),
            canceled_order: VecDeque::new(),
            nonce: 0,
            editor_outputs: consumer_preparation::PublishedSources::new(),
        }
    }

    pub fn handle(&mut self, envelope: RequestEnvelope) -> ResponseEnvelope {
        let request_id = envelope.request_id.clone();
        if envelope.schema_version != SCHEMA_VERSION {
            return self.error_response(
                request_id,
                None,
                None,
                ProtocolError::new(
                    "unsupported-schema",
                    format!(
                        "schema `{}` is not supported; use `{SCHEMA_VERSION}`",
                        envelope.schema_version
                    ),
                ),
            );
        }
        if self.canceled.remove(&request_id) {
            self.canceled_order
                .retain(|candidate| candidate != &request_id);
            return self.error_response(
                request_id,
                None,
                None,
                ProtocolError::new("canceled", "request was canceled"),
            );
        }
        let mut context = request_context(&envelope.request);
        let opened_source = match &envelope.request {
            Request::OpenSnapshot { sources, .. } => {
                sources.first().map(|source| source.uri.clone())
            }
            _ => None,
        };
        let result = self.dispatch(envelope.request);
        match result {
            Ok(value) => {
                if context.0.is_none() {
                    context.0 = value
                        .get("snapshot_id")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_owned);
                    context.1 = opened_source;
                }
                self.success_response(request_id, context, value)
            }
            Err(error) => self.error_response(request_id, context.0, context.1, error),
        }
    }

    fn dispatch(&mut self, request: Request) -> Result<serde_json::Value, ProtocolError> {
        use navigation::project;
        match request {
            Request::OpenSnapshot {
                sources,
                manifest,
                lock,
                options,
            } => project(self.open_snapshot(sources, manifest, lock, options)),
            Request::CloseSnapshot { snapshot_id } => {
                self.close_snapshot(&snapshot_id)?;
                Ok(serde_json::json!({ "closed": true }))
            }
            Request::AnalysisStatus { snapshot_id } => project(self.analysis_status(&snapshot_id)),
            Request::BatchQuery {
                snapshot_id,
                items,
                diagnostics,
                limit,
            } => project(self.batch_query(&snapshot_id, &items, &diagnostics, limit)),
            Request::PrepareCallHierarchy(p) => {
                project(self.call_item(&p.snapshot_id, &p.uri, p.offset))
            }
            Request::IncomingCalls(p) => {
                project(self.incoming_calls(&p.snapshot_id, &p.uri, p.offset))
            }
            Request::OutgoingCalls(p) => {
                project(self.outgoing_calls(&p.snapshot_id, &p.uri, p.offset))
            }
            Request::ExplainOwnership(p) => {
                project(self.explain_ownership(&p.snapshot_id, &p.uri, p.offset))
            }
            Request::ChangeImpact {
                snapshot_id,
                uri,
                offset,
                include_tests,
            } => self.query_impact(&snapshot_id, &uri, offset, include_tests.unwrap_or(true)),
            Request::Syntax {
                snapshot_id,
                uri,
                node_id,
            } => project(self.syntax(&snapshot_id, &uri, node_id)),
            Request::Locate {
                snapshot_id,
                uri,
                offset,
            } => project(self.locate(&snapshot_id, &uri, offset)),
            Request::SignatureHelp {
                snapshot_id,
                uri,
                offset,
            } => project(self.signature_help(&snapshot_id, &uri, offset)),
            Request::Definition {
                snapshot_id,
                uri,
                offset,
            } => project(self.definition(&snapshot_id, &uri, offset)),
            Request::References {
                snapshot_id,
                uri,
                offset,
            } => project(self.references(&snapshot_id, &uri, offset)),
            Request::Implementations {
                snapshot_id,
                uri,
                offset,
            } => project(self.implementations(&snapshot_id, &uri, offset)),
            Request::Find {
                snapshot_id,
                selector,
                page_size,
                continuation,
            } => project(self.find(&snapshot_id, &selector, page_size, continuation.as_deref())),
            Request::GeneratedRust {
                snapshot_id,
                uri,
                node_id,
                build_id,
            } => project(self.generated_rust(&snapshot_id, &uri, node_id, &build_id)),
            Request::ProposeEdits {
                snapshot_id,
                replacements,
            } => project(self.propose_edits(&snapshot_id, replacements)),
            Request::ProposeRename {
                snapshot_id,
                uri,
                offset,
                new_name,
            } => project(self.propose_rename(&snapshot_id, &uri, offset, &new_name)),
            Request::ApplyEdits { proposal_id } => project(self.apply_edits(&proposal_id)),
            Request::Format { snapshot_id, uri } => project(self.format(&snapshot_id, &uri)),
            Request::Cancel { request_id } => {
                self.cancel(request_id);
                Ok(serde_json::json!({ "canceled": true }))
            }
        }
    }

    fn cancel(&mut self, request_id: String) {
        if self.canceled.insert(request_id.clone()) {
            self.canceled_order.push_back(request_id);
            if self.canceled_order.len() > 1_024
                && let Some(expired) = self.canceled_order.pop_front()
            {
                self.canceled.remove(&expired);
            }
        }
    }

    /// Opens an immutable snapshot from explicit source and analysis inputs.
    ///
    /// # Errors
    ///
    /// Returns a protocol error for empty, duplicate, or oversized inputs.
    pub fn open_snapshot(
        &mut self,
        sources: Vec<SourceInput>,
        manifest: Option<SourceInput>,
        lock: Option<SourceInput>,
        options: SnapshotOptions,
    ) -> Result<SnapshotMetadata, ProtocolError> {
        let sources = sources
            .into_iter()
            .map(|input| EditorSource::overlay(input.uri, input.text.into()))
            .collect();
        self.open_editor_snapshot(sources, manifest, lock, options)
    }

    /// Opens a snapshot with unopened package files and immutable editor overlays.
    ///
    /// # Errors
    ///
    /// Returns the same input and preparation errors as [`Self::open_snapshot`].
    pub fn open_editor_snapshot(
        &mut self,
        sources: Vec<EditorSource>,
        manifest: Option<SourceInput>,
        lock: Option<SourceInput>,
        options: SnapshotOptions,
    ) -> Result<SnapshotMetadata, ProtocolError> {
        self.open_editor_snapshot_with_progress(sources, manifest, lock, options, |_| {})
    }

    /// Reports the active phase on the preparation worker, without waiting for the engine lock.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::open_editor_snapshot`].
    pub fn open_editor_snapshot_with_progress(
        &mut self,
        mut sources: Vec<EditorSource>,
        manifest: Option<SourceInput>,
        lock: Option<SourceInput>,
        options: SnapshotOptions,
        mut progress: impl FnMut(&'static str),
    ) -> Result<SnapshotMetadata, ProtocolError> {
        let _shared = crate::shared_cache::preparation_scope();
        if options.target != "host" {
            return Err(ProtocolError::new(
                "unsupported-target",
                "source intelligence currently supports only the host target",
            ));
        }
        if let Some(lock) = &lock {
            validate_lock(lock)?;
        }
        if sources.is_empty() {
            return Err(ProtocolError::new(
                "invalid-request",
                "a snapshot requires at least one source",
            ));
        }
        sources.sort_by(|left, right| left.uri.cmp(&right.uri));
        if sources.windows(2).any(|pair| pair[0].uri == pair[1].uri) {
            return Err(ProtocolError::new(
                "invalid-request",
                "snapshot source URIs must be unique",
            ));
        }
        let snapshot_id = snapshot_hash(&sources, manifest.as_ref(), lock.as_ref(), &options);
        if manifest.is_none()
            && let Some(snapshot) = self.snapshots.get(&snapshot_id)
        {
            return Ok(snapshot.metadata.clone());
        }
        let previous = self
            .snapshot_order
            .iter()
            .rev()
            .filter_map(|id| self.snapshots.get(id))
            .find(|snapshot| snapshot.documents.contains_key(&sources[0].uri))
            .cloned();
        progress("parsing");
        let work = sources.iter().map(|input| input.source.text().len()).sum();
        let parsed = crate::semantics::parallel::map_ordered(
            sources.into_iter().enumerate(),
            work,
            |(index, input)| {
                let file_id = u32::try_from(index).map_err(|_| {
                    ProtocolError::new("snapshot-too-large", "too many source files")
                })?;
                let source = input.source.with_id(file_id);
                let generated_projection = source
                    .path()
                    .ends_with(crate::rust_interop::projection::GENERATED_PROJECTION_FILE)
                    && uri_path(&input.uri).is_some()
                    && source
                        .text()
                        .starts_with("# Generated by Terrane. Do not edit.\n")
                    && crate::rust_interop::projection::generated_projection_units(source.text())
                        .is_ok();
                let document = ParsedDocument::reuse(previous.as_deref(), &input.uri, &source)
                    .unwrap_or_else(|| {
                        ParsedDocument::parse(source, input.uri.clone(), generated_projection)
                    });
                Ok::<_, ProtocolError>((input.uri, document, generated_projection))
            },
        );
        let mut documents = BTreeMap::new();
        let mut units = Vec::with_capacity(parsed.len());
        for entry in parsed {
            let (uri, document, generated_projection) = entry?;
            let file_id = document.source.id();
            if !generated_projection {
                units.push(SourceUnit {
                    relative_path: PathBuf::from(format!("snapshot/{file_id}.trn")),
                    source: document.source.clone(),
                    expected_namespace: None,
                    prelude: true,
                    role: crate::SourceRole::Production,
                });
            }
            documents.insert(uri, document);
        }
        let mut authored_package =
            snapshot_package(snapshot_id.clone(), units, &options, manifest.as_ref())?;
        if manifest.is_some() {
            // Only composition can add dependencies or reassign file IDs. A
            // standalone URI may have no filesystem spelling at all.
            consumer_preparation::synchronize_documents(
                &mut authored_package.units,
                &mut documents,
                previous.as_deref(),
            );
        }
        self.check_composed(
            ComposedSources {
                id: snapshot_id,
                documents,
                package: authored_package,
                manifest,
                lock,
                options,
            },
            previous.as_deref(),
            progress,
        )
    }

    #[expect(
        clippy::too_many_lines,
        reason = "keep consumer expansion, projection recovery, analysis and retention ordered"
    )]
    fn check_composed(
        &mut self,
        inputs: ComposedSources,
        previous: Option<&Snapshot>,
        mut progress: impl FnMut(&'static str),
    ) -> Result<SnapshotMetadata, ProtocolError> {
        let ComposedSources {
            id: mut snapshot_id,
            mut documents,
            package: authored_package,
            manifest,
            lock,
            options,
        } = inputs;
        let _references = manifest
            .as_ref()
            .map(|_| crate::shared_cache::track_project(&authored_package.root));
        let analyze_authored =
            options.semantic && (!authored_package.units.is_empty() || manifest.is_some());
        let mut syntax_invalid = documents
            .values()
            .any(|doc| doc.diagnostics.iter().any(is_error));
        let mut analysis_blocker = None;
        let mut preparation_failed = false;
        let expanded = if analyze_authored && !syntax_invalid {
            if !authored_package.consumer_configs.is_empty() {
                progress("preparing-consumers");
            }
            match consumer_preparation::prepare(
                &authored_package,
                options.allow_consumer_execution,
                Some(&mut self.editor_outputs),
            ) {
                Ok(package) => package,
                Err(failure) => {
                    analysis_blocker = consumer_preparation::record_failure(
                        &mut documents,
                        &authored_package,
                        failure,
                    );
                    preparation_failed = true;
                    None
                }
            }
        } else {
            None
        };
        let package = expanded.as_ref().unwrap_or(&authored_package);
        // Expansion only appends generated units; authored IDs and overlay URIs
        // have already been reconciled with package composition.
        for unit in &package.units[authored_package.units.len()..] {
            consumer_preparation::insert_document(&mut documents, &unit.source, previous);
        }
        if !preparation_failed
            && let Some((origin, diagnostic)) = documents.values().find_map(|document| {
                document
                    .diagnostics
                    .iter()
                    .find(|diagnostic| is_error(diagnostic))
                    .map(|diagnostic| (document.source.path(), diagnostic))
            })
        {
            syntax_invalid = true;
            analysis_blocker = Some(project_analysis_blocker(&package.root, origin, diagnostic));
        }
        let recovering = syntax_invalid || preparation_failed;
        let native = analyze_authored && !package.rust_dependencies.is_empty();
        let mut projection_inputs = None;
        let mut source_inputs = None;
        progress("checking-inputs");
        if manifest.is_some() {
            snapshot_id = consumer_preparation::snapshot_identity(&snapshot_id, &documents)?;
            if native
                && self.snapshots.values().any(|previous| {
                    previous.projection.is_some()
                        && previous.projection_inputs.is_some()
                        && (previous.source_inputs.as_ref() == Some(&snapshot_id)
                            || (recovering && previous.package.root == package.root))
                })
            {
                projection_inputs = projected_interfaces::current_inputs(package);
            }
            if native {
                source_inputs = Some(snapshot_id.clone());
            }
            let retained_id = match &projection_inputs {
                Some(inputs) => Some(hash_json(&(&snapshot_id, inputs))?),
                None if !native => Some(snapshot_id.clone()),
                None => None,
            };
            if let Some(snapshot) = retained_id.as_ref().and_then(|id| self.snapshots.get(id)) {
                return Ok(snapshot.metadata.clone());
            }
        }
        let mut recovery = crate::semantics::AnalysisRecovery::default();
        let mut observed_inputs = None;
        let (semantic, semantic_invalid) = if analyze_authored && !recovering {
            progress("analyzing");
            let mut observe = |local: &str| {
                observed_inputs = projected_interfaces::projection_inputs(package, local);
            };
            // Only intact, pre-normalization trees are valid compiler inputs.
            // Retain the lossless editor tree when a semantic rewrite detaches.
            let syntax = documents
                .values()
                .filter(|document| document.diagnostics.is_empty())
                .map(|document| (document.source.id(), (&document.source, &document.tree)))
                .collect();
            match crate::semantics::analyze_with_recovery(
                package,
                native.then_some(&mut observe as &mut dyn FnMut(&str)),
                Some(&mut recovery),
                crate::semantics::ProjectionReport::Skip,
                Some(&syntax),
            ) {
                Ok(semantic) => (Some(semantic), false),
                Err(failure) => {
                    analysis_blocker = consumer_preparation::record_failure(
                        &mut documents,
                        package,
                        crate::CompilationFailure::new(failure.source, failure.diagnostics),
                    );
                    (None, true)
                }
            }
        } else {
            (None, analyze_authored && recovering)
        };
        let mut projection = recovery.projection;
        if native {
            if recovering {
                // Broken sources must not start dependency resolution or publish build artifacts.
                projection = projection_inputs.as_ref().and_then(|inputs| {
                    self.snapshot_order.iter().rev().find_map(|id| {
                        let previous = self.snapshots.get(id)?;
                        (previous.projection_inputs.as_ref() == Some(inputs))
                            .then(|| previous.projection.clone())
                            .flatten()
                    })
                });
            } else {
                projection_inputs = observed_inputs;
            }
            snapshot_id = if let Some(inputs) = &projection_inputs {
                hash_json(&(&snapshot_id, inputs))?
            } else {
                hash_json(&(&snapshot_id, &analysis_blocker))?
            };
            if let Some(snapshot) = self.snapshots.get(&snapshot_id) {
                return Ok(snapshot.metadata.clone());
            }
        }
        let mut recovered = recovery.bindings;
        // Missing consumer output can shadow an authored name. This depends
        // on whether preparation completed, not which diagnostic won.
        let consumers_ready = authored_package.consumer_configs.is_empty() || expanded.is_some();
        if semantic_invalid && recovered.is_none() && consumers_ready {
            let by_file: BTreeMap<_, _> = documents
                .values()
                .map(|document| (document.source.id(), document))
                .collect();
            recovered = crate::semantics::recover_source_bindings(
                package,
                projection.as_ref(),
                |id| Some(Arc::clone(&by_file.get(&id)?.tree)),
                |node| {
                    !syntax_invalid
                        || syntax_state(node, &by_file[&node.span.file].diagnostics)
                            == SyntaxState::Complete
                },
            );
        }
        let generated = if options.generated {
            semantic.as_ref().and_then(|semantic| {
                crate::compiler::compile_analyzed_package(
                    package,
                    semantic,
                    crate::CompilerOptions::default(),
                )
                .ok()
                .and_then(|compilation| {
                    compilation
                        .rust_files_for(Path::new(&options.generated_entrypoint))
                        .ok()
                        .map(|files| {
                            let build_id = build_hash(&snapshot_id, &files);
                            GeneratedSnapshot { build_id, files }
                        })
                })
            })
        } else {
            None
        };
        let bytes = documents
            .values()
            .map(|document| document.source.text().len())
            .sum();
        let metadata = SnapshotMetadata {
            compiler_version: crate::VERSION.to_owned(),
            schema_version: SCHEMA_VERSION.to_owned(),
            snapshot_id: snapshot_id.clone(),
            sources: documents
                .values()
                .map(|document| document.identity.clone())
                .collect(),
            manifest_hash: manifest.as_ref().map_or(Availability::Unresolved, |input| {
                Availability::Known(hash_text(&input.text))
            }),
            lock_hash: lock.map_or(Availability::Unresolved, |input| {
                Availability::Known(hash_text(&input.text))
            }),
            target: options.target,
            profile: package.profile.name.clone(),
            capabilities: package
                .profile
                .capabilities
                .clone()
                .map_or_else(Vec::new, |capabilities| capabilities.into_iter().collect()),
            generated_entrypoint: options.generated_entrypoint.clone(),
            build_id: generated.as_ref().map_or_else(
                || {
                    if options.generated {
                        Availability::Invalid
                    } else {
                        Availability::NotYetAnalyzed
                    }
                },
                |generated| Availability::Known(generated.build_id.clone()),
            ),
            dependency_projection: projection.as_ref().map_or_else(
                || {
                    if semantic_invalid {
                        Availability::Invalid
                    } else {
                        Availability::NotYetAnalyzed
                    }
                },
                |projection| {
                    Availability::Known(DependencyProjectionIdentity {
                        cache_identity: projection.cache_identity.clone(),
                        content_hash: projection.content_hash.clone(),
                        dependencies: projection
                            .dependencies
                            .iter()
                            .map(|dependency| {
                                format!(
                                    "{}@{} ({})",
                                    dependency.name, dependency.version, dependency.package
                                )
                            })
                            .collect(),
                    })
                },
            ),
        };
        self.retained_bytes += bytes;
        self.snapshot_order.push_back(snapshot_id.clone());
        self.snapshots.insert(
            snapshot_id,
            Arc::new(Snapshot {
                metadata: metadata.clone(),
                documents,
                package: authored_package,
                manifest,
                reference_index: QueryIndex::default(),
                call_graph: QueryIndex::default(),
                semantic,
                recovered,
                projection,
                projection_inputs,
                source_inputs,
                semantic_invalid,
                analysis_blocker,
                generated,
                allow_consumer_execution: options.allow_consumer_execution,
                bytes,
            }),
        );
        self.evict();
        Ok(metadata)
    }

    /// Returns immutable metadata for a retained snapshot.
    ///
    /// # Errors
    ///
    /// Returns a stale-snapshot error when the snapshot is no longer retained.
    pub fn metadata(&self, snapshot_id: &str) -> Result<SnapshotMetadata, ProtocolError> {
        Ok(self.snapshot(snapshot_id)?.metadata.clone())
    }

    /// Pins a single immutable snapshot for concurrent read-only queries. Source
    /// bytes, semantic facts and lazy indexes are shared, not cloned. Mutating
    /// editor operations and generated-output lifetime stay with the owner.
    ///
    /// # Errors
    /// Returns an expiry error when the owner already retired this snapshot.
    pub fn query_view(&self, snapshot_id: &str) -> Result<Arc<Self>, ProtocolError> {
        let snapshot = self
            .snapshots
            .get(snapshot_id)
            .ok_or_else(expired_snapshot)?;
        let mut view = Self::new(1, usize::MAX);
        view.snapshots
            .insert(snapshot_id.to_owned(), Arc::clone(snapshot));
        view.snapshot_order.push_back(snapshot_id.to_owned());
        view.retained_bytes = snapshot.bytes;
        Ok(Arc::new(view))
    }

    /// Public native declarations and omissions retained independently of caller checking.
    /// A query never resolves or probes a dependency graph.
    #[must_use]
    pub fn native_interface_inventory(
        &self,
        snapshot_id: &str,
    ) -> Option<&NativeInterfaceInventory> {
        Some(
            &self
                .snapshots
                .get(snapshot_id)?
                .projection
                .as_ref()?
                .interface_inventory,
        )
    }

    /// Find the immutable package snapshot owning an inspectable generated source.
    /// Opening that file must retain the authored graph rather than analyze it as
    /// an unrelated implicit single-file program.
    #[must_use]
    pub fn generated_source_snapshot(&self, uri: &str, text: &str) -> Option<SnapshotMetadata> {
        let path = uri_path(uri)?;
        let canonical = canonical_path(&path);
        if !self.editor_outputs.owns(&canonical) {
            return None;
        }
        let generated_uri = path_uri(&canonical);
        self.snapshot_order.iter().rev().find_map(|id| {
            let snapshot = self.snapshots.get(id)?;
            let document = snapshot.documents.get(&generated_uri)?;
            (document.source.text() == text).then(|| snapshot.metadata.clone())
        })
    }

    /// Closes a snapshot and invalidates its continuations.
    ///
    /// # Errors
    ///
    /// Returns an expiry error when the snapshot is no longer retained.
    pub fn close_snapshot(&mut self, snapshot_id: &str) -> Result<(), ProtocolError> {
        let Some(snapshot) = self.snapshots.remove(snapshot_id) else {
            return Err(expired_snapshot());
        };
        self.retained_bytes = self.retained_bytes.saturating_sub(snapshot.bytes);
        self.snapshot_order
            .retain(|candidate| candidate != snapshot_id);
        self.continuations
            .retain(|_, continuation| continuation.snapshot_id != snapshot_id);
        self.continuation_order
            .retain(|token| self.continuations.contains_key(token));
        self.proposals
            .retain(|_, proposal| proposal.snapshot_id != snapshot_id);
        self.collect_editor_outputs();
        Ok(())
    }

    /// Reports why analysis of a source is unavailable, even when the blocking
    /// error originates elsewhere.
    ///
    /// # Errors
    ///
    /// Returns a protocol error for stale snapshots or unknown sources.
    pub fn editor_diagnostics(
        &self,
        snapshot_id: &str,
        uri: &str,
    ) -> Result<Vec<DiagnosticProjection>, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        Ok(batch::diagnostics_for(snapshot, document).collect())
    }

    /// # Errors
    ///
    /// Returns an expiry, source, or node error for an invalid lookup.
    pub fn syntax(
        &self,
        snapshot_id: &str,
        uri: &str,
        node_id: Option<u64>,
    ) -> Result<SyntaxProjection, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        let mut next_id = 0;
        let projected = project_tree(&document.tree.root, &document.diagnostics, &mut next_id);
        let root = node_id
            .map_or_else(
                || Some(projected.clone()),
                |wanted| find_projected_node(&projected, wanted).cloned(),
            )
            .ok_or_else(|| ProtocolError::new("unknown-node", "syntax node does not exist"))?;
        Ok(SyntaxProjection {
            source: document.identity.clone(),
            diagnostics: document
                .diagnostics
                .iter()
                .map(project_diagnostic)
                .collect(),
            root,
            tokens: document
                .tree
                .lexed
                .tokens
                .iter()
                .map(|token| TokenProjection {
                    kind: format!("{:?}", token.kind),
                    text: token.text.clone(),
                    span: token.span.into(),
                })
                .collect(),
            trivia: document
                .tree
                .lexed
                .trivia
                .iter()
                .map(|trivia| TriviaProjection {
                    kind: format!("{:?}", trivia.kind),
                    text: trivia.text.clone(),
                    span: trivia.span.into(),
                })
                .collect(),
        })
    }

    /// Whether a byte offset is inside a raw documentation directive.
    ///
    /// # Errors
    ///
    /// Returns a protocol error for stale snapshots or unknown sources.
    pub fn is_documentation(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<bool, ProtocolError> {
        Ok(self
            .snapshot(snapshot_id)?
            .document(uri)?
            .is_documentation(offset))
    }

    /// # Errors
    ///
    /// Returns a protocol error for stale snapshots, unknown sources, or invalid UTF-8 offsets.
    pub fn locate(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Option<SemanticObject>, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        if offset > document.source.text().len() || !document.source.text().is_char_boundary(offset)
        {
            return Err(ProtocolError::new(
                "invalid-position",
                "position must be a UTF-8 byte boundary within the source",
            ));
        }
        let Some((node, id, _)) = smallest_node_at(&document.tree.root, offset, 0) else {
            return Ok(None);
        };
        let mut object = semantic_object(snapshot, document, node, id, None);
        object.native_target = snapshot.semantic.as_ref().and_then(|semantic| {
            let unit = semantic
                .units
                .iter()
                .find(|unit| unit.source.id() == node.span.file)?;
            native_target_at(unit, node.span).map(str::to_owned)
        });
        Ok(Some(object))
    }

    /// Returns the checked signature or the best unambiguous declaration in a partial source.
    ///
    /// # Errors
    ///
    /// Returns a protocol error for stale snapshots, unknown sources, or invalid positions.
    pub fn signature_help(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Option<CallableSignature>, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        projected_interfaces::validate_position(document, offset)?;
        if document.is_documentation(offset) {
            return Ok(None);
        }
        Ok(call_arguments::signature_help(snapshot, document, offset))
    }

    /// # Errors
    ///
    /// Returns a protocol error for stale snapshots or unknown sources.
    pub fn definition(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Availability<Location>, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        Ok(target_at(snapshot, document, offset).map_or_else(
            || semantic_fact_unavailable(snapshot),
            |target| {
                declaration_location(snapshot, &target)
                    .map_or(Availability::Unresolved, Availability::Known)
            },
        ))
    }

    /// # Errors
    ///
    /// Returns a protocol error for stale snapshots or unknown sources.
    pub fn references(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Availability<Vec<Location>>, ProtocolError> {
        self.reference_locations(snapshot_id, uri, offset, true, || false)
    }

    /// Returns concrete implementations or descendants of the semantic target.
    ///
    /// # Errors
    ///
    /// Returns a protocol error for stale snapshots or unknown sources.
    pub fn implementations(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Availability<Vec<Location>>, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        let Some(target) = target_at(snapshot, document, offset) else {
            return Ok(semantic_fact_unavailable(snapshot));
        };
        let Some(semantic) = snapshot.navigation_bindings() else {
            return Ok(semantic_fact_unavailable(snapshot));
        };
        let owner = target
            .function
            .as_ref()
            .and_then(|function| function.owner_identity.as_ref())
            .map(crate::semantics::ObjectIdentity::qualified)
            .or_else(|| {
                target
                    .descriptor
                    .as_ref()
                    .map(|descriptor| descriptor.identity.qualified())
            });
        let Some(owner) = owner else {
            return Ok(Availability::Known(Vec::new()));
        };
        let mut locations = Vec::new();
        if let Some(function) = &target.function {
            let interface_method = function.owner_identity.as_ref().is_some_and(|identity| {
                all_descriptors(semantic).any(|descriptor| {
                    descriptor.kind == crate::semantics::ObjectKind::Interface
                        && descriptor.identity == *identity
                })
            });
            // Only concrete targets expand through their implemented contracts.
            // An interface declaration denotes that interface, not its ancestors.
            let contracts = if interface_method {
                BTreeSet::new()
            } else {
                method_interfaces(semantic, function, &owner)
            };
            for descriptor in all_descriptors(semantic).filter(|descriptor| {
                descriptor.kind != crate::semantics::ObjectKind::Interface
                    && (descriptor.identity.qualified() != owner || !contracts.is_empty())
            }) {
                let lineage = descriptor_lineage(semantic, descriptor);
                if (lineage.contains(&owner) || contracts.iter().any(|item| lineage.contains(item)))
                    && let Some(candidate) = crate::semantics::method_contract_with_safety(
                        semantic,
                        &descriptor.identity,
                        &function.name,
                        function.is_static,
                        function.is_unsafe,
                    )
                    && candidate.owner_identity.as_ref().is_some_and(|identity| {
                        all_descriptors(semantic).any(|owner| {
                            owner.identity == *identity
                                && owner.kind != crate::semantics::ObjectKind::Interface
                        })
                    })
                    && (interface_method
                        || candidate.span != function.span
                        || !contracts.is_empty())
                    && let Some(location) =
                        declaration_location(snapshot, &function_target(semantic, candidate))
                {
                    locations.push(location);
                }
            }
        } else {
            for descriptor in all_descriptors(semantic).filter(|descriptor| {
                descriptor.identity.qualified() != owner
                    && descriptor_lineage(semantic, descriptor).contains(&owner)
            }) {
                if let Some(location) =
                    declaration_location(snapshot, &descriptor_target(descriptor))
                {
                    locations.push(location);
                }
            }
        }
        locations.sort();
        locations.dedup();
        if snapshot.semantic_invalid && locations.is_empty() {
            return Ok(Availability::Invalid);
        }
        Ok(Availability::Known(locations))
    }

    /// # Errors
    ///
    /// Returns a protocol error for stale snapshots, selectors, or continuations.
    pub fn find(
        &mut self,
        snapshot_id: &str,
        selector: &Selector,
        page_size: Option<usize>,
        continuation_token: Option<&str>,
    ) -> Result<QueryPage, ProtocolError> {
        let selector_hash = hash_json(selector)?;
        let mut matches = if let Some(token) = continuation_token {
            let continuation = self.continuations.remove(token).ok_or_else(|| {
                ProtocolError::stale("expired-continuation", "continuation has expired")
            })?;
            self.continuation_order
                .retain(|candidate| candidate != token);
            if continuation.snapshot_id != snapshot_id
                || continuation.selector_hash != selector_hash
            {
                return Err(ProtocolError::stale(
                    "stale-continuation",
                    "continuation belongs to a different snapshot or query",
                ));
            }
            continuation.matches
        } else {
            let snapshot = self.snapshot(snapshot_id)?;
            let mut matches = Vec::new();
            for (uri, document) in &snapshot.documents {
                walk_nodes(&document.tree.root, None, &mut |node, field, id| {
                    if selector_matches(snapshot, document, node, field, selector) {
                        matches.push(semantic_object(snapshot, document, node, id, Some(uri)));
                    }
                });
            }
            matches.sort_by(|left, right| {
                left.source_uri
                    .cmp(&right.source_uri)
                    .then(left.span.start.cmp(&right.span.start))
                    .then(left.span.end.cmp(&right.span.end))
            });
            matches
        };
        let page_size = page_size
            .unwrap_or(DEFAULT_PAGE_SIZE)
            .clamp(1, MAX_PAGE_SIZE);
        let remaining = (matches.len() > page_size).then(|| matches.split_off(page_size));
        let complete = remaining.is_none();
        let continuation = remaining.map(|matches| {
            self.nonce = self.nonce.wrapping_add(1);
            let token = hash_text(&format!(
                "{snapshot_id}:{selector_hash}:{}:{}",
                matches.len(),
                self.nonce
            ));
            self.continuations.insert(
                token.clone(),
                Continuation {
                    snapshot_id: snapshot_id.to_owned(),
                    selector_hash,
                    matches,
                },
            );
            self.continuation_order.push_back(token.clone());
            if self.continuation_order.len() > 128
                && let Some(expired) = self.continuation_order.pop_front()
            {
                self.continuations.remove(&expired);
            }
            token
        });
        Ok(QueryPage {
            matches,
            complete,
            continuation,
        })
    }

    /// # Errors
    ///
    /// Returns a protocol error for stale snapshots, unknown nodes, or mismatched builds.
    pub fn generated_rust(
        &self,
        snapshot_id: &str,
        uri: &str,
        node_id: u64,
        build_id: &str,
    ) -> Result<Availability<Vec<GeneratedLocation>>, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        let Some(generated) = &snapshot.generated else {
            return Ok(Availability::NotYetAnalyzed);
        };
        if generated.build_id != build_id {
            return Err(ProtocolError::new(
                "mismatched-build",
                "generated Rust belongs to a different build",
            ));
        }
        let mut current = 0;
        let Some(node) = node_by_id(&document.tree.root, node_id, &mut current) else {
            return Err(ProtocolError::new(
                "unknown-node",
                "syntax node does not exist",
            ));
        };
        let mut locations = Vec::new();
        for file in &generated.files {
            for association in &file.associations {
                if association.source.file == document.source.id()
                    && spans_overlap(association.source, node.span)
                {
                    locations.push(GeneratedLocation {
                        build_id: generated.build_id.clone(),
                        path: file.path.clone(),
                        span: PublicSpan {
                            start: association.generated_start,
                            end: association.generated_end,
                        },
                        rust: file.contents[association.generated_start..association.generated_end]
                            .to_owned(),
                    });
                }
            }
        }
        Ok(Availability::Known(locations))
    }

    /// # Errors
    ///
    /// Returns a protocol error when edit spans or candidate source are invalid.
    pub fn propose_edits(
        &mut self,
        snapshot_id: &str,
        mut replacements: Vec<Replacement>,
    ) -> Result<EditProposal, ProtocolError> {
        let (diagnostics, semantic_reanalysis, affected_files) = {
            let snapshot = self.snapshot(snapshot_id)?;
            let (diagnostics, semantic_reanalysis) =
                candidate_sources(snapshot, &mut replacements)?;
            let affected_files = replacements
                .iter()
                .map(|replacement| replacement.uri.as_str())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(|uri| {
                    snapshot.documents.get(uri).map_or_else(
                        || {
                            Err(ProtocolError::new(
                                "unknown-source",
                                "replacement source left the snapshot",
                            ))
                        },
                        |document| {
                            Ok(AffectedFile {
                                uri: uri.to_owned(),
                                content_hash: document.identity.content_hash.clone(),
                            })
                        },
                    )
                })
                .collect::<Result<Vec<_>, ProtocolError>>()?;
            (diagnostics, semantic_reanalysis, affected_files)
        };
        self.nonce = self.nonce.wrapping_add(1);
        let proposal_id = hash_text(&format!(
            "{snapshot_id}:{}:{}",
            hash_json(&replacements)?,
            self.nonce
        ));
        let proposal = EditProposal {
            proposal_id: proposal_id.clone(),
            snapshot_id: snapshot_id.to_owned(),
            affected_files,
            replacements,
            preview_diagnostics: diagnostics,
            semantic_reanalysis,
        };
        self.proposals.insert(proposal_id, proposal.clone());
        Ok(proposal)
    }

    /// # Errors
    ///
    /// Returns a protocol error when the symbol, new name, or semantic rewrite is invalid.
    pub fn propose_rename(
        &mut self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
        new_name: &str,
    ) -> Result<EditProposal, ProtocolError> {
        if !valid_identifier(new_name) || crate::syntax::is_reserved_declaration_name(new_name) {
            return Err(ProtocolError::new(
                "invalid-name",
                "rename target must be a Terrane identifier",
            ));
        }
        let snapshot = self.snapshot(snapshot_id)?;
        if snapshot.semantic.is_none() {
            return Err(ProtocolError::new(
                "semantic-unavailable",
                "rename requires a complete semantic snapshot",
            ));
        }
        if let Some(replacements) =
            import_rename::propose(snapshot, snapshot.document(uri)?, offset, new_name)?
        {
            let proposal = self.propose_edits(snapshot_id, replacements)?;
            return self.validate_rename_proposal(proposal);
        }
        let document = snapshot.document(uri)?;
        let Some(target) = target_at(snapshot, document, offset) else {
            return Err(ProtocolError::new(
                "unresolved-symbol",
                "position does not resolve to a semantic symbol",
            ));
        };
        let replacements = rename::replacements(snapshot, &target, new_name)?;
        let proposal = self.propose_edits(snapshot_id, replacements)?;
        self.validate_rename_proposal(proposal)
    }

    fn validate_rename_proposal(
        &mut self,
        proposal: EditProposal,
    ) -> Result<EditProposal, ProtocolError> {
        if !proposal.semantic_reanalysis || !proposal.preview_diagnostics.is_empty() {
            let message = proposal.preview_diagnostics.first().map_or_else(
                || "rename candidate does not preserve valid package semantics".to_owned(),
                |diagnostic| {
                    format!(
                        "rename candidate does not preserve valid package semantics; first diagnostic {}: {}",
                        diagnostic.code, diagnostic.message
                    )
                },
            );
            self.proposals.remove(&proposal.proposal_id);
            return Err(ProtocolError::new("invalid-rename", message));
        }
        Ok(proposal)
    }

    /// # Errors
    ///
    /// Returns a protocol error when preflight or a filesystem replacement fails.
    pub fn apply_edits(&mut self, proposal_id: &str) -> Result<ApplyReport, ProtocolError> {
        let proposal = self.proposals.get(proposal_id).cloned().ok_or_else(|| {
            ProtocolError::new("unknown-proposal", "edit proposal does not exist")
        })?;
        validate_applicable_proposal(&proposal)?;
        let snapshot = self.snapshot(&proposal.snapshot_id)?;
        let mut new_contents = BTreeMap::new();
        let mut paths = BTreeMap::new();
        for affected in &proposal.affected_files {
            let path = uri_path(&affected.uri).ok_or_else(|| {
                ProtocolError::new("read-only-source", "disk apply requires a file URI")
            })?;
            let current = fs::read_to_string(&path).map_err(|error| {
                ProtocolError::new(
                    "apply-io",
                    format!("cannot read {}: {error}", path.display()),
                )
            })?;
            if hash_text(&current) != affected.content_hash {
                return Err(ProtocolError::new(
                    "stale-write",
                    format!("{} changed after the snapshot was opened", path.display()),
                ));
            }
            let replacements = proposal
                .replacements
                .iter()
                .filter(|replacement| replacement.uri == affected.uri)
                .cloned()
                .collect::<Vec<_>>();
            let updated = apply_replacements(&current, &replacements)?;
            new_contents.insert(affected.uri.clone(), updated);
            paths.insert(affected.uri.clone(), path);
        }
        let _ = snapshot;
        let mut temporary = BTreeMap::new();
        for (uri, contents) in &new_contents {
            let path = &paths[uri];
            let parent = path.parent().unwrap_or_else(|| Path::new("."));
            let file_name = path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| ProtocolError::new("apply-io", "file name must be valid UTF-8"))?;
            let temp_path = parent.join(format!(".{file_name}.terrane-{proposal_id}.tmp"));
            let mut file = fs::File::create(&temp_path).map_err(|error| {
                ProtocolError::new(
                    "apply-io",
                    format!("cannot create {}: {error}", temp_path.display()),
                )
            })?;
            file.write_all(contents.as_bytes()).map_err(|error| {
                ProtocolError::new(
                    "apply-io",
                    format!("cannot write {}: {error}", temp_path.display()),
                )
            })?;
            file.sync_all().map_err(|error| {
                ProtocolError::new(
                    "apply-io",
                    format!("cannot sync {}: {error}", temp_path.display()),
                )
            })?;
            temporary.insert(uri.clone(), temp_path);
        }
        let mut report = ApplyReport {
            committed: Vec::new(),
            uncommitted: Vec::new(),
            recovery_files: Vec::new(),
        };
        for affected in &proposal.affected_files {
            let uri = &affected.uri;
            let path = &paths[uri];
            let temp_path = &temporary[uri];
            if let Err(error) = fs::rename(temp_path, path) {
                report.uncommitted.extend(
                    proposal
                        .affected_files
                        .iter()
                        .map(|file| file.uri.clone())
                        .filter(|candidate| !report.committed.contains(candidate)),
                );
                report.recovery_files.extend(
                    temporary
                        .iter()
                        .filter(|(candidate, _)| !report.committed.contains(candidate))
                        .map(|(_, path)| path.display().to_string()),
                );
                return Err(ProtocolError {
                    code: "partial-apply".to_owned(),
                    message: format!("failed to replace {}: {error}", path.display()),
                    retry_fresh_query: false,
                    apply_report: Some(Box::new(report)),
                });
            }
            report.committed.push(uri.clone());
        }
        self.proposals.remove(proposal_id);
        Ok(report)
    }

    /// # Errors
    ///
    /// Returns a protocol error for stale snapshots or unknown sources.
    pub fn format(&self, snapshot_id: &str, uri: &str) -> Result<FormatResult, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        let formatted = format_source(document);
        let changed = formatted != document.source.text();
        let edits = changed
            .then(|| Replacement {
                uri: uri.to_owned(),
                span: PublicSpan {
                    start: 0,
                    end: document.source.text().len(),
                },
                text: formatted.clone(),
            })
            .into_iter()
            .collect();
        Ok(FormatResult {
            uri: uri.to_owned(),
            changed,
            text: formatted,
            edits,
        })
    }

    fn snapshot(&self, snapshot_id: &str) -> Result<&Snapshot, ProtocolError> {
        self.snapshots
            .get(snapshot_id)
            .map(Arc::as_ref)
            .ok_or_else(expired_snapshot)
    }

    fn evict(&mut self) {
        while self.snapshots.len() > self.max_snapshots || self.retained_bytes > self.max_bytes {
            let Some(id) = self.snapshot_order.pop_front() else {
                break;
            };
            if let Some(snapshot) = self.snapshots.remove(&id) {
                self.retained_bytes = self.retained_bytes.saturating_sub(snapshot.bytes);
            }
            self.continuations
                .retain(|_, continuation| continuation.snapshot_id != id);
            self.continuation_order
                .retain(|token| self.continuations.contains_key(token));
            self.proposals
                .retain(|_, proposal| proposal.snapshot_id != id);
        }
        self.collect_editor_outputs();
    }

    fn collect_editor_outputs(&mut self) {
        let retained = self
            .snapshots
            .values()
            .flat_map(|snapshot| snapshot.documents.values())
            .map(|document| document.source.path().to_path_buf())
            .collect();
        self.editor_outputs.collect(&retained);
    }

    fn success_response(
        &self,
        request_id: String,
        context: (Option<String>, Option<String>),
        result: serde_json::Value,
    ) -> ResponseEnvelope {
        let (snapshot_id, source_uri) = context;
        let source_hash = snapshot_id
            .as_deref()
            .and_then(|id| self.snapshots.get(id))
            .and_then(|snapshot| {
                source_uri
                    .as_deref()
                    .and_then(|uri| snapshot.documents.get(uri))
            })
            .map(|document| document.identity.content_hash.clone());
        ResponseEnvelope {
            compiler_version: crate::VERSION.to_owned(),
            schema_version: SCHEMA_VERSION.to_owned(),
            request_id,
            snapshot_id,
            source_uri,
            source_hash,
            result: Some(result),
            error: None,
        }
    }

    fn error_response(
        &self,
        request_id: String,
        snapshot_id: Option<String>,
        source_uri: Option<String>,
        error: ProtocolError,
    ) -> ResponseEnvelope {
        let source_hash = snapshot_id
            .as_deref()
            .and_then(|id| self.snapshots.get(id))
            .and_then(|snapshot| {
                source_uri
                    .as_deref()
                    .and_then(|uri| snapshot.documents.get(uri))
            })
            .map(|document| document.identity.content_hash.clone());
        ResponseEnvelope {
            compiler_version: crate::VERSION.to_owned(),
            schema_version: SCHEMA_VERSION.to_owned(),
            request_id,
            snapshot_id,
            source_uri,
            source_hash,
            result: None,
            error: Some(error),
        }
    }
}

impl Snapshot {
    fn document(&self, uri: &str) -> Result<&ParsedDocument, ProtocolError> {
        self.documents
            .get(uri)
            .or_else(|| {
                let canonical = canonical_path(&uri_path(uri)?);
                self.documents
                    .values()
                    .find(|document| canonical_path(document.source.path()) == canonical)
            })
            .ok_or_else(|| {
                ProtocolError::new("unknown-source", "source URI is not in the snapshot")
            })
    }

    fn uri_for_file(&self, file: u32) -> Option<&str> {
        self.documents
            .iter()
            .find(|(_, document)| document.source.id() == file)
            .map(|(uri, _)| uri.as_str())
    }
}

fn validate_lock(lock: &SourceInput) -> Result<(), ProtocolError> {
    let path = uri_path(&lock.uri)
        .ok_or_else(|| ProtocolError::new("invalid-lock", "lock input must use a file URI"))?;
    let disk = fs::read_to_string(&path).map_err(|error| {
        ProtocolError::new(
            "invalid-lock",
            format!(
                "cannot read locked dependency input {}: {error}",
                path.display()
            ),
        )
    })?;
    if disk != lock.text {
        return Err(ProtocolError::new(
            "lock-mismatch",
            "provided lock input does not match the locked dependency file on disk",
        ));
    }
    Ok(())
}

fn snapshot_package(
    identity: String,
    units: Vec<SourceUnit>,
    options: &SnapshotOptions,
    manifest: Option<&SourceInput>,
) -> Result<Package, ProtocolError> {
    if let Some(manifest) = manifest {
        let path = uri_path(&manifest.uri).ok_or_else(|| {
            ProtocolError::new("invalid-manifest", "manifest input must use a file URI")
        })?;
        // Compose by filesystem identity, then synchronize back to client URIs.
        // Manifest and overlay spellings may use different symlink aliases.
        let path = canonical_path(&path);
        let units = units
            .into_iter()
            .map(|mut unit| {
                // Virtual inputs retain their original spelling.
                let _ = unit.source.canonicalize_path();
                unit
            })
            .collect();
        return Package::from_tooling_sources(&path, &manifest.text, units, options.testing)
            .map_err(|errors| {
                ProtocolError::new(
                    "invalid-manifest",
                    errors
                        .into_iter()
                        .map(|error| error.diagnostic.message)
                        .collect::<Vec<_>>()
                        .join("; "),
                )
            });
    }
    let capabilities =
        (!options.capabilities.is_empty()).then(|| options.capabilities.iter().cloned().collect());
    let profile = CapabilityProfile {
        name: options.profile.clone(),
        capabilities,
        panic: PanicProfile::Unwind,
    };
    Ok(Package {
        identity,
        root: PathBuf::from("."),
        prelude: true,
        reflection: ReflectionProfile::Ordinary,
        executor: ExecutorProfile::Threaded,
        artifact: crate::ArtifactKind::Executable,
        profile: profile.clone(),
        purpose: if options.testing {
            crate::PackagePurpose::Testing
        } else {
            crate::PackagePurpose::Production
        },
        testing: crate::testing::TestConfiguration::conventional(profile),
        build_toolchain: BuildToolchain::Pinned,
        units,
        rust_dependencies: Vec::new(),
        authored_rust_modules: Vec::new(),
        consumer_tools: std::collections::BTreeMap::new(),
        dependency_roots: std::collections::BTreeMap::new(),
        consumer_configs: Vec::new(),
        terrane_dependencies: Vec::new(),
        dependency_manifests: Vec::new(),
        library_source_ids: BTreeSet::new(),
    })
}

fn project_tree(
    node: &SyntaxNode,
    diagnostics: &[Diagnostic],
    next_id: &mut u64,
) -> SyntaxNodeProjection {
    let id = *next_id;
    *next_id = next_id.saturating_add(1);
    let children = node
        .syntax_children()
        .enumerate()
        .map(|(index, child)| SyntaxChild {
            field: node.kind.child_field(index, child.kind).to_owned(),
            node: project_tree(child, diagnostics, next_id),
        })
        .collect::<Vec<_>>();
    SyntaxNodeProjection {
        id,
        kind: format!("{:?}", node.kind),
        span: node.span.into(),
        state: syntax_state(node, diagnostics),
        children,
    }
}

fn find_projected_node(node: &SyntaxNodeProjection, wanted: u64) -> Option<&SyntaxNodeProjection> {
    if node.id == wanted {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_projected_node(&child.node, wanted))
}

fn syntax_state(node: &SyntaxNode, diagnostics: &[Diagnostic]) -> SyntaxState {
    match node.kind {
        SyntaxKind::Error => SyntaxState::Error,
        SyntaxKind::Unsupported => SyntaxState::Unsupported,
        _ if diagnostics.iter().any(|diagnostic| {
            diagnostic.primary.is_some_and(|span| {
                node.span.start <= span.start
                    && span.end <= node.span.end
                    && !node
                        .children
                        .iter()
                        .any(|child| child.span.start <= span.start && span.end <= child.span.end)
            })
        }) =>
        {
            SyntaxState::Recovery
        }
        _ if node
            .children
            .iter()
            .any(|child| syntax_state(child, diagnostics) != SyntaxState::Complete) =>
        {
            SyntaxState::ContainsRecovery
        }
        _ => SyntaxState::Complete,
    }
}

fn walk_nodes(
    node: &SyntaxNode,
    field: Option<&str>,
    visit: &mut impl FnMut(&SyntaxNode, Option<&str>, u64),
) {
    fn recurse(
        node: &SyntaxNode,
        field: Option<&str>,
        next: &mut u64,
        visit: &mut impl FnMut(&SyntaxNode, Option<&str>, u64),
    ) {
        let id = *next;
        *next = next.saturating_add(1);
        visit(node, field, id);
        for (index, child) in node.syntax_children().enumerate() {
            recurse(
                child,
                Some(node.kind.child_field(index, child.kind)),
                next,
                visit,
            );
        }
    }
    let mut next = 0;
    recurse(node, field, &mut next, visit);
}

fn smallest_node_at(node: &SyntaxNode, offset: usize, id: u64) -> Option<(&SyntaxNode, u64, u64)> {
    node_at::<true>(node, offset, id)
}

fn node_at<const WITH_ID: bool>(
    node: &SyntaxNode,
    offset: usize,
    id: u64,
) -> Option<(&SyntaxNode, u64, u64)> {
    if (offset < node.span.start || offset > node.span.end)
        && !node
            .annotations()
            .any(|annotation| annotation.span.start <= offset && offset <= annotation.span.end)
    {
        return None;
    }
    if node.kind == SyntaxKind::Name && node.name_override.is_some() {
        return None;
    }
    let mut next = id.saturating_add(1);
    for child in node.syntax_children() {
        if let Some(found) = node_at::<WITH_ID>(child, offset, next) {
            return Some(found);
        }
        if WITH_ID {
            next = next.saturating_add(node_count(child));
        }
    }
    Some((node, id, next))
}

fn node_count(node: &SyntaxNode) -> u64 {
    1 + node.syntax_children().map(node_count).sum::<u64>()
}

fn node_by_id<'a>(node: &'a SyntaxNode, wanted: u64, next: &mut u64) -> Option<&'a SyntaxNode> {
    let id = *next;
    *next = next.saturating_add(1);
    if id == wanted {
        return Some(node);
    }
    for child in node.syntax_children() {
        if let Some(found) = node_by_id(child, wanted, next) {
            return Some(found);
        }
    }
    None
}

fn semantic_effects(target: &SemanticTarget) -> Option<Vec<String>> {
    let function = target.function.as_ref()?;
    let mut effects = Vec::new();
    if function.is_async {
        effects.push("async".to_owned());
    }
    effects.extend(
        function
            .escaping_throwables
            .iter()
            .map(|throwable| format!("throws {throwable}")),
    );
    Some(effects)
}

fn semantic_ownership(
    snapshot: &Snapshot,
    value_type: Option<&crate::ValueType>,
) -> Availability<String> {
    semantic_optional_fact(
        snapshot,
        value_type.and_then(|value| {
            let semantic = snapshot.semantic.as_ref()?;
            Some(
                match value {
                    crate::ValueType::Reference(_) => "mutable-reference",
                    crate::ValueType::SharedReference(_) => "shared-reference",
                    _ if crate::semantics::application_is_resource_owning(semantic, value) => {
                        "resource-owning"
                    }
                    _ => "value",
                }
                .to_owned(),
            )
        }),
    )
}

fn generic_parameter_facts(target: &SemanticTarget) -> Option<Vec<String>> {
    let parameters = target
        .function
        .as_ref()
        .map(|function| &function.generic_parameters)
        .or_else(|| {
            target
                .descriptor
                .as_ref()
                .map(|descriptor| &descriptor.generic_parameters)
        })?;
    Some(
        parameters
            .iter()
            .map(|parameter| {
                parameter.bound.as_ref().map_or_else(
                    || parameter.name.clone(),
                    |bound| format!("{} implements {bound}", parameter.name),
                )
            })
            .collect(),
    )
}

fn type_argument_facts(value: &crate::ValueType) -> Option<Vec<String>> {
    let crate::ValueType::Object(identity) = unwrapped_value_type(value) else {
        return None;
    };
    Some(
        identity
            .type_arguments
            .iter()
            .map(ToString::to_string)
            .collect(),
    )
}

fn semantic_object(
    snapshot: &Snapshot,
    document: &ParsedDocument,
    node: &SyntaxNode,
    id: u64,
    uri: Option<&str>,
) -> SemanticObject {
    let name =
        (node.kind == SyntaxKind::Name).then(|| node_text(&document.source, node).to_owned());
    let (target, value_type) = semantic_target_and_type(snapshot, document, node);
    let known_or_unavailable = |value: Option<String>| {
        value.map_or_else(|| semantic_fact_unavailable(snapshot), Availability::Known)
    };
    let effects = target.as_ref().and_then(semantic_effects);
    let invocation_mode = target.as_ref().and_then(|target| {
        target
            .function
            .as_ref()
            .map(|function| format!("{:?}", function.exact_invocation_mode).to_lowercase())
    });
    let safety = target.as_ref().and_then(|target| {
        target
            .function
            .as_ref()
            .map(|function| function.is_unsafe)
            .or_else(|| {
                target
                    .descriptor
                    .as_ref()
                    .map(|descriptor| descriptor.identity.is_unsafe)
            })
            .map(|is_unsafe| if is_unsafe { "unsafe" } else { "safe" }.to_owned())
    });
    let members = target
        .as_ref()
        .and_then(|target| target.descriptor.as_ref())
        .map(|descriptor| member_facts(snapshot, descriptor));
    let inheritance = target
        .as_ref()
        .and_then(|target| target.descriptor.as_ref())
        .map(|descriptor| {
            descriptor
                .base
                .iter()
                .chain(&descriptor.interfaces)
                .chain(&descriptor.traits)
                .map(crate::semantics::ObjectIdentity::qualified)
                .collect()
        });
    let capabilities = target.as_ref().map(|target| {
        crate::semantics::namespace_capabilities(
            target.identity.split("::").next().unwrap_or_default(),
        )
        .iter()
        .map(ToString::to_string)
        .collect()
    });
    let declaration = if target
        .as_ref()
        .is_some_and(|target| target.identity == "/core/types::value.type")
    {
        Availability::Unsupported
    } else {
        target
            .as_ref()
            .and_then(|target| declaration_location(snapshot, target))
            .map_or_else(|| semantic_fact_unavailable(snapshot), Availability::Known)
    };
    let declaration_metadata = semantic_declaration_metadata(snapshot, target.as_ref());
    SemanticObject {
        source_uri: uri.unwrap_or(&document.identity.uri).to_owned(),
        span: node.span.into(),
        syntax_node_id: id,
        kind: format!("{:?}", node.kind),
        state: syntax_state(node, &document.diagnostics),
        name,
        symbol_identity: known_or_unavailable(
            target.as_ref().map(|target| target.identity.clone()),
        ),
        descriptor_identity: known_or_unavailable(
            target
                .as_ref()
                .and_then(|target| target.descriptor_identity.clone()),
        ),
        value_type: known_or_unavailable(value_type.as_ref().map(ToString::to_string)),
        ownership: semantic_ownership(snapshot, value_type.as_ref()),
        safety: semantic_optional_fact(snapshot, safety),
        effects: semantic_optional_fact(snapshot, effects),
        capabilities: semantic_optional_fact(snapshot, capabilities),
        declaration,
        declaration_metadata: semantic_optional_fact(snapshot, declaration_metadata),
        invocation_mode: semantic_optional_fact(snapshot, invocation_mode),
        members: semantic_optional_fact(snapshot, members),
        inheritance: semantic_optional_fact(snapshot, inheritance),
        generic_parameters: semantic_optional_fact(
            snapshot,
            target.as_ref().and_then(generic_parameter_facts),
        ),
        type_arguments: semantic_optional_fact(
            snapshot,
            value_type.as_ref().and_then(type_argument_facts),
        ),
        native_target: None,
    }
}

fn native_target_at(unit: &crate::semantics::SemanticUnit, at: Span) -> Option<&str> {
    let contains = |node: &SyntaxNode| node.span.start <= at.start && at.end <= node.span.end;
    let mut node = &unit.tree.root;
    loop {
        if node.kind == SyntaxKind::CallExpression
            && node.children.first().is_some_and(contains)
            && let Some(target) = unit
                .projected_call_specializations
                .get(&(node.span.file, node.span.start, node.span.end))
                .and_then(|plan| plan.native_target.as_deref())
        {
            return Some(target);
        }
        node = node.syntax_children().find(|child| contains(child))?;
    }
}

fn semantic_declaration_metadata(
    snapshot: &Snapshot,
    target: Option<&SemanticTarget>,
) -> Option<crate::DeclarationMetadata> {
    snapshot.semantic.as_ref().and_then(|semantic| {
        target.and_then(|target| {
            target
                .declaration_span
                .and_then(|span| semantic.declaration_at(span))
                .cloned()
        })
    })
}

fn semantic_target_and_type(
    snapshot: &Snapshot,
    document: &ParsedDocument,
    node: &SyntaxNode,
) -> (Option<SemanticTarget>, Option<crate::ValueType>) {
    let target = (node.kind == SyntaxKind::Name)
        .then(|| resolve_semantic_target(snapshot, document, node))
        .flatten();
    let inferred = snapshot.semantic.as_ref().and_then(|semantic| {
        semantic
            .units
            .iter()
            .find(|unit| unit.source.id() == document.source.id())?
            .inferred_value_type(node)
    });
    let value_type = target
        .as_ref()
        .and_then(|target| target.value_type.clone())
        .or(inferred);
    (target, value_type)
}

fn is_member_selector(parent: &SyntaxNode, name: &SyntaxNode) -> bool {
    is_member_span(parent, name.span)
}

fn is_member_span(parent: &SyntaxNode, span: Span) -> bool {
    matches!(
        parent.kind,
        SyntaxKind::MemberExpression | SyntaxKind::StaticMemberExpression
    ) && parent
        .children
        .last()
        .is_some_and(|child| child.span == span)
}

fn resolve_semantic_target(
    snapshot: &Snapshot,
    document: &ParsedDocument,
    name_node: &SyntaxNode,
) -> Option<SemanticTarget> {
    snapshot.semantic.as_ref()?;
    resolve_bound_target(snapshot, document, name_node)
}

fn resolve_bound_target(
    snapshot: &Snapshot,
    document: &ParsedDocument,
    name_node: &SyntaxNode,
) -> Option<SemanticTarget> {
    let span = name_node.span;
    let semantic = snapshot.navigation_bindings()?;
    let unit = semantic
        .units
        .iter()
        .find(|unit| unit.source.id() == span.file)?;
    let (parent, call) = parent_of(
        snapshot.navigation_root(document, unit),
        span,
        SyntaxKind::Name,
    )
    .map_or((None, None), |(parent, call)| (Some(parent), call));
    if let Some(call) = call {
        if let Some(function) = selected_invocation(semantic, unit, call) {
            return Some(function_target(semantic, function));
        }
        // An unchecked unsafe call must not fall through to its safe namesake.
        if snapshot.semantic_invalid && crate::syntax::call_is_unsafe(call) {
            return None;
        }
    }
    resolve_name_span(snapshot, document, unit, span, parent)
}

/// A direct invocation uses the checked overload, not the first lexical match.
/// Construction names still denote the type/variant, not its initializer, and
/// calls through a value still name the binding.
fn selected_invocation<'a>(
    semantic: &'a crate::SemanticPackage,
    unit: &'a crate::SemanticUnit,
    call: &SyntaxNode,
) -> Option<&'a crate::FunctionContract> {
    if call.children.first()?.kind == SyntaxKind::ConstructionExpression {
        return None;
    }
    let (function, declaration, record) = unit.checked_callee_at(semantic, call.span)?;
    (!record && declaration.is_some()).then_some(function)
}

fn resolve_name_span(
    snapshot: &Snapshot,
    document: &ParsedDocument,
    unit: &crate::SemanticUnit,
    span: Span,
    parent: Option<&SyntaxNode>,
) -> Option<SemanticTarget> {
    let semantic = snapshot.navigation_bindings()?;
    let name = document.source.text().get(span.start..span.end)?;
    if let Some(import) = parent.filter(|node| node.kind == SyntaxKind::ObjectImport) {
        return import_rename::export_target(semantic, unit, document, import);
    }
    if let Some(parent) = parent.filter(|parent| is_member_span(parent, span)) {
        return member_target(semantic, unit, parent, name);
    }
    if let Some(slot) = unit.associated_type_at(span.start, name) {
        return Some(SemanticTarget {
            name: slot.name.clone(),
            identity: format!(
                "{}::associated-type@{}:{}",
                slot.owner, slot.span.file, slot.span.start
            ),
            declaration_span: Some(slot.span),
            descriptor_identity: None,
            value_type: Some(
                slot.value_type
                    .clone()
                    .unwrap_or_else(|| crate::ValueType::TypeParameter(slot.name.clone())),
            ),
            function: None,
            descriptor: None,
        });
    }
    if let Some(parameter) = unit.type_parameter_at(span.start, name) {
        return Some(SemanticTarget {
            name: parameter.name.clone(),
            identity: format!(
                "{}::type-parameter@{}:{}",
                unit.namespace, parameter.span.file, parameter.span.start,
            ),
            declaration_span: Some(parameter.span),
            descriptor_identity: None,
            value_type: Some(crate::ValueType::TypeParameter(parameter.name.clone())),
            function: None,
            descriptor: None,
        });
    }
    for enumeration in &unit.source_enums {
        if enumeration.variants.iter().any(|variant| {
            variant.name == name
                && declaration_name_span(snapshot, variant.span, name) == Some(span)
        }) {
            let descriptor = all_descriptors(semantic)
                .find(|descriptor| descriptor.identity.base() == enumeration.identity.base())?;
            return enum_variant_target(semantic, descriptor, &enumeration.identity, name);
        }
    }
    for function in &unit.functions {
        if function.name == name
            && function.span.file == span.file
            && function.span.start <= span.start
            && span.end <= function.span.end
            && declaration_name_span(snapshot, function.span, name) == Some(span)
        {
            return Some(function_target(semantic, function));
        }
    }
    for descriptor in &unit.descriptors {
        if descriptor.name == name
            && descriptor.span.file == span.file
            && descriptor.span.start <= span.start
            && span.end <= descriptor.span.end
            && declaration_name_span(snapshot, descriptor.span, name) == Some(span)
        {
            return Some(descriptor_target(descriptor));
        }
    }
    if let Some(symbol) = unit
        .scopes
        .iter()
        .filter_map(|scope| scope.symbols.get(name))
        .flatten()
        .find(|symbol| {
            symbol.declaration_span.is_some_and(|decl| {
                decl.file == span.file && decl.start <= span.start && span.end <= decl.end
            })
        })
    {
        return Some(symbol_target(semantic, unit, symbol));
    }
    let symbol = semantic.resolve_name_at(unit, span.start, name)?;
    if snapshot.semantic_invalid
        && parent.is_some_and(|node| {
            node.kind == SyntaxKind::FunctionDeclaration
                && symbol.declaration_span != Some(node.span)
        })
    {
        return None;
    }
    Some(symbol_target(semantic, unit, symbol))
}

fn symbol_target(
    semantic: &crate::SemanticPackage,
    unit: &crate::SemanticUnit,
    symbol: &crate::semantics::Symbol,
) -> SemanticTarget {
    use crate::semantics::SymbolKind;

    if symbol.kind == SymbolKind::Function
        && let Some(span) = symbol.declaration_span
        && let Some(function) = all_functions(semantic).find(|function| function.span == span)
    {
        return function_target(semantic, function);
    }
    if matches!(
        symbol.kind,
        SymbolKind::TypeDescriptor
            | SymbolKind::Class
            | SymbolKind::Interface
            | SymbolKind::Trait
            | SymbolKind::Enum
            | SymbolKind::ErrorObject
    ) && let Some(descriptor) = all_descriptors(semantic).find(|descriptor| {
        descriptor.identity.qualified() == symbol.identity
            && symbol
                .declaration_span
                .is_none_or(|span| descriptor.span == span)
    }) {
        return descriptor_target(descriptor);
    }
    let binding_span = symbol.binding_span.or(symbol.declaration_span);
    let value_type = unit
        .typed_bindings
        .iter()
        .find(|binding| {
            binding.name == symbol.name && binding_span.is_some_and(|span| binding.span == span)
        })
        .map(|binding| binding.value_type.clone());
    SemanticTarget {
        name: symbol.name.clone(),
        identity: symbol.identity.clone(),
        declaration_span: symbol.declaration_span,
        descriptor_identity: symbol.descriptor_identity().map(str::to_owned),
        value_type,
        function: None,
        descriptor: None,
    }
}

fn member_target(
    semantic: &crate::SemanticPackage,
    unit: &crate::SemanticUnit,
    member_expression: &SyntaxNode,
    name: &str,
) -> Option<SemanticTarget> {
    let receiver = member_expression.children.first()?;
    let receiver_type = unit.inferred_value_type(receiver)?;
    if name == "type" {
        let descriptor_identity = match unwrapped_value_type(&receiver_type) {
            crate::ValueType::Object(identity) => identity.qualified(),
            crate::ValueType::Descriptor(identity) => identity.clone(),
            value_type => value_type.to_string(),
        };
        return Some(SemanticTarget {
            name: name.to_owned(),
            identity: "/core/types::value.type".to_owned(),
            declaration_span: None,
            descriptor_identity: Some(descriptor_identity),
            value_type: unit.inferred_value_type(member_expression),
            function: None,
            descriptor: None,
        });
    }
    let receiver_identity = match unwrapped_value_type(&receiver_type) {
        crate::ValueType::Object(identity) => Some(identity.clone()),
        crate::ValueType::Descriptor(identity) => all_descriptors(semantic)
            .find(|descriptor| descriptor.identity.qualified() == *identity)
            .map(|descriptor| descriptor.identity.clone()),
        crate::ValueType::TypeParameter(name) => unit
            .type_parameter_at(receiver.span.start, name)
            .and_then(|parameter| parameter.bound.clone()),
        _ => None,
    }?;
    let descriptor = all_descriptors(semantic)
        .find(|descriptor| descriptor.identity.base() == receiver_identity.base())?;
    let is_static = member_expression.kind == SyntaxKind::StaticMemberExpression;
    if is_static
        && let Some(target) = enum_variant_target(semantic, descriptor, &receiver_identity, name)
    {
        return Some(target);
    }
    if let Some(mut field_target) =
        resolved_member_field_target(semantic, descriptor, name, is_static)
    {
        field_target.value_type = unit
            .inferred_value_type(member_expression)
            .or(field_target.value_type);
        return Some(field_target);
    }
    if let Some(function) = crate::semantics::method_contract_with_safety(
        semantic,
        &receiver_identity,
        name,
        is_static,
        crate::syntax::call_is_unsafe(member_expression),
    ) {
        return Some(function_target(semantic, function));
    }
    let lineage = descriptor_lineage(semantic, descriptor);
    for owner in lineage {
        let descriptor = all_descriptors(semantic)
            .find(|descriptor| descriptor.identity.qualified() == owner)?;
        if descriptor.members.contains(name) || descriptor.static_members.contains(name) {
            return Some(SemanticTarget {
                name: name.to_owned(),
                identity: descriptor
                    .operations
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| format!("{}::{name}", descriptor.identity.qualified())),
                declaration_span: None,
                descriptor_identity: Some(descriptor.identity.qualified()),
                value_type: crate::semantics::object_member_type(
                    unit,
                    &descriptor.identity,
                    name,
                    is_static,
                ),
                function: None,
                descriptor: None,
            });
        }
    }
    None
}

fn enum_variant_target(
    semantic: &crate::SemanticPackage,
    descriptor: &crate::semantics::DescriptorContract,
    identity: &crate::semantics::ObjectIdentity,
    name: &str,
) -> Option<SemanticTarget> {
    let source_variant = semantic
        .units
        .iter()
        .flat_map(|unit| &unit.source_enums)
        .find(|enumeration| enumeration.identity.base() == identity.base())
        .and_then(|enumeration| {
            enumeration
                .variants
                .iter()
                .find(|variant| variant.name == name)
        });
    let native_variant = semantic
        .projection
        .interface_inventory
        .item(Some(&identity.namespace), &identity.name)
        .and_then(|item| item.variants().iter().find(|variant| variant.name == name));
    if source_variant.is_none() && native_variant.is_none() {
        return None;
    }
    Some(SemanticTarget {
        name: name.to_owned(),
        identity: format!("{}::variant::{name}", identity.base().qualified()),
        declaration_span: source_variant.map(|variant| variant.span),
        descriptor_identity: Some(identity.qualified()),
        value_type: Some(crate::ValueType::Object(identity.clone())),
        function: None,
        descriptor: Some(descriptor.clone()),
    })
}

fn resolved_member_field_target(
    semantic: &crate::SemanticPackage,
    descriptor: &crate::semantics::DescriptorContract,
    name: &str,
    is_static: bool,
) -> Option<SemanticTarget> {
    fn resolve(
        semantic: &crate::SemanticPackage,
        descriptor: &crate::semantics::DescriptorContract,
        name: &str,
        is_static: bool,
        visited: &mut BTreeSet<crate::semantics::ObjectIdentity>,
    ) -> Option<SemanticTarget> {
        if !visited.insert(descriptor.identity.clone()) {
            return None;
        }
        if let Some(field) = descriptor
            .fields
            .iter()
            .find(|field| field.name == name && field.is_static == is_static)
        {
            return Some(SemanticTarget {
                name: name.to_owned(),
                identity: format!("{}::{name}", descriptor.identity.qualified()),
                declaration_span: Some(field.span),
                descriptor_identity: Some(descriptor.identity.qualified()),
                value_type: Some(field.value_type.clone()),
                function: None,
                descriptor: None,
            });
        }
        descriptor
            .traits
            .iter()
            .filter_map(|identity| {
                all_descriptors(semantic).find(|candidate| candidate.identity == *identity)
            })
            .find_map(|parent| resolve(semantic, parent, name, is_static, visited))
            .or_else(|| {
                descriptor
                    .base
                    .as_ref()
                    .and_then(|identity| {
                        all_descriptors(semantic).find(|candidate| candidate.identity == *identity)
                    })
                    .and_then(|parent| resolve(semantic, parent, name, is_static, visited))
            })
    }
    resolve(semantic, descriptor, name, is_static, &mut BTreeSet::new())
}

fn function_identity(
    semantic: &crate::SemanticPackage,
    function: &crate::FunctionContract,
) -> String {
    function.owner_identity.as_ref().map_or_else(
        || {
            semantic
                .units
                .iter()
                .find(|unit| unit.source.id() == function.span.file)
                .and_then(|unit| {
                    unit.scopes
                        .iter()
                        .filter_map(|scope| scope.symbols.get(&function.name))
                        .flatten()
                        .find(|symbol| symbol.declaration_span == Some(function.span))
                        .or_else(|| {
                            let name = if function.is_unsafe {
                                format!("unsafe::{}", function.name)
                            } else {
                                function.name.clone()
                            };
                            semantic
                                .namespaces
                                .get(&unit.namespace)?
                                .symbols
                                .get(&name)
                                .filter(|symbol| symbol.declaration_span == Some(function.span))
                        })
                })
                .map_or_else(
                    || {
                        format!(
                            "<function@{}:{}>::{}",
                            function.span.file, function.span.start, function.name
                        )
                    },
                    |symbol| symbol.identity.clone(),
                )
        },
        |owner| format!("{}::{}", owner.qualified(), function.name),
    )
}

fn function_target(
    semantic: &crate::SemanticPackage,
    function: &crate::FunctionContract,
) -> SemanticTarget {
    SemanticTarget {
        name: function.name.clone(),
        identity: function_identity(semantic, function),
        declaration_span: Some(function.span),
        descriptor_identity: function
            .owner_identity
            .as_ref()
            .map(crate::semantics::ObjectIdentity::qualified),
        value_type: function_value_type(function),
        function: Some(function.clone()),
        descriptor: None,
    }
}

fn descriptor_target(descriptor: &crate::semantics::DescriptorContract) -> SemanticTarget {
    let identity = descriptor.identity.qualified();
    SemanticTarget {
        name: descriptor.name.clone(),
        identity: identity.clone(),
        declaration_span: Some(descriptor.span),
        descriptor_identity: Some(identity),
        value_type: Some(crate::ValueType::Descriptor(
            descriptor.identity.qualified(),
        )),
        function: None,
        descriptor: Some(descriptor.clone()),
    }
}

fn function_value_type(function: &crate::FunctionContract) -> Option<crate::ValueType> {
    let parameters = function
        .parameters
        .iter()
        .map(crate::ParameterContract::callable_type)
        .collect::<Option<Vec<_>>>()?;
    let result = crate::semantics::ElementType::new(
        function
            .return_type
            .clone()
            .unwrap_or(crate::ValueType::Scalar(crate::ScalarType::None)),
    );
    let effects = crate::semantics::CallableEffects::from_contract(function);
    Some(if function.is_async {
        crate::ValueType::AsyncFunction(parameters, result, function.task_transferability, effects)
    } else {
        crate::ValueType::Function(parameters, result, effects)
    })
}

fn all_functions(
    semantic: &crate::SemanticPackage,
) -> impl Iterator<Item = &crate::FunctionContract> {
    semantic.units.iter().flat_map(|unit| &unit.functions)
}

fn all_descriptors(
    semantic: &crate::SemanticPackage,
) -> impl Iterator<Item = &crate::semantics::DescriptorContract> {
    semantic.units.iter().flat_map(|unit| &unit.descriptors)
}

fn descriptor_lineage(
    semantic: &crate::SemanticPackage,
    descriptor: &crate::semantics::DescriptorContract,
) -> BTreeSet<String> {
    fn visit(
        semantic: &crate::SemanticPackage,
        identity: &crate::semantics::ObjectIdentity,
        output: &mut BTreeSet<String>,
    ) {
        if !output.insert(identity.qualified()) {
            return;
        }
        if let Some(descriptor) =
            all_descriptors(semantic).find(|descriptor| descriptor.identity == *identity)
        {
            for parent in descriptor
                .base
                .iter()
                .chain(&descriptor.interfaces)
                .chain(&descriptor.traits)
            {
                visit(semantic, parent, output);
            }
        }
    }
    let mut output = BTreeSet::new();
    visit(semantic, &descriptor.identity, &mut output);
    output
}

fn rename_identity_family(
    semantic: &crate::SemanticPackage,
    target: &SemanticTarget,
) -> BTreeSet<String> {
    let mut identities = BTreeSet::from([target.identity.clone()]);
    let Some(function) = &target.function else {
        return identities;
    };
    let Some(owner) = function.owner_identity.as_ref().and_then(|owner| {
        all_descriptors(semantic).find(|descriptor| descriptor.identity == *owner)
    }) else {
        return identities;
    };
    let contracts = method_interfaces(semantic, function, &owner.identity.qualified());
    if contracts.is_empty() {
        return identities;
    }
    for candidate in all_functions(semantic).filter(|candidate| {
        candidate.name == function.name
            && candidate.is_static == function.is_static
            && candidate
                .owner_identity
                .as_ref()
                .and_then(|owner| {
                    all_descriptors(semantic).find(|descriptor| descriptor.identity == *owner)
                })
                .is_some_and(|owner| {
                    let lineage = descriptor_lineage(semantic, owner);
                    contracts.iter().any(|contract| lineage.contains(contract))
                })
    }) {
        identities.insert(function_target(semantic, candidate).identity);
    }
    identities
}

fn method_interfaces(
    semantic: &crate::SemanticPackage,
    function: &crate::FunctionContract,
    owner: &str,
) -> BTreeSet<String> {
    let Some(descriptor) =
        all_descriptors(semantic).find(|descriptor| descriptor.identity.qualified() == owner)
    else {
        return BTreeSet::new();
    };
    let lineage = descriptor_lineage(semantic, descriptor);
    all_descriptors(semantic)
        .filter(|descriptor| {
            descriptor.kind == crate::semantics::ObjectKind::Interface
                && lineage.contains(&descriptor.identity.qualified())
                && all_functions(semantic).any(|candidate| {
                    candidate.owner_identity.as_ref() == Some(&descriptor.identity)
                        && candidate.name == function.name
                        && candidate.is_static == function.is_static
                        && candidate.is_unsafe == function.is_unsafe
                })
        })
        .map(|descriptor| descriptor.identity.qualified())
        .collect()
}

fn unwrapped_value_type(value_type: &crate::ValueType) -> &crate::ValueType {
    match value_type {
        crate::ValueType::Reference(inner)
        | crate::ValueType::MutableReference(inner)
        | crate::ValueType::SharedReference(inner) => unwrapped_value_type(inner.value_type_ref()),
        _ => value_type,
    }
}

fn parent_node<'a>(root: &'a SyntaxNode, target: &SyntaxNode) -> Option<&'a SyntaxNode> {
    parent_of(root, target.span, target.kind).map(|(parent, _)| parent)
}

fn parent_of(
    root: &SyntaxNode,
    span: Span,
    kind: SyntaxKind,
) -> Option<(&SyntaxNode, Option<&SyntaxNode>)> {
    for child in root.syntax_children() {
        if child.span == span && child.kind == kind {
            return Some((root, invocation_for(root, span)));
        }
        if child.span.start <= span.start
            && span.end <= child.span.end
            && let Some((parent, call)) = parent_of(child, span, kind)
        {
            return Some((parent, call.or_else(|| invocation_for(root, span))));
        }
    }
    None
}

fn invocation_for(node: &SyntaxNode, span: Span) -> Option<&SyntaxNode> {
    (node.kind == SyntaxKind::CallExpression
        && !node.children.is_empty()
        && calls::callee_span(node) == span)
        .then_some(node)
}

fn semantic_fact_unavailable<T>(snapshot: &Snapshot) -> Availability<T> {
    if snapshot.semantic_invalid {
        Availability::Invalid
    } else if snapshot.semantic.is_some() {
        Availability::Unresolved
    } else {
        Availability::NotYetAnalyzed
    }
}

fn semantic_optional_fact<T>(snapshot: &Snapshot, value: Option<T>) -> Availability<T> {
    value.map_or_else(
        || {
            if snapshot.semantic_invalid {
                Availability::Invalid
            } else if snapshot.semantic.is_some() {
                Availability::Unsupported
            } else {
                Availability::NotYetAnalyzed
            }
        },
        Availability::Known,
    )
}

fn target_at(
    snapshot: &Snapshot,
    document: &ParsedDocument,
    offset: usize,
) -> Option<SemanticTarget> {
    let root = if let Some(recovered) = &snapshot.recovered {
        &recovered
            .units
            .iter()
            .find(|unit| unit.source.id() == document.source.id())?
            .tree
            .root
    } else {
        &document.tree.root
    };
    let (node, _, _) = node_at::<false>(root, offset, 0)?;
    let name_node = if node.kind == SyntaxKind::Name {
        node
    } else {
        if snapshot.semantic_invalid && node.kind == SyntaxKind::CompilationUnit {
            return None;
        }
        nearest_name(node, offset)?
    };
    resolve_bound_target(snapshot, document, name_node)
        .filter(|target| !snapshot.semantic_invalid || target.declaration_span.is_some())
}

fn nearest_name(node: &SyntaxNode, offset: usize) -> Option<&SyntaxNode> {
    node.children
        .iter()
        .filter(|child| child.span.start <= offset && offset <= child.span.end)
        .find_map(|child| {
            (child.kind == SyntaxKind::Name && child.name_override.is_none())
                .then_some(child)
                .or_else(|| nearest_name(child, offset))
        })
}
fn rename_would_capture(
    semantic: &crate::SemanticPackage,
    unit: &crate::SemanticUnit,
    target: &SemanticTarget,
    identities: &BTreeSet<String>,
    new_name: &str,
    offset: usize,
) -> bool {
    if target
        .function
        .as_ref()
        .and_then(|function| function.owner_identity.as_ref())
        .is_some()
    {
        for function in all_functions(semantic)
            .filter(|function| identities.contains(&function_target(semantic, function).identity))
        {
            let Some(owner) = &function.owner_identity else {
                continue;
            };
            if all_descriptors(semantic).any(|descriptor| {
                descriptor.identity == *owner
                    && descriptor.fields.iter().any(|field| field.name == new_name)
            }) {
                return true;
            }
            if all_functions(semantic).any(|candidate| {
                candidate.name == new_name
                    && candidate.owner_identity.as_ref() == Some(owner)
                    && !identities.contains(&function_target(semantic, candidate).identity)
            }) {
                return true;
            }
        }
        return false;
    }
    semantic
        .resolve_name_at(unit, offset, new_name)
        .is_some_and(|candidate| !identities.contains(&candidate.identity))
}

fn declaration_location(snapshot: &Snapshot, target: &SemanticTarget) -> Option<Location> {
    let declaration = target.declaration_span?;
    location_for_span(
        snapshot,
        declaration_name_span(snapshot, declaration, &target.name).unwrap_or(declaration),
    )
}

fn declaration_name_span(snapshot: &Snapshot, declaration: Span, name: &str) -> Option<Span> {
    fn find(source: &SourceFile, node: &SyntaxNode, declaration: Span, name: &str) -> Option<Span> {
        if node.span.end < declaration.start || node.span.start > declaration.end {
            return None;
        }
        if node.kind == SyntaxKind::Name
            && declaration.start <= node.span.start
            && node.span.end <= declaration.end
            && node_text(source, node) == name
        {
            return Some(node.span);
        }
        node.syntax_children()
            .find_map(|child| find(source, child, declaration, name))
    }
    let document = snapshot
        .documents
        .values()
        .find(|document| document.source.id() == declaration.file)?;
    find(&document.source, &document.tree.root, declaration, name)
}

fn location_for_span(snapshot: &Snapshot, span: Span) -> Option<Location> {
    Some(Location {
        uri: snapshot.uri_for_file(span.file)?.to_owned(),
        span: span.into(),
    })
}

fn add_enum_member_facts(
    snapshot: &Snapshot,
    semantic: &crate::semantics::SemanticPackage,
    descriptor: &crate::semantics::DescriptorContract,
    members: &mut BTreeMap<String, MemberFact>,
) {
    if let Some(enumeration) = semantic
        .units
        .iter()
        .flat_map(|unit| &unit.source_enums)
        .find(|enumeration| enumeration.identity.base() == descriptor.identity.base())
    {
        for variant in &enumeration.variants {
            members.insert(
                variant.name.clone(),
                MemberFact {
                    name: variant.name.clone(),
                    identity: format!("{}::{}", descriptor.identity.qualified(), variant.name),
                    kind: "variant".to_owned(),
                    value_type: Availability::Known(format!(
                        "{}; {}",
                        descriptor.identity,
                        variant
                            .payload
                            .iter()
                            .map(|field| format!("{} {}", field.name, field.value_type))
                            .collect::<Vec<_>>()
                            .join(", "),
                    )),
                    declaration: location_for_span(snapshot, variant.span)
                        .map_or(Availability::Unresolved, Availability::Known),
                },
            );
        }
    }
    if let Some(item) = semantic.projection.interface_inventory.item(
        Some(&descriptor.identity.namespace),
        &descriptor.identity.name,
    ) {
        for variant in item.variants() {
            members.insert(
                variant.name.clone(),
                MemberFact {
                    name: variant.name.clone(),
                    identity: format!("{}::{}", descriptor.identity.qualified(), variant.name),
                    kind: "variant".to_owned(),
                    value_type: Availability::Known(format!(
                        "{}; {}",
                        descriptor.identity,
                        variant
                            .parameters
                            .iter()
                            .map(|parameter| format!("{} {}", parameter.name, parameter.value_type))
                            .collect::<Vec<_>>()
                            .join(", "),
                    )),
                    declaration: Availability::Unsupported,
                },
            );
        }
    }
}

fn member_facts(
    snapshot: &Snapshot,
    descriptor: &crate::semantics::DescriptorContract,
) -> Vec<MemberFact> {
    let mut members = BTreeMap::new();
    for field in &descriptor.fields {
        members.insert(
            field.name.clone(),
            MemberFact {
                name: field.name.clone(),
                identity: format!("{}::{}", descriptor.identity.qualified(), field.name),
                kind: "field".to_owned(),
                value_type: Availability::Known(field.value_type.to_string()),
                declaration: location_for_span(snapshot, field.span)
                    .map_or(Availability::Unresolved, Availability::Known),
            },
        );
    }
    if let Some(semantic) = &snapshot.semantic {
        add_enum_member_facts(snapshot, semantic, descriptor, &mut members);
        let lineage = descriptor_lineage(semantic, descriptor);
        for inherited in all_descriptors(semantic).filter(|candidate| {
            candidate.identity != descriptor.identity
                && lineage.contains(&candidate.identity.qualified())
        }) {
            for field in &inherited.fields {
                members
                    .entry(field.name.clone())
                    .or_insert_with(|| MemberFact {
                        name: field.name.clone(),
                        identity: format!("{}::{}", inherited.identity.qualified(), field.name),
                        kind: "field".to_owned(),
                        value_type: Availability::Known(field.value_type.to_string()),
                        declaration: location_for_span(snapshot, field.span)
                            .map_or(Availability::Unresolved, Availability::Known),
                    });
            }
        }
        for function in all_functions(semantic).filter(|function| {
            function
                .owner_identity
                .as_ref()
                .is_some_and(|owner| lineage.contains(&owner.qualified()))
        }) {
            let target = function_target(semantic, function);
            members.entry(function.name.clone()).or_insert(MemberFact {
                name: function.name.clone(),
                identity: target.identity.clone(),
                kind: "method".to_owned(),
                value_type: target
                    .value_type
                    .as_ref()
                    .map_or(Availability::Unresolved, |value| {
                        Availability::Known(value.to_string())
                    }),
                declaration: declaration_location(snapshot, &target)
                    .map_or(Availability::Unresolved, Availability::Known),
            });
        }
    }
    if descriptor.members.contains("type") {
        members.insert(
            "type".to_owned(),
            MemberFact {
                name: "type".to_owned(),
                identity: "/core/types::value.type".to_owned(),
                kind: "property".to_owned(),
                value_type: Availability::Known(
                    crate::ValueType::Descriptor(descriptor.identity.qualified()).to_string(),
                ),
                declaration: Availability::Unsupported,
            },
        );
    }
    for name in descriptor
        .members
        .iter()
        .chain(&descriptor.static_members)
        .filter(|name| name.as_str() != "type")
    {
        members.entry(name.clone()).or_insert_with(|| MemberFact {
            name: name.clone(),
            identity: descriptor
                .operations
                .get(name)
                .cloned()
                .unwrap_or_else(|| format!("{}::{name}", descriptor.identity.qualified())),
            kind: if descriptor.static_members.contains(name) {
                "static".to_owned()
            } else {
                "member".to_owned()
            },
            value_type: Availability::Unresolved,
            declaration: Availability::Unresolved,
        });
    }
    members.into_values().collect()
}

fn selector_matches(
    snapshot: &Snapshot,
    document: &ParsedDocument,
    node: &SyntaxNode,
    field: Option<&str>,
    selector: &Selector,
) -> bool {
    if !selector.include_recovery
        && matches!(
            syntax_state(node, &document.diagnostics),
            SyntaxState::Error | SyntaxState::Recovery | SyntaxState::Unsupported
        )
    {
        return false;
    }
    if selector
        .kind
        .as_deref()
        .is_some_and(|kind| kind != format!("{:?}", node.kind))
    {
        return false;
    }
    if selector
        .child_field
        .as_deref()
        .is_some_and(|wanted| field != Some(wanted))
    {
        return false;
    }
    if selector
        .containing
        .as_ref()
        .is_some_and(|span| !(node.span.start <= span.start && span.end <= node.span.end))
    {
        return false;
    }
    let text = node_text(&document.source, node);
    if selector
        .text
        .as_deref()
        .is_some_and(|wanted| wanted != text)
    {
        return false;
    }
    if selector.token_kind.as_deref().is_some_and(|wanted| {
        !document.tree.lexed.tokens[node.token_range.clone()]
            .iter()
            .any(|token| format!("{:?}", token.kind) == wanted)
    }) {
        return false;
    }
    if selector.symbol_identity.is_some() || selector.descriptor_identity.is_some() {
        if node.kind != SyntaxKind::Name {
            return false;
        }
        let Some(semantic) = &snapshot.semantic else {
            return false;
        };
        let Some(unit) = semantic
            .units
            .iter()
            .find(|unit| unit.source.id() == document.source.id())
        else {
            return false;
        };
        let Some(symbol) = semantic.resolve_name_at(unit, node.span.start, text) else {
            return false;
        };
        if selector
            .symbol_identity
            .as_deref()
            .is_some_and(|identity| identity != symbol.identity)
        {
            return false;
        }
        if selector
            .descriptor_identity
            .as_deref()
            .is_some_and(|identity| symbol.descriptor_identity() != Some(identity))
        {
            return false;
        }
    }
    true
}

fn validate_applicable_proposal(proposal: &EditProposal) -> Result<(), ProtocolError> {
    if !proposal.preview_diagnostics.is_empty() {
        return Err(ProtocolError::new(
            "invalid-proposal",
            "edit proposal has preview diagnostics and cannot be applied",
        ));
    }
    Ok(())
}

fn validate_replacements(
    snapshot: &Snapshot,
    replacements: &mut [Replacement],
    authored: &HashMap<PathBuf, &SourceUnit>,
) -> Result<(), ProtocolError> {
    replacements.sort_by(|left, right| {
        left.uri
            .cmp(&right.uri)
            .then(left.span.start.cmp(&right.span.start))
            .then(left.span.end.cmp(&right.span.end))
    });
    let mut previous: Option<&Replacement> = None;
    for replacement in replacements.iter() {
        let document = snapshot.document(&replacement.uri)?;
        if previous.is_none_or(|prior| prior.uri != replacement.uri)
            && !authored.contains_key(&canonical_path(document.source.path()))
        {
            return Err(ProtocolError::new(
                "generated-source-readonly",
                "consumer-generated source must be changed through its owning inputs",
            ));
        }
        let text = document.source.text();
        if replacement.span.start > replacement.span.end
            || replacement.span.end > text.len()
            || !text.is_char_boundary(replacement.span.start)
            || !text.is_char_boundary(replacement.span.end)
        {
            return Err(ProtocolError::new(
                "invalid-edit",
                "replacement span must use valid UTF-8 byte boundaries",
            ));
        }
        if previous.is_some_and(|prior| {
            prior.uri == replacement.uri && replacement.span.start < prior.span.end
        }) {
            return Err(ProtocolError::new(
                "overlapping-edits",
                "replacement spans must not overlap",
            ));
        }
        previous = Some(replacement);
    }
    Ok(())
}

fn candidate_sources(
    snapshot: &Snapshot,
    replacements: &mut [Replacement],
) -> Result<(Vec<DiagnosticProjection>, bool), ProtocolError> {
    let mut diagnostics = Vec::new();
    let mut units = Vec::with_capacity(snapshot.package.units.len());
    let mut authored = HashMap::with_capacity(snapshot.package.units.len());
    for unit in &snapshot.package.units {
        authored
            .entry(canonical_path(unit.source.path()))
            .or_insert(unit);
    }
    validate_replacements(snapshot, replacements, &authored)?;
    for (uri, document) in &snapshot.documents {
        let document_path = canonical_path(document.source.path());
        let Some(&original) = authored.get(&document_path) else {
            continue;
        };
        let start = replacements.partition_point(|edit| edit.uri < *uri);
        let end = replacements.partition_point(|edit| edit.uri <= *uri);
        if start == end && snapshot.semantic.is_some() {
            units.push(original.clone());
            continue;
        }
        let text = apply_replacements(document.source.text(), &replacements[start..end])?;
        let source = SourceFile::new(
            original.source.id(),
            document.source.path().to_path_buf(),
            text,
        );
        let lexed = crate::lexer::lex_recovering(&source);
        diagnostics.extend(lexed.diagnostics.iter().map(project_diagnostic));
        let parsed = crate::parser::parse(&source, lexed.lexed);
        diagnostics.extend(parsed.diagnostics.iter().map(project_diagnostic));
        units.push(SourceUnit {
            relative_path: original.relative_path.clone(),
            source,
            expected_namespace: original.expected_namespace.clone(),
            prelude: original.prelude,
            role: original.role,
        });
    }
    let semantic_reanalysis = if diagnostics.is_empty() && snapshot.semantic.is_some() {
        let mut package = snapshot.package.clone();
        package.units = units;
        let prepared =
            consumer_preparation::prepare(&package, snapshot.allow_consumer_execution, None);
        match prepared.and_then(|expanded| {
            crate::semantics::analyze_with_recovery(
                expanded.as_ref().unwrap_or(&package),
                None,
                None,
                crate::semantics::ProjectionReport::Skip,
                None,
            )
            .map_err(|failure| crate::CompilationFailure::new(failure.source, failure.diagnostics))
        }) {
            Ok(_) => true,
            Err(failure) => {
                let located = failure.located_diagnostics();
                let mut origins = diagnostic_origins::DiagnosticOrigins::new(
                    package.units.iter().map(|unit| (unit.source.path(), ())),
                );
                diagnostics.extend(located.map(|(source, diagnostic)| {
                    let mut projection = project_diagnostic(diagnostic);
                    // Edit previews have no document URIs in their schema.
                    let (target, origin) = origins.find(source.path());
                    if target.is_none() {
                        diagnostic_origins::prefix_external(
                            origin,
                            &diagnostic.code,
                            &mut projection.message,
                        );
                    }
                    projection
                }));
                false
            }
        }
    } else {
        false
    };
    Ok((diagnostics, semantic_reanalysis))
}

fn apply_replacements(source: &str, replacements: &[Replacement]) -> Result<String, ProtocolError> {
    let mut output = source.to_owned();
    for replacement in replacements.iter().rev() {
        if replacement.span.end > output.len()
            || !output.is_char_boundary(replacement.span.start)
            || !output.is_char_boundary(replacement.span.end)
        {
            return Err(ProtocolError::new(
                "invalid-edit",
                "replacement span is invalid",
            ));
        }
        output.replace_range(
            replacement.span.start..replacement.span.end,
            &replacement.text,
        );
    }
    Ok(output)
}

fn format_source(document: &ParsedDocument) -> String {
    let mut protected = document
        .tree
        .lexed
        .tokens
        .iter()
        .filter(|token| {
            matches!(
                token.kind,
                TokenKind::BlockString
                    | TokenKind::Documentation
                    | TokenKind::DocumentationRecovery
            )
        })
        .map(|token| token.span)
        .chain(
            document
                .tree
                .lexed
                .trivia
                .iter()
                .filter(|trivia| {
                    trivia.kind == TriviaKind::BlockComment && trivia.text.contains('\n')
                })
                .map(|trivia| trivia.span),
        )
        .collect::<Vec<_>>();
    collect_raw_rust_spans(
        &document.tree.root,
        &document.tree.lexed.tokens,
        &mut protected,
    );
    protected.extend(document.diagnostics.iter().filter_map(|diagnostic| {
        diagnostic
            .primary
            .map(|span| diagnostic_line_span(document.source.text(), span))
    }));
    let source = document.source.text();
    let mut edits = Vec::<(usize, usize, &'static str)>::new();
    let mut offset = 0;
    for raw in source.split_inclusive('\n') {
        let content = raw.trim_end_matches(['\r', '\n']);
        let trimmed = content.trim_end_matches([' ', '\t']);
        let start = offset + trimmed.len();
        let end = offset + content.len();
        if start < end && !overlaps_protected(start, end, &protected) {
            edits.push((start, end, ""));
        }
        offset += raw.len();
    }
    collect_operator_spacing(
        &document.tree.root,
        &document.tree.lexed.tokens,
        source,
        &protected,
        &mut edits,
    );
    for (index, token) in document.tree.lexed.tokens.iter().enumerate() {
        if token.kind == TokenKind::Assign {
            add_token_spacing(
                index,
                &document.tree.lexed.tokens,
                source,
                &protected,
                &mut edits,
            );
        }
    }
    edits.sort_unstable_by_key(|(start, end, _)| (*start, *end));
    edits.dedup();
    let mut output = source.to_owned();
    for (start, end, replacement) in edits.into_iter().rev() {
        output.replace_range(start..end, replacement);
    }
    if call_arguments::preserves_call_structure(document, &output) {
        output
    } else {
        output.clear();
        output.push_str(source);
        output
    }
}

fn collect_raw_rust_spans(node: &SyntaxNode, tokens: &[Token], protected: &mut Vec<Span>) {
    if matches!(
        node.kind,
        SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock
    ) && let Some(newline) = tokens
        .get(node.token_range.clone())
        .and_then(|tokens| tokens.iter().find(|token| token.kind == TokenKind::Newline))
    {
        protected.push(Span {
            file: node.span.file,
            start: newline.span.end,
            end: node.span.end,
        });
    }
    for child in &node.children {
        collect_raw_rust_spans(child, tokens, protected);
    }
}

fn collect_operator_spacing(
    node: &SyntaxNode,
    tokens: &[Token],
    source: &str,
    protected: &[Span],
    edits: &mut Vec<(usize, usize, &'static str)>,
) {
    if node.kind == SyntaxKind::BinaryExpression
        && let [left, right, ..] = node.children.as_slice()
        && let Some(index) = node.token_range.clone().find(|index| {
            tokens[*index].kind == TokenKind::Operator
                && left.span.end <= tokens[*index].span.start
                && tokens[*index].span.end <= right.span.start
        })
    {
        add_token_spacing(index, tokens, source, protected, edits);
    }
    for child in &node.children {
        collect_operator_spacing(child, tokens, source, protected, edits);
    }
}

fn add_token_spacing(
    index: usize,
    tokens: &[Token],
    source: &str,
    protected: &[Span],
    edits: &mut Vec<(usize, usize, &'static str)>,
) {
    let previous = tokens[..index]
        .iter()
        .rev()
        .find(|token| !is_layout_token(token.kind));
    let next = tokens[index + 1..]
        .iter()
        .find(|token| !is_layout_token(token.kind));
    if let Some(previous) = previous {
        add_safe_space(
            previous.span.end,
            tokens[index].span.start,
            source,
            protected,
            edits,
        );
    }
    if let Some(next) = next {
        add_safe_space(
            tokens[index].span.end,
            next.span.start,
            source,
            protected,
            edits,
        );
    }
}

fn add_safe_space(
    start: usize,
    end: usize,
    source: &str,
    protected: &[Span],
    edits: &mut Vec<(usize, usize, &'static str)>,
) {
    let Some(gap) = source.get(start..end) else {
        return;
    };
    if gap != " "
        && gap.chars().all(|character| matches!(character, ' ' | '\t'))
        && !overlaps_protected(start, end, protected)
    {
        edits.push((start, end, " "));
    }
}

fn diagnostic_line_span(source: &str, span: Span) -> Span {
    let mut anchor = span.start.min(source.len());
    if anchor == source.len() || source.as_bytes().get(anchor) == Some(&b'\n') {
        anchor = anchor.saturating_sub(1);
        if source.as_bytes().get(anchor) == Some(&b'\r') {
            anchor = anchor.saturating_sub(1);
        }
    }
    let start = source[..anchor].rfind('\n').map_or(0, |index| index + 1);
    let end = source[anchor..]
        .find('\n')
        .map_or(source.len(), |index| anchor + index + 1);
    Span::new(span.file, start, end)
}

fn overlaps_protected(start: usize, end: usize, protected: &[Span]) -> bool {
    protected
        .iter()
        .any(|span| span.start < end && start < span.end)
}

fn is_layout_token(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent | TokenKind::Eof
    )
}

fn project_diagnostic(diagnostic: &Diagnostic) -> DiagnosticProjection {
    DiagnosticProjection {
        severity: format!("{:?}", diagnostic.severity).to_lowercase(),
        code: diagnostic.code.to_string(),
        message: diagnostic.message.clone(),
        span: diagnostic.primary.map(Into::into),
        help: diagnostic.help.clone(),
    }
}

fn is_error(diagnostic: &Diagnostic) -> bool {
    diagnostic.severity == crate::diagnostic::Severity::Error
}

fn project_analysis_blocker(
    root: &Path,
    origin: &Path,
    diagnostic: &Diagnostic,
) -> DiagnosticProjection {
    let mut blocker = project_diagnostic(diagnostic);
    let origin = origin.strip_prefix(root).unwrap_or(origin);
    blocker.message = format!(
        "Package analysis blocked by an error in `{}`: {}",
        origin.display(),
        blocker.message
    );
    blocker.span = None;
    blocker
}

fn node_text<'a>(source: &'a SourceFile, node: &SyntaxNode) -> &'a str {
    source
        .text()
        .get(node.span.start..node.span.end)
        .unwrap_or_default()
}

fn valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|first| first == '_' || first.is_alphabetic())
        && chars
            .all(|character| character == '_' || character == '-' || character.is_alphanumeric())
}

fn spans_overlap(left: Span, right: Span) -> bool {
    left.file == right.file && left.start < right.end && right.start < left.end
}

fn request_context(request: &Request) -> (Option<String>, Option<String>) {
    match request {
        Request::CloseSnapshot { snapshot_id }
        | Request::AnalysisStatus { snapshot_id }
        | Request::BatchQuery { snapshot_id, .. }
        | Request::Find { snapshot_id, .. }
        | Request::ProposeEdits { snapshot_id, .. } => (Some(snapshot_id.clone()), None),
        Request::PrepareCallHierarchy(position)
        | Request::IncomingCalls(position)
        | Request::OutgoingCalls(position)
        | Request::ExplainOwnership(position) => (
            Some(position.snapshot_id.clone()),
            Some(position.uri.clone()),
        ),
        Request::Syntax {
            snapshot_id, uri, ..
        }
        | Request::ChangeImpact {
            snapshot_id, uri, ..
        }
        | Request::Locate {
            snapshot_id, uri, ..
        }
        | Request::SignatureHelp {
            snapshot_id, uri, ..
        }
        | Request::Definition {
            snapshot_id, uri, ..
        }
        | Request::References {
            snapshot_id, uri, ..
        }
        | Request::Implementations {
            snapshot_id, uri, ..
        }
        | Request::GeneratedRust {
            snapshot_id, uri, ..
        }
        | Request::ProposeRename {
            snapshot_id, uri, ..
        }
        | Request::Format {
            snapshot_id, uri, ..
        } => (Some(snapshot_id.clone()), Some(uri.clone())),
        Request::OpenSnapshot { .. } | Request::ApplyEdits { .. } | Request::Cancel { .. } => {
            (None, None)
        }
    }
}

fn snapshot_hash(
    sources: &[EditorSource],
    manifest: Option<&SourceInput>,
    lock: Option<&SourceInput>,
    options: &SnapshotOptions,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(crate::VERSION.as_bytes());
    hasher.update(SCHEMA_VERSION.as_bytes());
    for source in sources {
        hasher.update(source.uri.as_bytes());
        hasher.update([0]);
        hasher.update(source.text().as_bytes());
        hasher.update([0xff, source.source.origin_tag()]);
    }
    for input in [manifest, lock].into_iter().flatten() {
        hasher.update(input.uri.as_bytes());
        hasher.update([0]);
        hasher.update(input.text.as_bytes());
        hasher.update([0xfe]);
    }
    if let Ok(encoded) = serde_json::to_vec(options) {
        hasher.update(encoded);
    }
    format!("sha256:{:x}", hasher.finalize())
}

fn build_hash(snapshot_id: &str, files: &[crate::rust_ir::RenderedFile]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(snapshot_id.as_bytes());
    for file in files {
        hasher.update(file.path.as_bytes());
        hasher.update([0]);
        hasher.update(file.contents.as_bytes());
    }
    format!("sha256:{:x}", hasher.finalize())
}

fn hash_text(text: &str) -> String {
    format!("sha256:{:x}", Sha256::digest(text.as_bytes()))
}

fn hash_json(value: &impl Serialize) -> Result<String, ProtocolError> {
    let mut hash = crate::cache_io::HashWriter::new();
    serde_json::to_writer(&mut hash, value).map_err(serialization_error)?;
    Ok(format!("sha256:{}", hash.finish_hex()))
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "serde map_err callbacks transfer their owned error"
)]
fn serialization_error(error: serde_json::Error) -> ProtocolError {
    ProtocolError::new("internal-serialization", error.to_string())
}

fn canonical_path(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn uri_path(uri: &str) -> Option<PathBuf> {
    let encoded = uri.strip_prefix("file://")?;
    let bytes = encoded.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let high = *bytes.get(index + 1)?;
            let low = *bytes.get(index + 2)?;
            decoded.push((hex_value(high)? << 4) | hex_value(low)?);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok().map(PathBuf::from)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn path_uri(path: &Path) -> String {
    let path = path.to_string_lossy();
    let mut uri = String::from("file://");
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~:".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            use std::fmt::Write as _;
            write!(uri, "%{byte:02X}").expect("writing to string cannot fail");
        }
    }
    uri
}

fn expired_snapshot() -> ProtocolError {
    ProtocolError::stale(
        "expired-snapshot",
        "snapshot is closed, evicted, or unknown; open a fresh snapshot",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_TEMPORARY_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

    fn source_slot(path: &Path) -> PathBuf {
        crate::shared_cache::directory(
            crate::shared_cache::Kind::Source,
            path.canonicalize().unwrap().as_os_str().as_encoded_bytes(),
        )
        .unwrap()
    }

    #[test]
    fn editor_outputs_never_persist_even_when_reopened() {
        let scratch = crate::native_hydration::Scratch::create(&std::env::temp_dir()).unwrap();
        let root = scratch.path();
        fs::create_dir(root.join("src")).unwrap();
        let manifest = root.join("package.toml");
        let config = r#"package = "app"
[namespaces]
app = "src"
[consumers.answer]
command = "/bin/sh"
args = ["-c", "cat > request.json; cat response.json"]
declarations = ["/app::main"]
"#;
        fs::write(&manifest, config).unwrap();
        let large = format!("# {}\n", "overlay-only".repeat(800));
        let generated = format!(
            "namespace generated/result\n{large}public function answer int;\n    return 42\n"
        );
        let response = serde_json::json!({"format":1, "diagnostics":[], "generated_sources":[
            {"identity":"result", "source":generated}
        ]});
        fs::write(root.join("response.json"), response.to_string()).unwrap();
        let path = root.join("src/main.trn");
        let text = format!(
            "namespace app\n{large}from /generated/result import answer\nfunction main;\n    _ = answer;\n"
        );
        fs::write(&path, &text).unwrap();
        let uri = path_uri(&path);
        let mut engine = ToolingEngine::default();
        let metadata = engine
            .open_snapshot(
                vec![SourceInput {
                    uri: uri.clone(),
                    text,
                }],
                Some(SourceInput {
                    uri: path_uri(&manifest),
                    text: config.into(),
                }),
                None,
                SnapshotOptions {
                    semantic: true,
                    allow_consumer_execution: true,
                    ..Default::default()
                },
            )
            .unwrap();
        let diagnostics = engine
            .editor_diagnostics(&metadata.snapshot_id, &uri)
            .unwrap();
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        let output_uri = &metadata
            .sources
            .iter()
            .find(|source| source.uri.contains("/.trn/editor-generated/"))
            .unwrap()
            .uri;
        let output = uri_path(output_uri).unwrap();
        let disk = fs::read_to_string(&output).unwrap();
        assert!(disk.contains("overlay-only"));
        let slot = source_slot(&output);
        let authored = source_slot(&path);
        for name in ["syntax.bin", "mutation-sites.json"] {
            assert!(authored.join(name).is_file(), "{name}");
            assert!(!slot.join(name).exists(), "{name}");
        }
        // A second engine has no knowledge of the publishing session.
        let mut other = ToolingEngine::default();
        let reopened = open(
            &mut other,
            output_uri,
            &disk,
            SnapshotOptions {
                semantic: true,
                ..Default::default()
            },
        );
        let diagnostics = other
            .editor_diagnostics(&reopened.snapshot_id, output_uri)
            .unwrap();
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert!(!slot.join("syntax.bin").exists());
        assert!(!slot.join("mutation-sites.json").exists());
    }

    #[test]
    fn snapshot_reuse_respects_disk_and_overlay_origins() {
        let scratch = crate::native_hydration::Scratch::create(&std::env::temp_dir()).unwrap();
        let root = scratch.path();
        fs::create_dir(root.join("src")).unwrap();
        let manifest = root.join("package.toml");
        fs::write(&manifest, "package = 'app'\n[namespaces]\napp = 'src'\n").unwrap();
        let path = root.join("src/main.trn");
        let original = "namespace app\nfunction main;\n    print; 1\n";
        fs::write(&path, original).unwrap();
        let loaded = Package::load(&manifest)
            .unwrap()
            .units
            .pop()
            .unwrap()
            .source;
        // The file now differs. Re-reading it for eligibility would reject a
        // genuine disk snapshot; trusting the same text from a client would
        // incorrectly persist that client's unsaved buffer.
        fs::write(&path, original.replace('1', "2")).unwrap();
        let _scope = crate::shared_cache::preparation_scope();
        let reads = SourceFile::eligibility_reads();
        assert_eq!(
            crate::shared_cache::source_path(&loaded),
            Some(path.canonicalize().unwrap())
        );
        assert_eq!(SourceFile::eligibility_reads(), reads);
        let decoded = serde_json::from_value(serde_json::to_value(&loaded).unwrap()).unwrap();
        assert!(crate::shared_cache::source_path(&decoded).is_none());
        assert_eq!(SourceFile::eligibility_reads(), reads + 1);
        let options = SnapshotOptions {
            semantic: true,
            ..Default::default()
        };
        let uri = path_uri(&path);
        let mut engine = ToolingEngine::default();
        let overlay = open(&mut engine, &uri, original, options.clone());
        let slot = source_slot(&path).join("mutation-sites.json");
        assert!(!slot.exists());
        let reads = SourceFile::eligibility_reads();
        let disk = engine
            .open_editor_snapshot(
                vec![EditorSource::from_file(loaded.with_id(17))],
                None,
                None,
                options.clone(),
            )
            .unwrap();
        assert_eq!(SourceFile::eligibility_reads(), reads);
        assert!(slot.is_file());
        engine.close_snapshot(&overlay.snapshot_id).unwrap();
        fs::remove_file(&slot).unwrap();
        let fresh = open(&mut engine, &uri, original, options);
        assert_ne!(disk.snapshot_id, fresh.snapshot_id);
        assert!(!slot.exists());
    }

    #[test]
    fn interpolation_cursors_keep_source_names() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/interpolation-cursors.trn";
        let text = "namespace interpolation-cursors\nfrom /core/modifiers import interpolation-renderer\nfunction text string; value int\n    return value.to-string;\nfunction main;\n    with (interpolation-renderer; key = 'k') renderer function from int to string = text\n    value = 7\n    print; \"literal {value !: k}\"\n";
        let metadata = open(
            &mut engine,
            uri,
            text,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        );
        let value_at = text.find("{value").unwrap() + 1;
        let value = engine
            .locate(&metadata.snapshot_id, uri, value_at)
            .unwrap()
            .unwrap();
        assert_eq!(value.name.as_deref(), Some("value"));
        assert_eq!(value.value_type, Availability::Known("int".to_owned()));
        let Availability::Known(definition) = engine
            .definition(&metadata.snapshot_id, uri, value_at)
            .unwrap()
        else {
            panic!("interpolated source value must retain its definition");
        };
        assert_eq!(definition.span.start, text.find("value = 7").unwrap());
        for offset in [
            text.find("literal").unwrap(),
            text.find("!: k").unwrap() + 3,
        ] {
            let object = engine
                .locate(&metadata.snapshot_id, uri, offset)
                .unwrap()
                .unwrap();
            assert!(object.name.is_none(), "{object:?}");
        }
    }

    #[test]
    fn generic_members_and_variants_keep_navigation() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/generic-navigation.trn";
        let text = "namespace generic-navigation\n\nclass envelope of (T)\n    payload T\n    function construct; payload T\n        this.payload = payload\n\nfunction identity of (T) T; value T\n    return value\n\nenum state of (T)\n    pending\n    completed; result T\n\nfunction main;\n    item = instance envelope; 41\n    number int = item.payload\n    copied int = identity; number\n    explicit int = ((identity of int); number)\n    completed state of int = instance state::completed; result = copied\n";
        let metadata = open(
            &mut engine,
            uri,
            text,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        );
        let parameter_use = text.find("payload T").unwrap() + "payload ".len();
        let parameter_declaration = text.find("of (T)").unwrap() + "of (".len();
        let Availability::Known(parameter) = engine
            .definition(&metadata.snapshot_id, uri, parameter_use)
            .unwrap()
        else {
            panic!("lexical parameter definition must be known");
        };
        assert_eq!(parameter.span.start, parameter_declaration);

        let member_use = text.find("item.payload").unwrap() + "item.".len();
        let Availability::Known(member) = engine
            .definition(&metadata.snapshot_id, uri, member_use)
            .unwrap()
        else {
            panic!("applied member definition must be known");
        };
        assert_eq!(member.span.start, text.find("payload T").unwrap());
        let member = engine
            .locate(&metadata.snapshot_id, uri, member_use)
            .unwrap()
            .unwrap();
        assert_eq!(member.value_type, Availability::Known("int".to_owned()));

        let variant_use = text.find("state::completed").unwrap() + "state::".len();
        let Availability::Known(variant) = engine
            .definition(&metadata.snapshot_id, uri, variant_use)
            .unwrap()
        else {
            panic!("variant definition must be known");
        };
        assert_eq!(variant.span.start, text.find("completed; result").unwrap());
        let signature = engine
            .signature_help(
                &metadata.snapshot_id,
                uri,
                text.find("identity; number").unwrap() + "identity; ".len(),
            )
            .unwrap()
            .unwrap();
        assert_eq!(signature.parameters, ["value: int"]);
        assert!(signature.label.ends_with(" -> int"));
        let explicit_signature = engine
            .signature_help(
                &metadata.snapshot_id,
                uri,
                text.find("(identity of int); number").unwrap() + "(identity of int); ".len(),
            )
            .unwrap()
            .unwrap();
        assert_eq!(explicit_signature.parameters, ["value: int"]);
        assert!(explicit_signature.label.ends_with(" -> int"));
    }

    pub(super) struct TemporaryDirectory(PathBuf);

    impl TemporaryDirectory {
        pub(super) fn new(label: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "terrane-{label}-{}-{}",
                std::process::id(),
                NEXT_TEMPORARY_DIRECTORY.fetch_add(1, Ordering::Relaxed)
            ));
            if path.exists() {
                fs::remove_dir_all(&path).expect("remove stale temporary directory");
            }
            Self(path)
        }

        pub(super) fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TemporaryDirectory {
        fn drop(&mut self) {
            if self.0.exists() {
                fs::remove_dir_all(&self.0).expect("remove temporary directory");
            }
        }
    }

    fn has_direct_recovery(node: &SyntaxNodeProjection) -> bool {
        matches!(
            node.state,
            SyntaxState::Recovery | SyntaxState::Error | SyntaxState::Unsupported
        ) || node
            .children
            .iter()
            .any(|child| has_direct_recovery(&child.node))
    }

    fn open(
        engine: &mut ToolingEngine,
        uri: &str,
        text: &str,
        options: SnapshotOptions,
    ) -> SnapshotMetadata {
        engine
            .open_snapshot(
                vec![SourceInput {
                    uri: uri.to_owned(),
                    text: text.to_owned(),
                }],
                None,
                None,
                options,
            )
            .expect("snapshot should open")
    }

    #[test]
    fn off_document_blocker_preserves_actual_origin() {
        let mut engine = ToolingEngine::default();
        let consumer_uri = "file:///workspace/generator/consumer.trn";
        let consumer = open(
            &mut engine,
            consumer_uri,
            "namespace consumer\nfunction broken int;\n    return missing-name\n",
            SnapshotOptions::default(),
        );
        let failure =
            crate::semantics::analyze(&engine.snapshot(&consumer.snapshot_id).unwrap().package)
                .expect_err("the separately compiled consumer should fail");
        let caller_uri = "file:///workspace/caller.trn";
        let caller = open(
            &mut engine,
            caller_uri,
            "namespace caller\n",
            SnapshotOptions::default(),
        );
        let caller = Arc::get_mut(engine.snapshots.get_mut(&caller.snapshot_id).unwrap()).unwrap();
        // The consumer's source ID collides with the caller's first source ID,
        // but it is not an authored document in this snapshot.
        assert_eq!(
            failure.source.id(),
            caller.documents[caller_uri].source.id()
        );
        let blocker = consumer_preparation::record_failure(
            &mut caller.documents,
            &caller.package,
            crate::CompilationFailure::new(failure.source, failure.diagnostics),
        )
        .expect("external compilation failure should produce a blocker");
        assert!(
            blocker.message.contains("generator/consumer.trn"),
            "{blocker:?}"
        );
        assert!(blocker.message.contains("missing-name"), "{blocker:?}");
        assert_eq!(blocker.span, None);
    }

    #[test]
    fn editor_diagnostics_keep_mixed_failure_origins() {
        let mut engine = ToolingEngine::default();
        let caller_uri = "file:///workspace/caller.trn";
        let model_uri = "file:///workspace/model.trn";
        let peer_uri = "file:///workspace/peer.trn";
        let snapshot_id = engine
            .open_snapshot(
                [
                    (caller_uri, "caller"),
                    (model_uri, "model"),
                    (peer_uri, "peer"),
                ]
                .into_iter()
                .map(|(uri, namespace)| SourceInput {
                    uri: uri.to_owned(),
                    text: format!("namespace {namespace}\n"),
                })
                .collect(),
                None,
                None,
                SnapshotOptions::default(),
            )
            .unwrap()
            .snapshot_id;
        let snapshot = Arc::get_mut(engine.snapshots.get_mut(&snapshot_id).unwrap()).unwrap();
        let caller = snapshot.documents[caller_uri].source.clone();
        let model = snapshot.documents[model_uri].source.clone();
        let external_path = PathBuf::from("/workspace/tool/model.trn");
        let external = SourceFile::new(caller.id(), external_path.clone(), String::new());
        let diagnostics = [
            (
                0,
                Diagnostic::unlocated_error("S2061", "external model rejected")
                    .with_help("exported declaration bytes 14..19"),
            ),
            (
                1,
                Diagnostic::error(
                    "S2061",
                    "local model rejected",
                    Span::new(model.id(), 10, 15),
                ),
            ),
            (
                2,
                Diagnostic::error(
                    "S2061",
                    "unmapped declaration",
                    Span::new(caller.id(), 0, 0),
                ),
            ),
        ];
        let sources = [external, model, caller];
        let failure = crate::CompilationFailure::from_diagnostic_sources(diagnostics, |index| {
            sources[index].clone()
        });
        snapshot.analysis_blocker = consumer_preparation::record_failure(
            &mut snapshot.documents,
            &snapshot.package,
            failure,
        );
        snapshot.semantic_invalid = true;

        let caller = engine.editor_diagnostics(&snapshot_id, caller_uri).unwrap();
        assert_eq!(caller.len(), 2, "{caller:?}");
        assert_eq!(
            caller[0].message,
            format!("in `{}`: external model rejected", external_path.display())
        );
        assert_eq!(caller[0].span, None);
        assert_eq!(
            caller[0].help.as_deref(),
            Some("exported declaration bytes 14..19")
        );
        assert_eq!(caller[1].message, "unmapped declaration");
        assert_eq!(caller[1].span, Some(PublicSpan { start: 0, end: 0 }));

        let model = engine.editor_diagnostics(&snapshot_id, model_uri).unwrap();
        assert_eq!(model.len(), 1, "{model:?}");
        assert_eq!(model[0].message, "local model rejected");
        assert_eq!(model[0].span, Some(PublicSpan { start: 10, end: 15 }));

        let peer = engine.editor_diagnostics(&snapshot_id, peer_uri).unwrap();
        assert_eq!(peer.len(), 1, "{peer:?}");
        assert!(peer[0].message.contains("tool/model.trn"), "{peer:?}");
        assert!(
            peer[0].message.ends_with("external model rejected"),
            "{peer:?}"
        );
        assert_eq!(peer[0].span, None);
        assert_eq!(peer[0].help, caller[0].help);
    }

    #[test]
    fn syntax_queries_find_match_payload_bindings() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/match-bindings.trn";
        let text = "namespace match-bindings\n\nenum result\n    value; text string\n\nfunction main;\n    item = result::value; 'payload'\n    match item\n        case result::value; content\n            print; content\n";
        let metadata = open(&mut engine, uri, text, SnapshotOptions::default());
        let page = engine
            .find(
                &metadata.snapshot_id,
                &Selector {
                    kind: Some("ParameterList".to_owned()),
                    child_field: Some("bindings".to_owned()),
                    containing: None,
                    text: None,
                    token_kind: None,
                    symbol_identity: None,
                    descriptor_identity: None,
                    include_recovery: false,
                },
                Some(MAX_PAGE_SIZE),
                None,
            )
            .expect("query match payload bindings");
        let bindings = page
            .matches
            .iter()
            .map(|item| &text[item.span.start..item.span.end])
            .collect::<Vec<_>>();
        assert_eq!(bindings, ["content"]);
        assert!(page.complete);
    }

    #[test]
    fn lossless_syntax_preserves_unicode_crlf_trivia_and_recovery() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/incomplete.trn";
        let text =
            "namespace café\r\n\r\nfunction main;\r\n    value string = 'é'  # note\r\n    (\r\n";
        let metadata = open(&mut engine, uri, text, SnapshotOptions::default());
        let syntax = engine
            .syntax(&metadata.snapshot_id, uri, None)
            .expect("syntax should remain available");

        assert_eq!(syntax.source.content_hash, hash_text(text));
        assert!(syntax.tokens.iter().any(|token| token.text == "'é'"));
        assert!(syntax.trivia.iter().any(|trivia| trivia.text == "# note"));
        assert_ne!(syntax.diagnostics, Vec::new());
        assert_ne!(syntax.root.state, SyntaxState::Complete);
        assert_eq!(syntax.root.span.end, text.len());
        let without_recovery = engine
            .find(
                &metadata.snapshot_id,
                &Selector {
                    kind: None,
                    child_field: None,
                    containing: None,
                    text: None,
                    token_kind: None,
                    symbol_identity: None,
                    descriptor_identity: None,
                    include_recovery: false,
                },
                Some(MAX_PAGE_SIZE),
                None,
            )
            .expect("find valid and recovery-containing nodes");
        assert!(
            without_recovery
                .matches
                .iter()
                .any(|object| object.state == SyntaxState::ContainsRecovery)
        );
        assert!(without_recovery.matches.iter().all(|object| !matches!(
            object.state,
            SyntaxState::Error | SyntaxState::Recovery | SyntaxState::Unsupported
        )));
        let with_recovery = engine
            .find(
                &metadata.snapshot_id,
                &Selector {
                    kind: None,
                    child_field: None,
                    containing: None,
                    text: None,
                    token_kind: None,
                    symbol_identity: None,
                    descriptor_identity: None,
                    include_recovery: true,
                },
                Some(MAX_PAGE_SIZE),
                None,
            )
            .expect("find directly recovered nodes");
        assert!(with_recovery.matches.iter().any(|object| matches!(
            object.state,
            SyntaxState::Error | SyntaxState::Recovery | SyntaxState::Unsupported
        )));
    }

    #[test]
    fn semantic_identity_drives_definitions_and_paged_refs() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/query.trn";
        let text = "namespace query\n\nfunction answer int;\n    return 42\n\nfunction main;\n    value int = answer;\n";
        let metadata = open(
            &mut engine,
            uri,
            text,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        );
        let call_offset = text.rfind("answer").expect("call name");
        let definition = engine
            .definition(&metadata.snapshot_id, uri, call_offset)
            .expect("definition query");
        let Availability::Known(definition) = definition else {
            panic!("definition should be known");
        };
        assert_eq!(&text[definition.span.start..definition.span.end], "answer");
        let Availability::Known(references) = engine
            .references(&metadata.snapshot_id, uri, call_offset)
            .expect("reference query")
        else {
            panic!("references should be known");
        };
        assert!(references.len() >= 2);

        let selector = Selector {
            kind: Some("Name".to_owned()),
            child_field: None,
            containing: None,
            text: None,
            token_kind: Some("Identifier".to_owned()),
            symbol_identity: None,
            descriptor_identity: None,
            include_recovery: false,
        };
        let first = engine
            .find(&metadata.snapshot_id, &selector, Some(1), None)
            .expect("first page");
        assert_eq!(first.matches.len(), 1);
        assert!(!first.complete);
        let second = engine
            .find(
                &metadata.snapshot_id,
                &selector,
                Some(100),
                first.continuation.as_deref(),
            )
            .expect("second page");
        assert!(second.complete);
        assert_ne!(second.matches, Vec::new());
    }

    #[test]
    fn continuations_expire_with_their_bounded_snapshot() {
        let mut engine = ToolingEngine::new(1, usize::MAX);
        let first = open(
            &mut engine,
            "file:///workspace/first.trn",
            "function main;\n",
            SnapshotOptions::default(),
        );
        let selector = Selector {
            kind: None,
            child_field: None,
            containing: None,
            text: None,
            token_kind: None,
            symbol_identity: None,
            descriptor_identity: None,
            include_recovery: true,
        };
        let page = engine
            .find(&first.snapshot_id, &selector, Some(1), None)
            .expect("first query");
        let continuation = page.continuation.expect("query should be paged");
        let _second = open(
            &mut engine,
            "file:///workspace/second.trn",
            "function main;\n    value int = 2\n",
            SnapshotOptions::default(),
        );

        let error = engine
            .find(&first.snapshot_id, &selector, Some(1), Some(&continuation))
            .expect_err("evicted continuation must fail");
        assert!(error.retry_fresh_query);
    }

    #[test]
    fn callable_docs_report_origin_not_value_aliases() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/origins.trn";
        let source = "namespace origins\n@[doc; Original documentation.]\nfunction answer int;\n    return 42\n\nfunction main;\n    alias = answer\n    _ = answer;\n    _ = alias;\n";
        let snapshot = open(
            &mut engine,
            uri,
            source,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        );
        let original = engine
            .locate(&snapshot.snapshot_id, uri, source.rfind("answer;").unwrap())
            .unwrap()
            .unwrap();
        let Availability::Known(metadata) = &original.declaration_metadata else {
            panic!("named declaration metadata must be known: {original:?}");
        };
        assert_eq!(metadata.identity, "/origins::answer");
        assert_eq!(
            metadata.documentation.as_deref(),
            Some("Original documentation.")
        );
        let alias = engine
            .locate(&snapshot.snapshot_id, uri, source.rfind("alias;").unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(alias.declaration_metadata, Availability::Unsupported);
    }

    #[test]
    fn formatter_preserves_docs_while_formatting_declaration() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/documented.trn";
        let source = "@[doc;\n    A paragraph with a hard break.  \n\n        indented example  \n]\nfunction main;   \n    value int=1\n";
        let snapshot = open(&mut engine, uri, source, SnapshotOptions::default());
        let formatted = engine.format(&snapshot.snapshot_id, uri).unwrap();
        assert_eq!(
            formatted.text,
            "@[doc;\n    A paragraph with a hard break.  \n\n        indented example  \n]\nfunction main;\n    value int = 1\n"
        );
    }

    #[test]
    fn formatter_keeps_nested_call_structure_and_is_idempotent() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/call-format-guard.trn";
        let source = "namespace call-format-guard\nfunction main;   \n    value=wrap;\n        opt; 'a',\n        'b'   \n";
        let snapshot = open(&mut engine, uri, source, SnapshotOptions::default());
        let first = engine.format(&snapshot.snapshot_id, uri).unwrap();
        let first_document = engine
            .snapshot(&snapshot.snapshot_id)
            .unwrap()
            .document(uri)
            .unwrap();
        assert!(call_arguments::preserves_call_structure(
            first_document,
            &first.text
        ));
        let changed_ownership = source.replace("        'b'", "            'b'");
        assert!(!call_arguments::preserves_call_structure(
            first_document,
            &changed_ownership
        ));
        let second_snapshot = open(&mut engine, uri, &first.text, SnapshotOptions::default());
        let second = engine.format(&second_snapshot.snapshot_id, uri).unwrap();
        assert_eq!(second.text, first.text);
    }
    #[test]
    fn formatter_preserves_raw_rust_bodies() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/raw-rust-format.trn";
        let source = concat!(
            "function main;   \n",
            "    value int=1\n",
            "    return rust\n",
            "        match value {\n",
            "            Some(value)=>value==1, // preserve => and ==\n",
            "            None=>0,\n",
            "        }\n",
            "    result int=rust\n",
            "        { let text = r#\"a=>b == c\"#; text.len() }\n",
            "    rust\n",
            "        let same = 1==1;\n",
            "    unsafe rust\n",
            "        match 1 { 1=>2, _=>0 }\n",
        );
        let snapshot = open(&mut engine, uri, source, SnapshotOptions::default());
        assert!(
            engine
                .syntax(&snapshot.snapshot_id, uri, None)
                .unwrap()
                .diagnostics
                .is_empty(),
            "raw Rust source must parse without diagnostics"
        );
        let first = engine.format(&snapshot.snapshot_id, uri).unwrap();
        assert!(first.changed);
        assert!(
            first
                .text
                .starts_with("function main;\n    value int = 1\n")
        );
        for native in [
            "Some(value)=>value==1, // preserve => and ==\n            None=>0,\n",
            "{ let text = r#\"a=>b == c\"#; text.len() }\n",
            "let same = 1==1;\n",
            "match 1 { 1=>2, _=>0 }\n",
        ] {
            assert!(first.text.contains(native), "raw Rust changed: {native:?}");
        }
        let second_snapshot = open(&mut engine, uri, &first.text, SnapshotOptions::default());
        let second = engine.format(&second_snapshot.snapshot_id, uri).unwrap();
        assert!(!second.changed);
        assert_eq!(second.text, first.text);
    }

    #[test]
    fn formatter_is_idempotent_and_leaves_recovered_source_untouched() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/format.trn";
        let source = "function main;   \r\n    value int=1 +2   \r\n";
        let snapshot = open(&mut engine, uri, source, SnapshotOptions::default());
        let first = engine
            .format(&snapshot.snapshot_id, uri)
            .expect("format valid source");
        assert!(first.changed);
        assert_eq!(first.text, "function main;\r\n    value int = 1 + 2\r\n");
        let second_snapshot = open(&mut engine, uri, &first.text, SnapshotOptions::default());
        let second = engine
            .format(&second_snapshot.snapshot_id, uri)
            .expect("format second pass");
        assert!(!second.changed);
        let unary = "function main;\n    value int = -7 / -2\n";
        let unary_snapshot = open(
            &mut engine,
            "file:///workspace/unary.trn",
            unary,
            SnapshotOptions::default(),
        );
        assert_eq!(
            engine
                .format(&unary_snapshot.snapshot_id, "file:///workspace/unary.trn")
                .expect("format unary operators")
                .text,
            "function main;\n    value int = -7 / -2\n"
        );

        let partly_recovered = "function main;   \n    value int=1   \n    (   \n";
        let partial_snapshot = open(
            &mut engine,
            "file:///workspace/partial.trn",
            partly_recovered,
            SnapshotOptions::default(),
        );
        let recovery_tree = engine
            .syntax(
                &partial_snapshot.snapshot_id,
                "file:///workspace/partial.trn",
                None,
            )
            .expect("recovery projection");
        assert_eq!(recovery_tree.root.state, SyntaxState::ContainsRecovery);
        assert!(has_direct_recovery(&recovery_tree.root));
        assert_eq!(
            engine
                .format(
                    &partial_snapshot.snapshot_id,
                    "file:///workspace/partial.trn"
                )
                .expect("format safe lines around recovery")
                .text,
            "function main;\n    value int = 1\n    (   \n"
        );

        let invalid = "function main;\n    (\n";
        let invalid_snapshot = open(
            &mut engine,
            "file:///workspace/recovered.trn",
            invalid,
            SnapshotOptions::default(),
        );
        assert_eq!(
            engine
                .format(
                    &invalid_snapshot.snapshot_id,
                    "file:///workspace/recovered.trn"
                )
                .expect("format recovered source")
                .text,
            invalid
        );
    }

    #[test]
    fn edit_apply_preflights_every_hash_and_refuses_stale_writes() {
        let directory = TemporaryDirectory::new("tooling");
        fs::create_dir_all(directory.path()).expect("create temporary directory");
        let path = directory.path().join("case.trn");
        let original = "function main;\n    value int = 1\n";
        fs::write(&path, original).expect("write fixture");
        let uri = format!("file://{}", path.display());
        let mut engine = ToolingEngine::default();
        let snapshot = open(&mut engine, &uri, original, SnapshotOptions::default());
        let start = original.find('1').expect("literal");
        let invalid = engine
            .propose_edits(
                &snapshot.snapshot_id,
                vec![Replacement {
                    uri: uri.clone(),
                    span: PublicSpan {
                        start,
                        end: start + 1,
                    },
                    text: ")".to_owned(),
                }],
            )
            .expect("diagnostic proposal");
        assert_ne!(invalid.preview_diagnostics, Vec::new());
        let error = engine
            .apply_edits(&invalid.proposal_id)
            .expect_err("diagnostic proposal must not apply");
        assert_eq!(error.code, "invalid-proposal");
        assert_eq!(
            fs::read_to_string(&path).expect("unchanged source"),
            original
        );
        let proposal = engine
            .propose_edits(
                &snapshot.snapshot_id,
                vec![Replacement {
                    uri: uri.clone(),
                    span: PublicSpan {
                        start,
                        end: start + 1,
                    },
                    text: "2".to_owned(),
                }],
            )
            .expect("propose edit");
        fs::write(&path, original.replace('1', "3")).expect("make source stale");
        let error = engine
            .apply_edits(&proposal.proposal_id)
            .expect_err("stale edit must fail");
        assert_eq!(error.code, "stale-write");
        assert_eq!(
            fs::read_to_string(&path).expect("read unchanged source"),
            original.replace('1', "3")
        );
    }

    #[test]
    fn generated_navigation_is_bound_to_the_exact_build() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/generated.trn";
        let text = "namespace generated\n\nfunction main;\n    value int = 1\n";
        let metadata = open(
            &mut engine,
            uri,
            text,
            SnapshotOptions {
                semantic: true,
                generated: true,
                generated_entrypoint: "generated/inspect.rs".to_owned(),
                ..SnapshotOptions::default()
            },
        );
        let Availability::Known(build_id) = metadata.build_id.clone() else {
            panic!("build should be available");
        };
        let syntax = engine
            .syntax(&metadata.snapshot_id, uri, None)
            .expect("syntax tree");
        let main_node = syntax.root.id;
        let locations = engine
            .generated_rust(&metadata.snapshot_id, uri, main_node, &build_id)
            .expect("matching build");
        let Availability::Known(locations) = locations else {
            panic!("generated locations should be known");
        };
        assert!(
            locations
                .iter()
                .any(|location| location.path.ends_with("generated/inspect.rs")),
            "{locations:?}"
        );
        let error = engine
            .generated_rust(&metadata.snapshot_id, uri, main_node, "sha256:other")
            .expect_err("mismatched build must fail");
        assert_eq!(error.code, "mismatched-build");
    }
    #[test]
    fn structured_block_field_navigation_skips_synthesized_names() {
        let mut engine = ToolingEngine::default();
        for field in ["x", "length"] {
            let uri = format!("file:///workspace/structured-navigation-{field}.trn");
            let text = format!(
                "namespace structured-navigation\n\nclass box\n    {field} int = 0\n\nfunction main;\n    item = instance box; {{ {field} = 1 }}\n    item = {{ {field} = 2 }}\n    item.{field} = 3\n"
            );
            let metadata = open(
                &mut engine,
                &uri,
                &text,
                SnapshotOptions {
                    semantic: true,
                    ..SnapshotOptions::default()
                },
            );
            let field_spans = [
                (format!("    {field} int"), 4),
                (format!("{{ {field} = 1 }}"), 2),
                (format!("{{ {field} = 2 }}"), 2),
                (format!("item.{field} = 3"), 5),
            ]
            .map(|(needle, prefix)| {
                let start = text.find(&needle).expect("field occurrence") + prefix;
                PublicSpan {
                    start,
                    end: start + field.len(),
                }
            });
            let expected_definition = Location {
                uri: uri.clone(),
                span: field_spans[0].clone(),
            };
            let mut expected_references = field_spans
                .iter()
                .map(|span| Location {
                    uri: uri.clone(),
                    span: span.clone(),
                })
                .collect::<Vec<_>>();
            expected_references.sort();
            let expected_renamed = text
                .replace(&format!("{field} int"), "width int")
                .replace(&format!("{field} = "), "width = ");

            for span in field_spans.iter().skip(1) {
                for offset in [
                    span.start,
                    span.start + (span.end - span.start) / 2,
                    span.end,
                ]
                .into_iter()
                .collect::<std::collections::BTreeSet<_>>()
                {
                    assert_eq!(
                        engine
                            .definition(&metadata.snapshot_id, &uri, offset)
                            .expect("definition"),
                        Availability::Known(expected_definition.clone()),
                        "definition at {offset}"
                    );
                    assert_eq!(
                        engine
                            .references(&metadata.snapshot_id, &uri, offset)
                            .expect("references"),
                        Availability::Known(expected_references.clone()),
                        "references at {offset}"
                    );
                    let proposal = engine
                        .propose_rename(&metadata.snapshot_id, &uri, offset, "width")
                        .expect("rename proposal");
                    let mut actual_spans = proposal
                        .replacements
                        .iter()
                        .map(|replacement| replacement.span.clone())
                        .collect::<Vec<_>>();
                    actual_spans.sort();
                    let mut expected_spans = field_spans.to_vec();
                    expected_spans.sort();
                    assert_eq!(actual_spans, expected_spans, "rename edits at {offset}");
                    assert!(
                        proposal
                            .replacements
                            .iter()
                            .all(|replacement| replacement.text == "width"),
                        "rename replacement text at {offset}: {:?}",
                        proposal.replacements
                    );
                    assert_eq!(
                        proposal.preview_diagnostics,
                        [] as [DiagnosticProjection; 0]
                    );
                    assert_eq!(
                        apply_replacements(&text, &proposal.replacements).expect("rename preview"),
                        expected_renamed,
                        "rename preview at {offset}"
                    );
                }
            }
        }
    }

    #[test]
    fn member_navigation_uses_receiver_type() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/members.trn";
        let text = "namespace members\n\ninterface responder\n    function answer int;\n\nclass first implements responder\n    count int = 0\n\n    function answer int;\n        return 1\n\nclass second\n    function answer int;\n        return 2\n\nfunction main;\n    left = instance first;\n    right = instance second;\n    one int = left.answer;\n    two int = right.answer;\n";
        let metadata = open(
            &mut engine,
            uri,
            text,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        );
        let left_use = text.find("left.answer").expect("left member") + "left.".len();
        let right_use = text.find("right.answer").expect("right member") + "right.".len();
        let Availability::Known(left_definition) = engine
            .definition(&metadata.snapshot_id, uri, left_use)
            .expect("left definition")
        else {
            panic!("left definition should be known");
        };
        let Availability::Known(right_definition) = engine
            .definition(&metadata.snapshot_id, uri, right_use)
            .expect("right definition")
        else {
            panic!("right definition should be known");
        };
        assert_ne!(left_definition.span, right_definition.span);
        let answer_declarations = text
            .match_indices("function answer")
            .map(|(offset, _)| offset + "function ".len())
            .collect::<Vec<_>>();
        assert_eq!(answer_declarations.len(), 3);
        assert_eq!(left_definition.span.start, answer_declarations[1]);
        assert_eq!(right_definition.span.start, answer_declarations[2]);
        let interface_object = engine
            .locate(&metadata.snapshot_id, uri, answer_declarations[0])
            .expect("interface query")
            .expect("interface method object");
        let concrete_object = engine
            .locate(&metadata.snapshot_id, uri, left_use)
            .expect("concrete query")
            .expect("concrete method object");
        let plain_object = engine
            .locate(&metadata.snapshot_id, uri, right_use)
            .expect("plain query")
            .expect("plain method object");
        assert_eq!(
            interface_object.symbol_identity,
            Availability::Known("/members::responder::answer".to_owned())
        );
        assert_eq!(
            concrete_object.symbol_identity,
            Availability::Known("/members::first::answer".to_owned())
        );
        assert_eq!(
            plain_object.symbol_identity,
            Availability::Known("/members::second::answer".to_owned())
        );
        let Availability::Known(left_references) = engine
            .references(&metadata.snapshot_id, uri, left_use)
            .expect("left references")
        else {
            panic!("left references should be known");
        };
        assert_eq!(left_references.len(), 2);
        assert!(left_references.iter().all(|location| {
            location.span != right_definition.span && location.span.start != right_use
        }));
        let capture = engine
            .propose_rename(&metadata.snapshot_id, uri, left_use, "count")
            .expect_err("method rename must not capture a field");
        assert_eq!(capture.code, "rename-capture");
        for keyword in crate::syntax::RESERVED_DECLARATION_NAMES {
            let error = engine
                .propose_rename(&metadata.snapshot_id, uri, left_use, keyword)
                .expect_err("language keyword is not a declaration name");
            assert_eq!(error.code, "invalid-name", "{keyword}");
        }
    }

    #[test]
    fn implementation_navigation_finds_descriptor_methods() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/implementations.trn";
        let text = "namespace implementations\n\ninterface worker\n    function run int;\n\nclass first implements worker\n    function run int;\n        return 1\n\nclass second implements worker\n    function run int;\n        return 2\n\nfunction main;\n    item = instance first;\n    result int = item.run;\n\nfunction inspect int; item worker\n    return item.run;\n";
        let metadata = open(
            &mut engine,
            uri,
            text,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        );
        let descriptor_offset = text.find("worker").expect("interface name");
        let Availability::Known(descriptors) = engine
            .implementations(&metadata.snapshot_id, uri, descriptor_offset)
            .expect("descriptor implementations")
        else {
            panic!("descriptor implementations should be known");
        };
        assert_eq!(descriptors.len(), 2);
        let descriptor_use = text.rfind("item worker").unwrap() + "item ".len();
        assert_eq!(
            engine
                .implementations(&metadata.snapshot_id, uri, descriptor_use)
                .unwrap(),
            Availability::Known(descriptors)
        );

        let method_offset = text.find("run int").expect("interface method");
        let Availability::Known(methods) = engine
            .implementations(&metadata.snapshot_id, uri, method_offset)
            .expect("method implementations")
        else {
            panic!("method implementations should be known");
        };
        assert_eq!(methods.len(), 2);
        let concrete_method_offset =
            text.find("item.run").expect("concrete method use") + "item.".len();
        let Availability::Known(concrete_methods) = engine
            .implementations(&metadata.snapshot_id, uri, concrete_method_offset)
            .expect("concrete method implementations")
        else {
            panic!("concrete method implementations should be known");
        };
        assert_eq!(concrete_methods, methods);
        let interface_rename = engine
            .propose_rename(&metadata.snapshot_id, uri, method_offset, "execute")
            .expect("interface contract rename");
        assert_eq!(interface_rename.preview_diagnostics, Vec::new());
        assert!(interface_rename.semantic_reanalysis);
        assert_eq!(interface_rename.replacements.len(), 5);
        let concrete_rename = engine
            .propose_rename(
                &metadata.snapshot_id,
                uri,
                concrete_method_offset,
                "execute",
            )
            .expect("concrete contract rename");
        assert_eq!(concrete_rename.replacements, interface_rename.replacements);
        let broken = engine
            .propose_edits(
                &metadata.snapshot_id,
                vec![Replacement {
                    uri: uri.to_owned(),
                    span: PublicSpan {
                        start: method_offset,
                        end: method_offset + "run".len(),
                    },
                    text: "broken".to_owned(),
                }],
            )
            .expect("diagnostic interface proposal");
        assert!(!broken.semantic_reanalysis);
        assert_ne!(broken.preview_diagnostics, Vec::new());
        let error = engine
            .apply_edits(&broken.proposal_id)
            .expect_err("diagnostic interface proposal must not be applicable");
        assert_eq!(error.code, "invalid-proposal");
    }

    #[test]
    fn implementation_navigation_finds_overrides() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/overrides.trn";
        let text = "namespace overrides\n\nclass base\n    function run int;\n        return 1\n\nclass derived extends base\n    function run int;\n        return 2\n\nclass unrelated\n    function run int;\n        return 3\n";
        let snapshot = open(
            &mut engine,
            uri,
            text,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        );
        let mut methods = text.match_indices("run int").map(|(offset, _)| offset);
        let base = methods.next().unwrap();
        let derived = methods.next().unwrap();
        let Availability::Known(found) = engine
            .implementations(&snapshot.snapshot_id, uri, base)
            .unwrap()
        else {
            panic!("base method should resolve");
        };
        assert_eq!(
            found,
            [Location {
                uri: uri.to_owned(),
                span: PublicSpan {
                    start: derived,
                    end: derived + "run".len(),
                },
            }]
        );
    }

    #[test]
    fn implementation_navigation_excludes_ancestor_only_classes() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/inherited-implementations.trn";
        let text = "namespace inherited-implementations\n\ninterface base\n    function run int;\n\ninterface refined implements base\n    function run int;\n\nclass first implements base\n    function run int;\n        return 1\n\nclass second implements refined\n    function run int;\n        return 2\n";
        let snapshot = open(
            &mut engine,
            uri,
            text,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        );
        let locations: Vec<_> = text
            .match_indices("run int")
            .map(|(start, _)| Location {
                uri: uri.to_owned(),
                span: PublicSpan {
                    start,
                    end: start + "run".len(),
                },
            })
            .collect();
        for (method, expected) in [(0, &locations[2..]), (1, &locations[3..])] {
            assert_eq!(
                engine
                    .implementations(&snapshot.snapshot_id, uri, locations[method].span.start)
                    .unwrap(),
                Availability::Known(expected.to_vec())
            );
        }
    }

    #[test]
    fn invalid_contract_rename_reports_the_first_preview_diagnostic() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/shared-method.trn";
        let text = "namespace shared-method\n\ninterface shape\n    function area int;\n\ninterface sized\n    function area int;\n\nclass both implements shape, sized\n    function area int;\n        return 1\n\nfunction main;\n    item = instance both;\n    result int = item.area;\n";
        let metadata = open(
            &mut engine,
            uri,
            text,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        );
        let shape_method = text.find("function area").expect("shape method") + "function ".len();
        let error = engine
            .propose_rename(&metadata.snapshot_id, uri, shape_method, "surface")
            .expect_err("unrelated interface contract must make the rename invalid");
        assert_eq!(error.code, "invalid-rename");
        assert!(
            error.message.contains("first diagnostic"),
            "{}",
            error.message
        );
        assert!(error.message.contains("T0062"), "{}", error.message);
        assert!(error.message.contains("sized.area"), "{}", error.message);
    }

    #[test]
    fn semantic_objects_report_callable_and_descriptor_facts() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/facts.trn";
        let text = "namespace facts\n\nfrom /core/errors import coercion-error\nfrom /core/types import int as number\n\nclass base\n    value number = 1\n\nclass child extends base\n    unsafe async function compute number throws coercion-error;\n        throw coercion-error\n\nasync function main;\n    item = instance child;\n    descriptor = item.type\n    result number = await unsafe item.compute;\n";
        let metadata = open(
            &mut engine,
            uri,
            text,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        );
        let compute_offset = text.rfind("compute").expect("method use");
        let object = engine
            .locate(&metadata.snapshot_id, uri, compute_offset)
            .expect("method semantic object")
            .expect("method node");
        assert_eq!(
            object.invocation_mode,
            Availability::Known("shared".to_owned())
        );
        assert_eq!(object.safety, Availability::Known("unsafe".to_owned()));
        let Availability::Known(effects) = object.effects else {
            panic!("function effects should be known");
        };
        assert_eq!(effects.len(), 2);
        assert_eq!(effects[0], "async");
        assert!(effects[1].starts_with("throws "));
        assert_eq!(object.capabilities, Availability::Known(Vec::new()));
        assert!(matches!(object.value_type, Availability::Known(_)));

        let child_offset = text.find("child extends").expect("child declaration");
        let alias_offset = text.rfind("number").expect("aliased type use");
        let alias = engine
            .locate(&metadata.snapshot_id, uri, alias_offset)
            .expect("alias query")
            .expect("alias syntax object");
        assert_eq!(
            alias.symbol_identity,
            Availability::Known("/core/types::int".to_owned())
        );

        let descriptor = engine
            .locate(&metadata.snapshot_id, uri, child_offset)
            .expect("descriptor semantic object")
            .expect("descriptor node");
        let Availability::Known(inheritance) = descriptor.inheritance else {
            panic!("inheritance should be known");
        };
        assert!(
            inheritance
                .iter()
                .any(|identity| identity.ends_with("::base"))
        );
        let Availability::Known(members) = descriptor.members else {
            panic!("members should be known");
        };
        assert!(members.iter().any(|member| member.name == "compute"));
        assert!(members.iter().any(|member| member.name == "value"));
        let type_offset = text.find("item.type").expect("universal type use") + "item.".len();
        let type_member = engine
            .locate(&metadata.snapshot_id, uri, type_offset)
            .expect("type member query")
            .expect("type member object");
        assert_eq!(
            type_member.symbol_identity,
            Availability::Known("/core/types::value.type".to_owned())
        );
        assert_eq!(type_member.declaration, Availability::Unsupported);
        assert!(matches!(type_member.value_type, Availability::Known(_)));
    }

    #[test]
    fn snapshot_rejects_unsupported_targets_and_drifted_lock_inputs() {
        let mut engine = ToolingEngine::default();
        let source = SourceInput {
            uri: "file:///workspace/main.trn".to_owned(),
            text: "function main;\n".to_owned(),
        };
        let target_error = engine
            .open_snapshot(
                vec![source.clone()],
                None,
                None,
                SnapshotOptions {
                    target: "wasm32-unknown-unknown".to_owned(),
                    ..SnapshotOptions::default()
                },
            )
            .expect_err("unsupported target");
        assert_eq!(target_error.code, "unsupported-target");

        let lock_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../Cargo.lock")
            .canonicalize()
            .expect("workspace lock");
        let lock_error = engine
            .open_snapshot(
                vec![source],
                None,
                Some(SourceInput {
                    uri: format!("file://{}", lock_path.display()),
                    text: "drifted lock".to_owned(),
                }),
                SnapshotOptions::default(),
            )
            .expect_err("drifted lock");
        assert_eq!(lock_error.code, "lock-mismatch");
    }
    #[test]
    fn semantic_navigation_preserves_lexical_shadowing() {
        let mut engine = ToolingEngine::default();
        let uri = "file:///workspace/shadowing.trn";
        let text = "namespace shadowing\n\nfunction answer int;\n    return 1\n\nfunction main;\n    answer int = 2\n    local int = answer\n";
        let snapshot = open(
            &mut engine,
            uri,
            text,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        );
        let use_offset = text.rfind("answer").expect("shadowed use");
        let declaration_offset = text.find("answer int = 2").expect("local declaration");
        let Availability::Known(definition) = engine
            .definition(&snapshot.snapshot_id, uri, use_offset)
            .expect("shadowed definition")
        else {
            panic!("local definition should be known");
        };
        assert_eq!(definition.span.start, declaration_offset);
        let Availability::Known(references) = engine
            .references(&snapshot.snapshot_id, uri, use_offset)
            .expect("shadowed references")
        else {
            panic!("local references should be known");
        };
        assert_eq!(references.len(), 2);
        let declaration = engine
            .locate(&snapshot.snapshot_id, uri, declaration_offset)
            .expect("local declaration query")
            .expect("local declaration object");
        assert!(matches!(
            &declaration.symbol_identity,
            Availability::Known(identity) if identity.contains("::scope")
        ));
        let Availability::Known(declaration_references) = engine
            .references(&snapshot.snapshot_id, uri, declaration_offset)
            .expect("references from declaration")
        else {
            panic!("declaration references should be known");
        };
        assert_eq!(declaration_references, references);
        let proposal = engine
            .propose_rename(&snapshot.snapshot_id, uri, declaration_offset, "computed")
            .expect("rename from declaration");
        assert_eq!(proposal.replacements.len(), 2);
    }

    #[test]
    fn canonical_export_rename_follows_aliased_and_plain_consumers() {
        let library_uri = "file:///workspace/library.trn";
        let library = "namespace library\npublic function Answer int;\n    return 42\n";
        let aliased_uri = "file:///workspace/aliased.trn";
        let aliased = "namespace aliased\nfrom /library import Answer as local-name, Answer as other-name # retained\nfunction inspect;\n    _ = local-name;\n    _ = other-name;\n";
        let plain_uri = "file:///workspace/plain.trn";
        let plain =
            "namespace plain\nfrom /library import Answer\nfunction inspect;\n    _ = Answer;\n";
        let nested_uri = "file:///workspace/nested.trn";
        let nested = "namespace nested\nfunction inspect;\n    from /library import Answer as nested-name\n    _ = nested-name;\n";
        let unrelated_uri = "file:///workspace/unrelated.trn";
        let unrelated = "namespace unrelated\nfunction Answer int;\n    return 7\nfunction inspect;\n    _ = Answer;\n";
        let sources = [
            (library_uri, library),
            (aliased_uri, aliased),
            (plain_uri, plain),
            (nested_uri, nested),
            (unrelated_uri, unrelated),
        ];
        let mut engine = ToolingEngine::default();
        let snapshot = engine
            .open_snapshot(
                sources
                    .iter()
                    .map(|(uri, text)| SourceInput {
                        uri: (*uri).to_owned(),
                        text: (*text).to_owned(),
                    })
                    .collect(),
                None,
                None,
                SnapshotOptions {
                    semantic: true,
                    ..SnapshotOptions::default()
                },
            )
            .unwrap();
        let Availability::Known(definition) = engine
            .definition(
                &snapshot.snapshot_id,
                aliased_uri,
                aliased.find("Answer").unwrap(),
            )
            .unwrap()
        else {
            panic!("aliased import export token must resolve");
        };
        assert_eq!(definition.uri, library_uri);
        assert_eq!(definition.span.start, library.find("Answer").unwrap());
        let Availability::Known(references) = engine
            .references(
                &snapshot.snapshot_id,
                library_uri,
                library.find("Answer").unwrap(),
            )
            .unwrap()
        else {
            panic!("canonical references must be available");
        };
        assert!(references.iter().any(|reference| {
            reference.uri == aliased_uri && reference.span.start == aliased.find("Answer").unwrap()
        }));
        for (uri, text, spelling) in [
            (aliased_uri, aliased, "local-name"),
            (aliased_uri, aliased, "other-name"),
            (nested_uri, nested, "nested-name"),
        ] {
            let offset = text.rfind(spelling).unwrap();
            assert_eq!(
                engine
                    .definition(&snapshot.snapshot_id, uri, offset)
                    .unwrap(),
                Availability::Known(definition.clone())
            );
            assert!(
                references
                    .iter()
                    .any(|reference| { reference.uri == uri && reference.span.start == offset })
            );
        }
        assert!(
            references
                .iter()
                .all(|reference| reference.uri != unrelated_uri)
        );
        check_export_rename(&mut engine, &snapshot.snapshot_id, &sources);
    }

    fn check_export_rename(
        engine: &mut ToolingEngine,
        snapshot_id: &str,
        sources: &[(&str, &str); 5],
    ) {
        let [
            (library_uri, library),
            _,
            (_, plain),
            (_, nested),
            (_, unrelated),
        ] = *sources;
        for new_name in ["Reply", "local-name"] {
            let proposal = engine
                .propose_rename(
                    snapshot_id,
                    library_uri,
                    library.find("Answer").unwrap(),
                    new_name,
                )
                .expect("canonical export rename must follow every import form");
            let expected_alias = if new_name == "local-name" {
                "local-name".to_owned()
            } else {
                format!("{new_name} as local-name")
            };
            let expected = [
                library.replace("Answer", new_name),
                format!(
                    "namespace aliased\nfrom /library import {expected_alias}, {new_name} as other-name # retained\nfunction inspect;\n    _ = local-name;\n    _ = other-name;\n"
                ),
                plain.replace("Answer", new_name),
                nested.replace("Answer", new_name),
                unrelated.to_owned(),
            ];
            for ((uri, original), expected) in sources.iter().zip(expected) {
                let mut actual = (*original).to_owned();
                for replacement in proposal
                    .replacements
                    .iter()
                    .rev()
                    .filter(|edit| edit.uri == *uri)
                {
                    actual.replace_range(
                        replacement.span.start..replacement.span.end,
                        &replacement.text,
                    );
                }
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn package_rename_is_preflighted_and_comment_preserving() {
        let directory = TemporaryDirectory::new("package-rename");
        let root = directory.path();
        let child_directory = root.join("app/child");
        fs::create_dir_all(&child_directory).expect("create package sources");
        let manifest_path = root.join("package.toml");
        let main_path = root.join("app/main.trn");
        let child_path = child_directory.join("child.trn");
        let manifest = "package = \"tooling-rename\"\n[namespaces]\napp = \"app\"\n";
        let main = "namespace app\n\n# answer remains in this comment\npublic function answer int;\n    return 1\n\nfunction occupied int;\n    return 2\n";
        let child = "namespace app/child\n\nfunction use-answer int;\n    # answer remains here too\n    return answer;\n";
        fs::write(&manifest_path, manifest).expect("write manifest");
        fs::write(&main_path, main).expect("write main source");
        fs::write(&child_path, child).expect("write child source");
        let main_uri = format!("file://{}", main_path.display());
        let child_uri = format!("file://{}", child_path.display());
        let mut engine = ToolingEngine::default();
        let snapshot = engine
            .open_snapshot(
                vec![
                    SourceInput {
                        uri: main_uri.clone(),
                        text: main.to_owned(),
                    },
                    SourceInput {
                        uri: child_uri.clone(),
                        text: child.to_owned(),
                    },
                ],
                Some(SourceInput {
                    uri: format!("file://{}", manifest_path.display()),
                    text: manifest.to_owned(),
                }),
                None,
                SnapshotOptions {
                    semantic: true,
                    ..SnapshotOptions::default()
                },
            )
            .expect("package snapshot");
        let use_offset = child.rfind("answer").expect("answer use");
        let capture = engine
            .propose_rename(&snapshot.snapshot_id, &child_uri, use_offset, "occupied")
            .expect_err("same-namespace declaration captures rename");
        assert_eq!(capture.code, "rename-capture");

        let stale = engine
            .propose_rename(
                &snapshot.snapshot_id,
                &child_uri,
                use_offset,
                "computed-answer",
            )
            .expect("multi-file rename proposal");
        assert_eq!(stale.affected_files.len(), 2);
        fs::write(&child_path, format!("{child}\n")).expect("drift child source");
        let stale_error = engine
            .apply_edits(&stale.proposal_id)
            .expect_err("preflight rejects every file before committing");
        assert_eq!(stale_error.code, "stale-write");
        assert_eq!(fs::read_to_string(&main_path).unwrap(), main);

        fs::write(&child_path, child).expect("restore child source");
        let proposal = engine
            .propose_rename(
                &snapshot.snapshot_id,
                &child_uri,
                use_offset,
                "computed-answer",
            )
            .expect("fresh rename proposal");
        let report = engine
            .apply_edits(&proposal.proposal_id)
            .expect("apply rename");
        assert_eq!(report.committed.len(), 2);
        let updated_main = fs::read_to_string(&main_path).expect("updated main");
        let updated_child = fs::read_to_string(&child_path).expect("updated child");
        assert!(updated_main.contains("function computed-answer int"));
        assert!(updated_child.contains("return computed-answer;"));
        assert!(updated_main.contains("# answer remains in this comment"));
        assert!(updated_child.contains("# answer remains here too"));
    }

    #[test]
    fn protocol_rejects_unknown_fields_and_bounds_pending_cancellations() {
        let unknown = serde_json::json!({
            "schema_version": SCHEMA_VERSION,
            "request_id": "unknown",
            "operation": "syntax",
            "snapshot_id": "sha256:missing",
            "uri": "file:///workspace/main.trn",
            "node_id": null,
            "surprise": true
        });
        assert!(serde_json::from_value::<RequestEnvelope>(unknown).is_err());

        let mut engine = ToolingEngine::default();
        for index in 0..1_100 {
            let response = engine.handle(RequestEnvelope {
                schema_version: SCHEMA_VERSION.to_owned(),
                request_id: format!("cancel-command-{index}"),
                request: Request::Cancel {
                    request_id: format!("future-{index}"),
                },
            });
            assert!(response.error.is_none());
        }
        assert_eq!(engine.canceled.len(), 1_024);
        let canceled = engine.handle(RequestEnvelope {
            schema_version: SCHEMA_VERSION.to_owned(),
            request_id: "future-1099".to_owned(),
            request: Request::Find {
                snapshot_id: "sha256:missing".to_owned(),
                selector: Selector {
                    kind: None,
                    child_field: None,
                    containing: None,
                    text: None,
                    token_kind: None,
                    symbol_identity: None,
                    descriptor_identity: None,
                    include_recovery: false,
                },
                page_size: None,
                continuation: None,
            },
        });
        assert_eq!(
            canceled.error.as_ref().map(|error| error.code.as_str()),
            Some("canceled")
        );
        let expired = engine.handle(RequestEnvelope {
            schema_version: SCHEMA_VERSION.to_owned(),
            request_id: "future-0".to_owned(),
            request: Request::CloseSnapshot {
                snapshot_id: "sha256:missing".to_owned(),
            },
        });
        assert_eq!(
            expired.error.as_ref().map(|error| error.code.as_str()),
            Some("expired-snapshot")
        );
    }
    #[test]
    fn dependency_inputs_drive_snapshot_invalidation() {
        if crate::private_cache::run() {
            return;
        }
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/conformance/check/rust-dependency-reqwest")
            .canonicalize()
            .expect("dependency fixture");
        let directory = TemporaryDirectory::new("dependency-invalidation");
        let source_directory = directory.path().join("src");
        fs::create_dir_all(&source_directory).expect("temporary package source directory");
        let manifest_path = directory.path().join("package.toml");
        let source_path = source_directory.join("main.trn");
        for relative in ["package.toml", "src/main.trn", "terrane-dependencies.lock"] {
            fs::copy(fixture.join(relative), directory.path().join(relative)).unwrap();
        }
        let manifest_text = fs::read_to_string(&manifest_path).expect("manifest");
        let source_text = fs::read_to_string(&source_path).expect("source");
        let manifest_uri = format!("file://{}", manifest_path.display());
        let source_uri = format!("file://{}", source_path.display());
        let mut engine = ToolingEngine::default();
        let open_dependency = |engine: &mut ToolingEngine, manifest: &str, source: &str| {
            engine
                .open_snapshot(
                    vec![SourceInput {
                        uri: source_uri.clone(),
                        text: source.to_owned(),
                    }],
                    Some(SourceInput {
                        uri: manifest_uri.clone(),
                        text: manifest.to_owned(),
                    }),
                    None,
                    SnapshotOptions {
                        semantic: true,
                        ..SnapshotOptions::default()
                    },
                )
                .expect("dependency snapshot")
        };
        let first = open_dependency(&mut engine, &manifest_text, &source_text);
        let workspace = directory.path().join(".trn/dependencies");
        let reference = fs::read(workspace.join("projection.ref")).unwrap();
        let repeated = open_dependency(&mut engine, &manifest_text, &source_text);
        assert_eq!(first.snapshot_id, repeated.snapshot_id);
        assert_eq!(
            fs::read(workspace.join("projection.ref")).unwrap(),
            reference
        );
        assert!(!workspace.join("projection.json").exists());
        let Availability::Known(first_projection) = &first.dependency_projection else {
            panic!("real dependency projection should be known");
        };
        assert!(
            first_projection
                .dependencies
                .iter()
                .any(|dependency| dependency.starts_with("reqwest@"))
        );

        let edited_source = format!("{source_text}\n# editor overlay\n");
        let source_changed = open_dependency(&mut engine, &manifest_text, &edited_source);
        let Availability::Known(source_projection) = &source_changed.dependency_projection else {
            panic!("overlay dependency projection should be known");
        };
        assert_ne!(first.snapshot_id, source_changed.snapshot_id);
        assert_eq!(first_projection, source_projection);

        assert_recovered_dependency_signatures(|source| {
            let snapshot = open_dependency(&mut engine, &manifest_text, source);
            let response = engine.handle(RequestEnvelope {
                schema_version: SCHEMA_VERSION.to_owned(),
                request_id: "native-signature".to_owned(),
                request: Request::SignatureHelp {
                    snapshot_id: snapshot.snapshot_id,
                    uri: source_uri.clone(),
                    offset: source.find("unresolved").unwrap() + 1,
                },
            });
            assert!(response.error.is_none(), "{response:?}");
            response.result.unwrap()
        });

        let changed_manifest = manifest_text.replace(
            "default-features = false",
            "default-features = false\neffects = [\"networking\"]",
        );
        let dependency_changed = open_dependency(&mut engine, &changed_manifest, &source_text);
        let Availability::Known(changed_projection) = &dependency_changed.dependency_projection
        else {
            panic!("changed dependency projection should be known");
        };
        assert_ne!(first.snapshot_id, dependency_changed.snapshot_id);
        assert_ne!(
            first_projection.cache_identity,
            changed_projection.cache_identity
        );

        assert_member_snapshot_reuse(
            &mut engine,
            directory.path(),
            &source_uri,
            |engine, source| open_dependency(engine, &changed_manifest, source),
        );
    }

    fn assert_member_snapshot_reuse(
        engine: &mut ToolingEngine,
        root: &Path,
        uri: &str,
        open: impl Fn(&mut ToolingEngine, &str) -> SnapshotMetadata,
    ) {
        use sha2::Digest as _;
        let source = "namespace app\nfrom /deps/http import StatusCode as ReplyCode\nfunction main;\n    reply ReplyCode = ReplyCode::from_u16; 200\n    print; (reply.is_success;)\n";
        let signature = |engine: &ToolingEngine, snapshot: &SnapshotMetadata| {
            engine
                .signature_help(&snapshot.snapshot_id, uri, source.find("200").unwrap())
                .unwrap()
        };
        let checked = open(engine, source);
        assert!(matches!(
            checked.dependency_projection,
            Availability::Known(_)
        ));
        assert!(signature(engine, &checked).unwrap().checked);
        let unresolved = open(engine, &format!("{source}    print; missing-value\n"));
        assert_eq!(
            checked.dependency_projection,
            unresolved.dependency_projection
        );
        assert!(!signature(engine, &unresolved).unwrap().checked);

        // The trailing qualifier leaves the entire document in syntax recovery.
        let pending = format!("{source}    other = ReplyCode::");
        let recovered = open(engine, &pending);
        assert_eq!(
            checked.dependency_projection,
            recovered.dependency_projection
        );
        let hint = signature(engine, &recovered).unwrap();
        assert!(!hint.checked);
        assert_eq!(hint.parameters, ["src: int"]);
        assert_eq!(hint.active_parameter, Some(0));
        let instance = source.find("is_success;").unwrap();
        let hint = engine
            .signature_help(&recovered.snapshot_id, uri, instance + "is_success;".len())
            .unwrap()
            .unwrap();
        assert!(!hint.checked);
        assert!(hint.label.starts_with("is_success()"), "{hint:?}");
        for (cursor, visible, hidden, clone_arity) in [
            (pending.len(), "from_u16", "is_success", 1),
            (instance + 1, "is_success", "from_u16", 0),
        ] {
            let members = engine
                .projected_members_at(&recovered.snapshot_id, uri, cursor)
                .unwrap()
                .unwrap()
                .map(|member| (member.name.as_str(), member))
                .collect::<BTreeMap<_, _>>();
            assert!(members.contains_key(visible));
            assert!(!members.contains_key(hidden));
            assert_eq!(
                members["clone"].parameters(false).unwrap().len(),
                clone_arity
            );
        }

        let enum_edit = "namespace app\nfrom /deps/http import Ordering\nfunction main;\n    direction Ordering = Ordering::Equal;\n    print; (direction.is_eq;)\n    next = Ordering::";
        let enumeration = open(engine, enum_edit);
        for (cursor, name) in [
            (enum_edit.len(), "Equal"),
            (enum_edit.find("is_eq;").unwrap() + 1, "is_eq"),
        ] {
            assert!(
                engine
                    .projected_members_at(&enumeration.snapshot_id, uri, cursor)
                    .unwrap()
                    .unwrap()
                    .any(|member| member.name == name)
            );
        }

        // Keep Cargo inputs and the advertised semantic hash unchanged. Even
        // a self-consistent storage trailer cannot authorize altered bindings.
        let path =
            crate::rust_interop::projection::referenced_payload(&root.join(".trn/dependencies"));
        let bytes = fs::read(&path).unwrap();
        let mut artifact: serde_json::Value =
            serde_json::from_slice(&bytes[..bytes.len() - 32]).unwrap();
        artifact["native_build_identity"] = "different-build".into();
        let mut bytes = serde_json::to_vec(&artifact).unwrap();
        bytes.extend_from_slice(&sha2::Sha256::digest(&bytes));
        fs::write(path, bytes).unwrap();
        for (text, prior) in [(pending.as_str(), &recovered), (source, &checked)] {
            let reopened = open(engine, text);
            assert_ne!(reopened.snapshot_id, prior.snapshot_id);
            assert_eq!(reopened.dependency_projection, Availability::Invalid);
            assert!(signature(engine, &reopened).is_none());
        }
    }

    fn assert_recovered_dependency_signatures(mut query: impl FnMut(&str) -> serde_json::Value) {
        let broken = "namespace app\nfrom /deps/reqwest/blocking import\n    get as fetch\nfunction main;\n    response = fetch; mistyped = unresolved,";
        let signature = query(broken);
        assert_eq!(signature["checked"], false, "{signature}");
        assert!(
            signature["label"].as_str().unwrap().starts_with("fetch("),
            "{signature}"
        );
        assert!(signature["active_parameter"].is_null(), "{signature}");
        assert!(
            signature["documentation"]
                .as_str()
                .unwrap()
                .contains("blocking::get"),
            "{signature}"
        );

        let ambiguous = broken.replace(
            "    get as fetch",
            "    get as fetch\nfrom /deps/http import StatusCode as fetch",
        );
        for source in [
            ambiguous.clone(),
            ambiguous.replace(
                "function main;",
                "function fetch; value int\n    print; value\nfunction main;",
            ),
            broken
                .replace("get as fetch", "not_published as fetch")
                .replace(
                    "function main;",
                    "function fetch; value int\n    print; value\nfunction main;",
                ),
        ] {
            assert!(query(&source).is_null(), "{source}");
        }
    }

    #[test]
    fn testing_snapshot_requires_exactly_one_manifest_tier() {
        let directory = TemporaryDirectory::new("tooling-test-tier");
        let root = directory.path();
        for path in ["src", "checks", "tests/integration"] {
            fs::create_dir_all(root.join(path)).unwrap();
        }
        let input = |path: &str, text: &str| SourceInput {
            uri: path_uri(&root.join(path)),
            text: text.to_owned(),
        };
        let manifest = input(
            "package.toml",
            concat!(
                "package = 'example'\n[namespaces]\napp = 'src'\n",
                "[testing]\nunit = 'checks'\n[testing.profile]\nname = 'unit-profile'\n",
            ),
        );
        let production = input("src/main.trn", "namespace app\nfunction main;\n");
        let test = input(
            "checks/case.trn",
            "namespace app\nfunction test-overlay;\n    _ = answer;\n",
        );
        let other = input(
            "tests/integration/case.trn",
            "namespace other\nfunction test-other;\n",
        );
        // Neither a supplied overlay nor an unrelated tier may require readable disk text.
        fs::write(root.join("checks/case.trn"), [0xff]).unwrap();
        fs::write(root.join("tests/integration/case.trn"), [0xff]).unwrap();
        fs::write(
            root.join("checks/helper.trn"),
            "namespace app\nfunction answer int;\n    return 42\n",
        )
        .unwrap();
        let mut engine = ToolingEngine::default();
        let options = SnapshotOptions {
            semantic: true,
            testing: true,
            ..SnapshotOptions::default()
        };
        let snapshot = engine
            .open_snapshot(
                vec![production.clone(), test.clone()],
                Some(manifest.clone()),
                None,
                options.clone(),
            )
            .unwrap();
        assert_eq!(snapshot.profile, "unit-profile");
        let Availability::Known(definition) = engine
            .definition(
                &snapshot.snapshot_id,
                &test.uri,
                test.text.find("answer").unwrap(),
            )
            .unwrap()
        else {
            panic!("test overlay must see the unopened helper in its own tier");
        };
        assert_eq!(definition.uri, path_uri(&root.join("checks/helper.trn")));
        for (sources, message) in [
            (
                vec![production.clone(), test, other],
                "outside the composed package graph",
            ),
            (
                vec![production],
                "requires a source in a configured test tier",
            ),
        ] {
            let error = engine
                .open_snapshot(sources, Some(manifest.clone()), None, options.clone())
                .unwrap_err();
            assert_eq!(error.code, "invalid-manifest");
            assert!(error.message.contains(message), "{error:?}");
        }
    }

    #[test]
    fn unsaved_library_graph_resolves_authored_references() {
        let directory = TemporaryDirectory::new("terrane-library-overlay");
        let app = directory.path().join("app");
        let library = directory.path().join("library");
        fs::create_dir_all(app.join("src")).unwrap();
        fs::create_dir_all(library.join("src")).unwrap();
        fs::write(
            app.join("package.toml"),
            "package = \"example.app\"\nprelude = false\n[namespaces]\napp = \"src\"\n",
        )
        .unwrap();
        fs::write(
            library.join("package.toml"),
            "package = \"example/lib\"\nartifact = \"library\"\nprelude = false\n[namespaces]\n\"example/lib\" = \"src\"\n",
        )
        .unwrap();
        fs::write(
            library.join("src/library.trn"),
            "namespace example/lib\nconstant answer = 42\n",
        )
        .unwrap();
        let manifest = "package = \"example.app\"\nprelude = false\n[namespaces]\napp = \"src\"\n[terrane-dependencies.example]\nlib.path = \"../library\"\n";
        let main = "namespace app\nfrom /example/lib import answer\nfunction main;\n    _ = answer\n    _ = unsaved\n";
        let extra = "namespace app\nconstant unsaved = 1\n";
        let mut engine = ToolingEngine::default();
        let snapshot = engine
            .open_snapshot(
                vec![
                    SourceInput {
                        uri: format!("file://{}", app.join("src/main.trn").display()),
                        text: main.to_owned(),
                    },
                    SourceInput {
                        uri: format!("file://{}", app.join("src/unsaved.trn").display()),
                        text: extra.to_owned(),
                    },
                ],
                Some(SourceInput {
                    uri: format!("file://{}", app.join("package.toml").display()),
                    text: manifest.to_owned(),
                }),
                None,
                SnapshotOptions {
                    semantic: true,
                    ..SnapshotOptions::default()
                },
            )
            .expect("snapshot uses unsaved package inputs");
        let diagnostics = engine
            .syntax(
                &snapshot.snapshot_id,
                &format!("file://{}", app.join("src/main.trn").display()),
                None,
            )
            .unwrap()
            .diagnostics;
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        let Availability::Known(answer) = engine
            .definition(
                &snapshot.snapshot_id,
                &format!("file://{}", app.join("src/main.trn").display()),
                main.rfind("answer").unwrap() + 1,
            )
            .unwrap()
        else {
            panic!("library declaration resolves through the unsaved manifest");
        };
        assert_eq!(
            answer.uri,
            format!("file://{}", library.join("src/library.trn").display())
        );
        let Availability::Known(unsaved) = engine
            .definition(
                &snapshot.snapshot_id,
                &format!("file://{}", app.join("src/main.trn").display()),
                main.rfind("unsaved").unwrap() + 1,
            )
            .unwrap()
        else {
            panic!("unsaved source declaration resolves");
        };
        assert_eq!(
            unsaved.uri,
            format!("file://{}", app.join("src/unsaved.trn").display())
        );
    }
}
