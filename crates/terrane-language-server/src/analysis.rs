use super::{Analysis, GeneratedRustResponse, SnapshotInputs, snapshot_inputs, status::Readiness};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use terrane_compiler::tooling::{
    Availability, DiagnosticProjection, EditorPackage, EditorWorkspace, ProtocolError,
    SnapshotOptions, SourceInput, ToolingEngine,
};
use tower_lsp_server::ls_types::{InitializeParams, Uri};

//# SECURITY-BEGIN [editor.workspace-consumers]
#[derive(Clone, Debug, Default)]
pub(super) enum ConsumerExecution {
    #[default]
    Disabled,
    Enabled,
    Workspace(Arc<[PathBuf]>),
}

impl ConsumerExecution {
    pub(super) fn from_client(params: &InitializeParams) -> Self {
        let Some(option) = params
            .initialization_options
            .as_ref()
            .and_then(|options| options.get("allowConsumerExecution"))
        else {
            return Self::Disabled;
        };
        if option.as_bool() == Some(true) {
            return Self::Enabled;
        }
        if option.as_str() != Some("workspace") {
            return Self::Disabled;
        }

        // Freeze the grant at initialization. Adding a checkout for navigation
        // must not authorize execution of that checkout's package tools.
        let directory = |uri: &Uri| {
            uri.to_file_path()?
                .canonicalize()
                .ok()
                .filter(|path| path.is_dir())
        };
        #[expect(
            deprecated,
            reason = "clients without workspaceFolders still send rootUri"
        )]
        let roots = match &params.workspace_folders {
            Some(folders) => folders
                .iter()
                .filter_map(|folder| directory(&folder.uri))
                .collect(),
            None => params.root_uri.iter().filter_map(directory).collect(),
        };
        Self::Workspace(roots)
    }

    fn allows(&self, manifest: Option<&SourceInput>) -> bool {
        match self {
            Self::Disabled => false,
            Self::Enabled => true,
            // EditorPackage supplies the canonical manifest URI, not
            // the client's potentially symlinked spelling of the open document.
            Self::Workspace(roots) => manifest
                .and_then(|source| source.uri.parse::<Uri>().ok())
                .is_some_and(|uri| {
                    uri.to_file_path()
                        .is_some_and(|path| roots.iter().any(|root| path.starts_with(root)))
                }),
        }
    }
}
//# SECURITY-END [editor.workspace-consumers]

impl super::Backend {
    /// Remain current across unrelated edits without accepting a newly
    /// opened alias for a previously unopened input. Canonical path lookup
    /// belongs on the preparation worker, outside the document lock.
    pub(super) fn validated_revision(
        &self,
        revision: usize,
        overlays: &HashMap<Uri, Arc<str>>,
        analysis: &Analysis,
    ) -> usize {
        use std::sync::atomic::Ordering;
        if revision == self.overlay_revision.load(Ordering::Relaxed) {
            return revision;
        }
        let Some(view) = &analysis.view else {
            return revision;
        };
        let current = self.documents.blocking_read();
        let now = self.overlay_revision.load(Ordering::Relaxed);
        for (uri, text) in overlays {
            if !current
                .get(uri)
                .is_some_and(|doc| Arc::ptr_eq(text, &doc.text))
                && view
                    .exact_snapshot_source(&analysis.snapshot_id, uri.as_str())
                    .is_some()
            {
                return revision;
            }
        }
        let opened: Vec<_> = current
            .keys()
            .filter(|uri| !overlays.contains_key(*uri))
            .cloned()
            .collect();
        drop(current);
        for uri in opened {
            if view
                .snapshot_source(&analysis.snapshot_id, uri.as_str())
                .is_ok()
            {
                return revision;
            }
        }
        now
    }
}

