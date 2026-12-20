use super::diagnostic_origins::{DiagnosticOrigins, prefix_external};
use super::{
    DiagnosticProjection, ParsedDocument, ProtocolError, Snapshot, hash_text, project_diagnostic,
};
use crate::{CompilationFailure, Diagnostic, Package, SourceFile, Span};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// Each engine owns a separate namespace, so collection cannot invalidate a
/// different editor process using the same package and generated content.
#[derive(Debug)]
pub(super) struct PublishedSources {
    session: String,
    roots: BTreeSet<PathBuf>,
    files: BTreeMap<PathBuf, String>,
    declarations: crate::compiler::ToolingDeclarations,
}

impl PublishedSources {
    pub(super) fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        Self {
            session: format!(
                "session-{}-{timestamp}-{}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ),
            roots: BTreeSet::new(),
            files: BTreeMap::new(),
            declarations: crate::compiler::ToolingDeclarations::default(),
        }
    }

    fn publish(
        &mut self,
        package: &Package,
        target: &Path,
        text: &str,
        digest: String,
    ) -> Result<(), CompilationFailure> {
        let root = package
            .root
            .join(".trn/editor-generated")
            .join(&self.session);
        if !self.roots.contains(&root) {
            ensure_parent(package, &root)?;
            // Reserve a new namespace, never adopt somebody else's directory.
            std::fs::create_dir(&root).map_err(|error| {
                failure(
                    package,
                    format!("cannot reserve editor output session: {error}"),
                )
            })?;
            self.roots.insert(root);
        }
        publish(package, target, text)?;
        self.files.insert(target.to_path_buf(), digest);
        Ok(())
    }

    pub(super) fn owns(&self, path: &Path) -> bool {
        self.files.contains_key(path)
    }

    pub(super) fn collect(&mut self, retained: &BTreeSet<PathBuf>) {
        if retained.is_empty() {
            self.declarations = crate::compiler::ToolingDeclarations::default();
        }
        self.files.retain(|path, expected_hash| {
            if retained.contains(path) {
                return true;
            }
            let Some(root) = self.roots.iter().find(|root| path.starts_with(root)) else {
                return false;
            };
            // Never traverse replaced ancestors, unlink modified user contents,
            // or recursively remove untracked files.
            if path.ancestors().any(|ancestor| {
                std::fs::symlink_metadata(ancestor)
                    .is_ok_and(|metadata| metadata.file_type().is_symlink())
            }) {
                return false;
            }
            if std::fs::read_to_string(path).is_ok_and(|text| hash_text(&text) == *expected_hash) {
                let _ = std::fs::remove_file(path);
            }
            let mut parent = path.parent();
            while let Some(directory) = parent {
                if !directory.starts_with(root) || std::fs::remove_dir(directory).is_err() {
                    break;
                }
                parent = directory.parent();
            }
            false
        });
        self.roots.retain(|root| {
            if root.ancestors().any(|ancestor| {
                std::fs::symlink_metadata(ancestor)
                    .is_ok_and(|metadata| metadata.file_type().is_symlink())
            }) {
                return false;
            }
            // Only remove empty directories, never other processes' sessions.
            let _ = std::fs::remove_dir(root);
            root.exists()
        });
    }
}

impl Drop for PublishedSources {
    fn drop(&mut self) {
        self.collect(&BTreeSet::new());
    }
}

/// Prepare against overlay declarations, with an isolated, content-addressed
/// source location that ordinary editors can open without a virtual-file plugin.
pub(super) fn prepare(
    package: &Package,
    trusted: bool,
    mut published: Option<&mut PublishedSources>,
) -> Result<Option<Package>, CompilationFailure> {
    let declarations = published.as_mut().map(|state| &mut state.declarations);
    let Some(mut expanded) =
        crate::compiler::prepare_tooling_consumers(package, trusted, declarations)?
    else {
        return Ok(None);
    };
    for unit in &mut expanded.units[package.units.len()..] {
        let suffix = unit
            .relative_path
            .strip_prefix(".trn/generated")
            .expect("generated prefix");
        let digest = hash_text(unit.source.text());
        let relative = Path::new(".trn/editor-generated")
            .join(
                published
                    .as_ref()
                    .map_or("preview", |state| state.session.as_str()),
            )
            .join(&digest[7..])
            .join(suffix);
        let absolute = package.root.join(&relative);
        let absolute = if let Some(state) = published.as_mut() {
            state.publish(package, &absolute, unit.source.text(), digest)?;
            absolute.canonicalize().map_err(|error| {
                failure(
                    package,
                    format!("cannot resolve editor-generated source: {error}"),
                )
            })?
        } else {
            absolute
        };
        unit.source.set_path(absolute);
        unit.relative_path = relative;
    }
    Ok(Some(expanded))
}

