use super::{Analysis, GeneratedRustResponse, SnapshotInputs, snapshot_inputs};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use terrane_compiler::tooling::{
    Availability, DiagnosticProjection, SnapshotOptions, SourceInput, ToolingEngine,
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
            // package_snapshot_inputs supplies the canonical manifest URI, not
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

pub(super) fn snapshot(
    uri: &Uri,
    text: &Arc<str>,
    overlays: &HashMap<Uri, Arc<str>>,
    tooling: &Mutex<ToolingEngine>,
    execution: &ConsumerExecution,
) -> Analysis {
    let uri_text = uri.to_string();
    {
        let tooling = tooling.lock().expect("tooling engine lock");
        if let Some(metadata) = tooling.generated_source_snapshot(&uri_text, text) {
            let diagnostics = tooling
                .editor_diagnostics(&metadata.snapshot_id, &uri_text)
                .expect("retained generated source");
            return Analysis {
                snapshot_id: metadata.snapshot_id,
                source_texts: HashMap::new(),
                diagnostics,
            };
        }
    }
    let SnapshotInputs {
        sources,
        manifest,
        testing,
        source_texts,
    } = snapshot_inputs(uri, text, overlays);
    let trusted = execution.allows(manifest.as_ref());
    let mut tooling = tooling.lock().expect("tooling engine lock");
    let metadata = match tooling.open_editor_snapshot(
        sources,
        manifest,
        None,
        SnapshotOptions {
            semantic: true,
            allow_consumer_execution: trusted,
            testing,
            ..SnapshotOptions::default()
        },
    ) {
        Ok(metadata) => metadata,
        Err(error) => {
            return Analysis {
                snapshot_id: String::new(),
                source_texts,
                diagnostics: vec![DiagnosticProjection {
                    severity: "error".to_owned(),
                    code: "S2060".to_owned(),
                    message: format!("{}: {}", error.code, error.message),
                    span: None,
                    help: None,
                }],
            };
        }
    };
    let diagnostics = tooling
        .editor_diagnostics(&metadata.snapshot_id, &uri_text)
        .expect("opened source belongs to its snapshot");
    Analysis {
        snapshot_id: metadata.snapshot_id,
        source_texts,
        diagnostics,
    }
}

pub(super) fn generated_rust(
    uri: &Uri,
    text: &Arc<str>,
    overlays: &HashMap<Uri, Arc<str>>,
    tooling: &Mutex<ToolingEngine>,
    execution: &ConsumerExecution,
    offset: usize,
) -> Option<GeneratedRustResponse> {
    let uri_text = uri.to_string();
    let SnapshotInputs {
        sources,
        manifest,
        testing,
        ..
    } = snapshot_inputs(uri, text, overlays);
    let trusted = execution.allows(manifest.as_ref());
    let mut tooling = tooling.lock().expect("tooling engine lock");
    let metadata = tooling
        .open_editor_snapshot(
            sources,
            manifest,
            None,
            SnapshotOptions {
                semantic: true,
                generated: true,
                allow_consumer_execution: trusted,
                testing,
                ..SnapshotOptions::default()
            },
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