pub(super) fn snapshot(
    uri: &Uri,
    text: &Arc<str>,
    overlays: &HashMap<Uri, Arc<str>>,
    tooling: &mut ToolingEngine,
    workspace: &EditorWorkspace,
    execution: &ConsumerExecution,
    readiness: &Readiness,
) -> Analysis {
    let uri_text = uri.to_string();
    readiness.phase("loading-package");
    if let Some(metadata) = tooling.generated_source_snapshot(&uri_text, text) {
        let diagnostics = tooling
            .editor_diagnostics(&metadata.snapshot_id, &uri_text)
            .expect("retained generated source");
        return Analysis {
            generated_source: true,
            view: tooling.query_view(&metadata.snapshot_id).ok(),
            status: tooling.analysis_status(&metadata.snapshot_id),
            snapshot_id: metadata.snapshot_id,
            source_texts: HashMap::new(),
            diagnostics,
        };
    }
    let SnapshotInputs {
        sources,
        package,
        testing,
        source_texts,
    } = match snapshot_inputs(uri, text, overlays) {
        Ok(inputs) => inputs,
        Err(error) => return failed_analysis(error, HashMap::new()),
    };
    let trusted = execution.allows(package.as_ref().map(EditorPackage::manifest));
    readiness.phase("waiting-for-compiler");
    let metadata = match workspace.open(
        tooling,
        sources,
        package,
        SnapshotOptions {
            semantic: true,
            allow_consumer_execution: trusted,
            testing,
            ..SnapshotOptions::default()
        },
        |phase| readiness.phase(phase),
    ) {
        Ok(metadata) => metadata,
        Err(error) => return failed_analysis(error, source_texts),
    };
    let diagnostics = tooling
        .editor_diagnostics(&metadata.snapshot_id, &uri_text)
        .expect("opened source belongs to its snapshot");
    Analysis {
        generated_source: false,
        view: tooling.query_view(&metadata.snapshot_id).ok(),
        status: tooling.analysis_status(&metadata.snapshot_id),
        snapshot_id: metadata.snapshot_id,
        source_texts,
        diagnostics,
    }
}

fn failed_analysis(error: ProtocolError, source_texts: HashMap<Uri, Arc<str>>) -> Analysis {
    Analysis {
        generated_source: false,
        view: None,
        snapshot_id: String::new(),
        source_texts,
        diagnostics: vec![DiagnosticProjection {
            severity: "error".to_owned(),
            code: "S2060".to_owned(),
            message: format!("{}: {}", error.code, error.message),
            span: None,
            help: None,
        }],
        status: Err(error),
    }
}

pub(super) fn generated_rust(
    uri: &Uri,
    text: &Arc<str>,
    overlays: &HashMap<Uri, Arc<str>>,
    tooling: &mut ToolingEngine,
    workspace: &EditorWorkspace,
    execution: &ConsumerExecution,
    offset: usize,
) -> Option<GeneratedRustResponse> {
    let uri_text = uri.to_string();
    let SnapshotInputs {
        sources,
        package,
        testing,
        ..
    } = snapshot_inputs(uri, text, overlays).ok()?;
    let trusted = execution.allows(package.as_ref().map(EditorPackage::manifest));
    let metadata = workspace
        .open(
            tooling,
            sources,
            package,
            SnapshotOptions {
                semantic: true,
                generated: true,
                allow_consumer_execution: trusted,
                testing,
                ..SnapshotOptions::default()
            },
            |_| {},
        )
        .ok()?;
    let response = tooling
        .locate(&metadata.snapshot_id, &uri_text, offset)
        .ok()
        .flatten()
        .map(|object| {
            let availability = if let Availability::Known(build_id) = &metadata.build_id {
                tooling
                    .generated_rust(
                        &metadata.snapshot_id,
                        &uri_text,
                        object.syntax_node_id,
                        build_id,
                    )
                    .unwrap_or(Availability::Unresolved)
            } else {
                Availability::NotYetAnalyzed
            };
            GeneratedRustResponse { availability }
        });
    let _ = tooling.close_snapshot(&metadata.snapshot_id);
    response
}
