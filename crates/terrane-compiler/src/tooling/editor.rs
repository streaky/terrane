//! The LSP already discovers the complete graph to decide which overlays belong
//! to a request. Bind those overlays to that capture, not a second disk load.

use super::{
    ComposedSources, EditorSource, Package, ParsedDocument, ParsedSyntax, ProtocolError,
    SnapshotMetadata, SnapshotOptions, SourceInput, ToolingEngine, path_uri, snapshot_hash,
};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};

/// One immutable discovery pass. The manifest bytes used for authorization and
/// snapshot identity are the bytes that produced the package.
pub struct EditorPackage {
    package: Package,
    manifest: SourceInput,
}

impl EditorPackage {
    /// # Errors
    /// Reports package loading or canonicalization failures.
    pub fn load(manifest: &Path) -> Result<Self, ProtocolError> {
        let manifest = manifest
            .canonicalize()
            .map_err(|e| io_error(manifest, &e))?;
        let (mut package, text) = crate::package::load_editor_graph(&manifest).map_err(invalid)?;
        for unit in &mut package.units {
            unit.source
                .canonicalize_path()
                .map_err(|e| io_error(unit.source.path(), &e))?;
        }
        Ok(Self {
            package,
            manifest: SourceInput {
                uri: path_uri(&manifest),
                text,
            },
        })
    }

    #[must_use]
    pub fn package(&self) -> &Package {
        &self.package
    }

    #[must_use]
    pub fn manifest(&self) -> &SourceInput {
        &self.manifest
    }

    fn bind(
        &mut self,
        overlays: Vec<EditorSource>,
        testing: bool,
    ) -> Result<Vec<EditorSource>, ProtocolError> {
        let mut sources = BTreeMap::new();
        let mut uris = HashMap::new();
        for EditorSource { uri, mut source } in overlays {
            source
                .canonicalize_path()
                .map_err(|e| io_error(source.path(), &e))?;
            let path = source.path().to_owned();
            uris.insert(path.clone(), uri);
            if sources.insert(path, source).is_some() {
                return Err(ProtocolError::new(
                    "invalid-request",
                    "duplicate overlay path",
                ));
            }
        }
        if testing {
            crate::testing::attach_tooling_tier(&mut self.package, &mut sources)
                .map_err(invalid)?;
        }
        crate::package::overlay_tooling_sources(&mut self.package, sources).map_err(invalid)?;
        let mut inputs = self
            .package
            .units
            .iter()
            .map(|unit| {
                let source = unit.source.clone();
                let uri = uris
                    .remove(source.path())
                    .unwrap_or_else(|| path_uri(source.path()));
                EditorSource { uri, source }
            })
            .collect::<Vec<_>>();
        inputs.sort_unstable_by(|a, b| a.uri.cmp(&b.uri));
        Ok(inputs)
    }
}

fn io_error(path: &Path, error: &std::io::Error) -> ProtocolError {
    ProtocolError::new("package-io", format!("{}: {error}", path.display()))
}

fn invalid(errors: Vec<crate::package::PackageLoadError>) -> ProtocolError {
    ProtocolError::new(
        "invalid-package",
        errors
            .into_iter()
            .map(|error| {
                format!(
                    "{}: {}",
                    error.source.path().display(),
                    error.diagnostic.message
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    )
}

// Spans embed a graph-local file ID. Only share lossless syntax if that ID,
// spelling and exact input bytes match. Never inherit provenance or leases.
type ParseSlot = Arc<Mutex<Weak<ParsedSyntax>>>;

/// Live dependency syntax shared by one editor session. Neither expired trees
/// nor a history of previous edits are retained by the registry.
#[derive(Debug, Default)]
pub struct EditorWorkspace {
    syntax: Mutex<HashMap<(PathBuf, u32), ParseSlot>>,
}

impl EditorWorkspace {
    fn dependency_slots(&self, package: &Package) -> HashMap<u32, ParseSlot> {
        let mut registry = self.syntax.lock().expect("editor syntax registry");
        registry.retain(|_, slot| {
            Arc::strong_count(slot) > 1 || slot.lock().expect("syntax slot").strong_count() > 0
        });
        package
            .units
            .iter()
            .filter_map(|unit| {
                let id = unit.source.id();
                let slot = if package.library_source_ids.contains(&id)
                    || package.artifact == crate::package::ArtifactKind::Library
                {
                    registry
                        .entry((unit.source.path().to_owned(), id))
                        .or_default()
                } else {
                    return None;
                };
                Some((id, slot.clone()))
            })
            .collect()
    }

    /// Open an already discovered package, with one parse per distinct source.
    /// # Errors
    /// Returns the same input and preparation errors as explicit snapshots.
    /// # Panics
    /// Panics if an editor syntax lock is poisoned.
    pub fn open(
        &self,
        engine: &mut ToolingEngine,
        overlays: Vec<EditorSource>,
        capture: Option<EditorPackage>,
        options: SnapshotOptions,
        mut progress: impl FnMut(&'static str),
    ) -> Result<SnapshotMetadata, ProtocolError> {
        let Some(mut capture) = capture else {
            return engine
                .open_editor_snapshot_with_progress(overlays, None, None, options, progress);
        };
        let _shared = crate::shared_cache::preparation_scope();
        if options.target != "host" {
            return Err(ProtocolError::new(
                "unsupported-target",
                "source intelligence currently supports only the host target",
            ));
        }
        let sources = capture.bind(overlays, options.testing)?;
        if sources.is_empty() || sources.windows(2).any(|pair| pair[0].uri == pair[1].uri) {
            return Err(ProtocolError::new(
                "invalid-request",
                "expected distinct package sources",
            ));
        }
        let EditorPackage { package, manifest } = capture;
        let id = snapshot_hash(&sources, Some(&manifest), None, &options);
        let previous = engine
            .snapshot_order
            .iter()
            .rev()
            .filter_map(|id| engine.snapshots.get(id))
            .find(|snapshot| snapshot.documents.contains_key(&sources[0].uri))
            .cloned();
        progress("parsing");
        let slots = self.dependency_slots(&package);
        let work = sources.iter().map(|input| input.text().len()).sum();
        let parsed = crate::semantics::parallel::map_ordered(sources.into_iter(), work, |input| {
            let EditorSource { uri, source } = input;
            let mut slot = slots
                .get(&source.id())
                .map(|slot| slot.lock().expect("syntax slot"));
            let document = ParsedDocument::reuse(previous.as_deref(), &uri, &source)
                .or_else(|| {
                    let syntax = slot.as_ref()?.upgrade()?;
                    (syntax.identity.uri == uri && syntax.text.as_ref() == source.text()).then(
                        || ParsedDocument {
                            source: source.clone(),
                            syntax,
                            diagnostics: Vec::new(),
                        },
                    )
                })
                .unwrap_or_else(|| ParsedDocument::parse(source, uri.clone(), false));
            if let Some(slot) = &mut slot
                && document.diagnostics.is_empty()
            {
                **slot = Arc::downgrade(&document.syntax);
            }
            (uri, document)
        });
        engine.check_composed(
            ComposedSources {
                id,
                documents: parsed.into_iter().collect(),
                package,
                manifest: Some(manifest),
                lock: None,
                options,
            },
            previous.as_deref(),
            progress,
        )
    }
}