fn ensure_parent(package: &Package, target: &Path) -> Result<(), CompilationFailure> {
    let relative = target
        .strip_prefix(&package.root)
        .expect("editor output belongs to package");
    let mut directory = package.root.clone();
    for component in relative
        .parent()
        .expect("editor source parent")
        .components()
    {
        directory.push(component);
        match std::fs::symlink_metadata(&directory) {
            Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
            Ok(_) => {
                return Err(failure(
                    package,
                    format!(
                        "editor-generated directory `{}` is not an owned directory",
                        directory.display()
                    ),
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                std::fs::create_dir(&directory).map_err(|error| {
                    failure(
                        package,
                        format!("cannot create editor-generated directory: {error}"),
                    )
                })?;
            }
            Err(error) => {
                return Err(failure(
                    package,
                    format!("cannot inspect editor-generated directory: {error}"),
                ));
            }
        }
    }
    Ok(())
}

fn publish(package: &Package, target: &Path, text: &str) -> Result<(), CompilationFailure> {
    ensure_parent(package, target)?;
    if std::fs::symlink_metadata(target).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(failure(
            package,
            "editor-generated source is a symbolic link".to_owned(),
        ));
    }
    crate::native_build::write_if_changed(target, text.as_bytes()).map_err(|error| {
        failure(
            package,
            format!("cannot publish editor-generated source: {error}"),
        )
    })
}

fn failure(package: &Package, message: String) -> CompilationFailure {
    let source = package.units.first().map_or_else(
        || {
            SourceFile::new(
                0,
                package.root.join(crate::MANIFEST_FILE_NAME),
                String::new(),
            )
        },
        |unit| unit.source.clone(),
    );
    let diagnostic = Diagnostic::error("S2060", message, Span::new(source.id(), 0, 0));
    CompilationFailure::new(source, vec![diagnostic])
}

/// Package composition owns file IDs. Rebind overlay trees when dependency
/// composition assigned a different ID, and expose dependency/generated units
/// omitted by an explicit-source caller so navigation has real documents.
pub(super) fn synchronize_documents(
    units: &mut [crate::SourceUnit],
    documents: &mut BTreeMap<String, ParsedDocument>,
    previous: Option<&Snapshot>,
) {
    // Preserve URI order for aliases, but resolve each spelling only once.
    let mut by_path = HashMap::<PathBuf, Vec<&mut ParsedDocument>>::new();
    for document in documents.values_mut() {
        if document.identity.uri.starts_with("file://") {
            by_path
                .entry(super::canonical_path(document.source.path()))
                .or_default()
                .push(document);
        }
    }
    let mut missing = Vec::new();
    for unit in units {
        let canonical = super::canonical_path(unit.source.path());
        if let Some(document) = by_path.get_mut(&canonical).and_then(|aliases| {
            aliases
                .iter_mut()
                .find(|document| document.source.text() == unit.source.text())
        }) {
            document
                .source
                .package_lease
                .clone_from(&unit.source.package_lease);
            if document.source.id() == unit.source.id() {
                unit.source = document.source.clone();
                continue;
            }
            unit.source = document.source.clone().with_id(unit.source.id());
            let lexed = crate::lexer::lex_recovering(&unit.source);
            let parsed = crate::parser::parse(&unit.source, lexed.lexed);
            document.tree = parsed.tree.into();
            document.diagnostics = lexed.diagnostics;
            document.diagnostics.extend(parsed.diagnostics);
            document.source = unit.source.clone();
            continue;
        }
        if canonical != unit.source.path() {
            unit.source.set_path(canonical);
        }
        missing.push(&unit.source);
    }
    for source in missing {
        insert_document(documents, source, previous);
    }
}

pub(super) fn insert_document(
    documents: &mut BTreeMap<String, ParsedDocument>,
    source: &SourceFile,
    previous: Option<&Snapshot>,
) {
    let uri = super::path_uri(source.path());
    let document = ParsedDocument::reuse(previous, &uri, source.id(), source.text())
        .unwrap_or_else(|| ParsedDocument::parse(source.clone(), uri.clone(), false));
    documents.insert(uri, document);
}

pub(super) fn record_failure(
    documents: &mut BTreeMap<String, ParsedDocument>,
    package: &Package,
    mut failure: CompilationFailure,
) -> Option<DiagnosticProjection> {
    let fallback = package
        .units
        .first()
        .map(|unit| super::path_uri(unit.source.path()))
        .filter(|uri| documents.contains_key(uri))
        .or_else(|| documents.keys().next().cloned());
    let located = failure.drain_located_diagnostics();
    let mut fallback_index = None;
    let mut origins = DiagnosticOrigins::new(documents.iter_mut().enumerate().map(
        |(index, (uri, document))| {
            if fallback.as_ref() == Some(uri) {
                fallback_index = Some(index);
            }
            let source = &document.source;
            (source.path(), (source, &mut document.diagnostics))
        },
    ));
    let mut blocker = None;
    for (source, mut diagnostic) in located {
        // File IDs are local to one composed graph. Match the diagnostic's
        // source path before trying to project its span into a document.
        let (target, path) = origins.find(source.path());
        if blocker.is_none() && super::is_error(&diagnostic) {
            blocker = Some(super::project_analysis_blocker(
                &package.root,
                path,
                &diagnostic,
            ));
        }
        let index = if let Some(index) = target {
            index
        } else if let Some(index) = fallback_index {
            prefix_external(path, &diagnostic.code, &mut diagnostic.message);
            index
        } else {
            continue;
        };
        let (document, diagnostics) = origins.target_mut(index);
        diagnostic.primary = diagnostic.primary.map(|span| {
            if target.is_some()
                && span.file == source.id()
                && (std::ptr::eq(source.text(), document.text())
                    || source.text() == document.text())
            {
                Span::new(document.id(), span.start, span.end)
            } else {
                Span::new(document.id(), 0, 0)
            }
        });
        diagnostics.push(diagnostic);
    }
    blocker
}

pub(super) fn snapshot_identity(
    base: &str,
    documents: &BTreeMap<String, ParsedDocument>,
) -> Result<String, ProtocolError> {
    let sources: Vec<_> = documents
        .values()
        .map(|document| &document.identity)
        .collect();
    let diagnostics: Vec<DiagnosticProjection> = documents
        .values()
        .flat_map(|document| document.diagnostics.iter().map(project_diagnostic))
        .collect();
    super::hash_json(&(base, sources, diagnostics))
}
