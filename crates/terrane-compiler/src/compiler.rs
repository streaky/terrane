use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(crate) mod cache;
mod emission_demand;
use crate::{
    AuthoredRustModule, Diagnostic, Package, RustDependency, ScalarType, SourceFile, Span,
    compilation_progress::Timing,
    rust_ir::{RenderedFile, SourceAssociation},
    semantics::{self, SymbolKind, ValueType},
    testing::{TestCase, TestPackage, TestTier, TestTierDiscovery},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize)]
pub enum DebugBuild {
    #[default]
    Disabled,
    ExternalSources,
    EmbeddedSources,
    EmbeddedGeneratedSources,
    EmbeddedAllSources,
}

impl DebugBuild {
    fn enabled(self) -> bool {
        self != Self::Disabled
    }

    fn embeds_sources(self) -> bool {
        matches!(self, Self::EmbeddedSources | Self::EmbeddedAllSources)
    }

    fn embeds_generated_sources(self) -> bool {
        matches!(
            self,
            Self::EmbeddedGeneratedSources | Self::EmbeddedAllSources
        )
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "compiler options represent independent validation and emission choices"
)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize)]
pub struct CompilerOptions {
    pub require_canonical_rust: bool,
    pub lint_name_style: bool,
    pub lint_unused_functions: bool,
    pub debug_build: DebugBuild,
    /// Keep generated definitions when a caller will append or link Rust code
    /// that can refer to them outside the compiler's reachability graph.
    pub retain_rust_definitions: bool,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "compilation requirements are independent build facts"
)]
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Compilation {
    pub source: SourceFile,
    pub sources: Vec<SourceFile>,
    pub rust: String,
    /// Human-oriented lowering with runtime bodies elided.
    ///
    /// This is not a compilation artifact and carries no canonical-format guarantee. In
    /// particular, authored module text is embedded for review as authored; use
    /// [`Compilation::rust_files_for`] when canonical-format validation is required.
    pub review_rust: String,
    rendered_rust: crate::rust_ir::RenderedProgram,
    require_canonical_rust: bool,
    entry_span: Span,
    pub requires_platform_support: bool,
    /// Whether emitted code uses Terrane's bundled regex engine.
    pub requires_regex_support: bool,
    pub requires_child_process: bool,
    pub requires_process_signals: bool,
    pub requires_async_runtime: bool,
    pub requires_blocking_runtime: bool,
    pub requires_runtime_sync: bool,
    pub requires_unsafe_code: bool,
    #[serde(with = "cache::warnings")]
    pub warnings: Vec<Diagnostic>,
    pub rust_dependencies: Vec<RustDependency>,
    pub dependency_containment: crate::rust_interop::projection::Containment,
    native_dependency_identity: Option<String>,
    pub(crate) dependency_snapshot:
        Option<std::sync::Arc<crate::native_snapshot::DependencySnapshot>>,
    debug_symbols: Option<crate::debugging::DebugSymbols>,
    authored_rust_modules: Vec<AuthoredRustModule>,
}

fn embedded_authored_rust(modules: &[AuthoredRustModule]) -> String {
    let mut embedded = String::new();
    for module in modules {
        use std::fmt::Write as _;
        if module.source.text().is_empty() {
            writeln!(embedded, "mod {} {{}}", module.name)
                .expect("writing to a string cannot fail");
            continue;
        }
        writeln!(embedded, "mod {} {{", module.name).expect("writing to a string cannot fail");
        let text = module.source.text();
        embedded.push_str(text);
        if !text.ends_with('\n') {
            embedded.push('\n');
        }
        embedded.push_str("}\n");
    }
    embedded
}

fn validate_standalone_rust(
    generated: &RenderedFile,
    modules: &[AuthoredRustModule],
    sources: &[SourceFile],
    fallback_source: &SourceFile,
    fallback_span: Span,
) -> Result<(), CompilationFailure> {
    validate_canonical_rust(
        std::slice::from_ref(generated),
        sources,
        fallback_source,
        fallback_span,
    )?;
    for module in modules {
        // Authored Rust is copied, not formatted. Check its syntax without
        // comparing its layout or comments to the compiler's formatter.
        if let Some((span, error)) = authored_rust_error(&module.source) {
            return Err(CompilationFailure::new(
                module.source.clone(),
                vec![Diagnostic::error(
                    "S1133",
                    format!("authored Rust module cannot be parsed: {error}"),
                    span,
                )],
            ));
        }
    }
    Ok(())
}

fn authored_rust_error(source: &SourceFile) -> Option<(Span, String)> {
    use SyntaxKind::{L_BRACK, L_CURLY, L_PAREN, R_BRACK, R_CURLY, R_PAREN};
    use ra_ap_parser::{Edition, LexedStr, StrStep, SyntaxKind, TopEntryPoint};

    let text = source.text();
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    let base = text.len() - body.len();
    let span = |start, end| Span::new(source.id(), base + start, base + end);
    let edition = Edition::Edition2024;
    let lexed = LexedStr::new(edition, body);

    // Report tokenization failures before grammar recovery, including inside
    // opaque macro token trees. An unmatched opener points to its own byte.
    let mut delimiters = Vec::new();
    for i in 0..lexed.len() {
        let pos = lexed.text_start(i);
        if let Some(msg) = lexed.error(i) {
            return Some((span(pos, pos), msg.to_owned()));
        }
        match lexed.kind(i) {
            SyntaxKind::ERROR => return Some((span(pos, pos), "invalid token".into())),
            SyntaxKind::FRONTMATTER => {
                return Some((span(pos, pos), "unexpected module frontmatter".into()));
            }
            L_BRACK => delimiters.push((R_BRACK, pos)),
            L_CURLY => delimiters.push((R_CURLY, pos)),
            L_PAREN => delimiters.push((R_PAREN, pos)),
            close @ (R_BRACK | R_CURLY | R_PAREN)
                if delimiters.pop().map(|(kind, _)| kind) != Some(close) =>
            {
                return Some((span(pos, pos), "unexpected closing delimiter".into()));
            }
            _ => {}
        }
    }
    if let Some((_, pos)) = delimiters.pop() {
        return Some((span(pos, pos), "unclosed delimiter".into()));
    }

    let parsed = TopEntryPoint::SourceFile.parse(&lexed.to_input(edition));
    let mut error = None;
    lexed.intersperse_trivia(&parsed, &mut |step| {
        if error.is_none()
            && let StrStep::Error { msg, pos } = step
        {
            // Parser positions precede any trivia before the offending token.
            let range = (0..lexed.len())
                .find(|&i| lexed.text_start(i) >= pos && !lexed.kind(i).is_trivia())
                .map_or(body.len()..body.len(), |i| lexed.text_range(i));
            error = Some((span(range.start, range.end), authored_parser_message(msg)));
        }
    });
    error
}

fn authored_parser_message(msg: &str) -> String {
    // The parser's expect() and delimited-list recovery use Debug token names.
    // Leave free-form explanations alone; the source label shows the found token.
    let Some(expected) = msg.strip_prefix("expected ") else {
        return msg.to_owned();
    };
    let spelling = match expected
        .split_once(", got ")
        .map_or(expected, |(kind, _)| kind)
    {
        "IDENT" => "an identifier",
        "STRING" => "a string literal",
        "COMMA" => "`,`",
        "SEMICOLON" => "`;`",
        "COLON" => "`:`",
        "DOT" => "`.`",
        "DOT2" => "`..`",
        "EQ" => "`=`",
        "BANG" => "`!`",
        "PIPE" => "`|`",
        "FAT_ARROW" => "`=>`",
        "L_PAREN" => "`(`",
        "R_PAREN" => "`)`",
        "L_BRACK" => "`[`",
        "R_BRACK" => "`]`",
        "L_CURLY" => "`{`",
        "R_CURLY" => "`}`",
        "R_ANGLE" => "`>`",
        "CONST_KW" => "`const`",
        "IN_KW" => "`in`",
        "MACRO_KW" => "`macro`",
        _ => return msg.to_owned(),
    };
    format!("expected {spelling}")
}

fn compilation_sources(
    semantic: &semantics::SemanticPackage,
    package: &Package,
) -> Vec<SourceFile> {
    semantic
        .units
        .iter()
        .map(|unit| unit.source.clone())
        .chain(
            package
                .authored_rust_modules
                .iter()
                .map(|module| module.source.clone()),
        )
        .collect()
}

impl Compilation {
    /// Resolved lock for custom build harnesses that add their own support crates.
    /// Native applications should use `native_build::prepare_cargo_command`, which
    /// also validates the final graph and local source identities.
    #[must_use]
    pub fn projected_dependency_lock(&self) -> Option<&str> {
        self.dependency_snapshot
            .as_deref()
            .map(|snapshot| snapshot.lock.as_str())
    }

    /// Exact resolved native input identity, including local dependency source contents.
    ///
    /// Native artifact caches must include this even when generated Rust is unchanged.
    #[must_use]
    pub fn native_dependency_identity(&self) -> Option<&str> {
        self.dependency_snapshot
            .as_deref()
            .map(|snapshot| snapshot.build_identity.as_str())
            .or(self.native_dependency_identity.as_deref())
    }

    fn rendered_files_for(
        &self,
        entrypoint: &Path,
    ) -> Result<(Vec<RenderedFile>, usize), RustArtifactError> {
        let mut files = self
            .rendered_rust
            .files(entrypoint)
            .map_err(RustArtifactError::InvalidOutputPath)?;
        let generated_count = files.len();
        if self.authored_rust_modules.is_empty() {
            return Ok((files, generated_count));
        }
        let stem = entrypoint
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| {
                RustArtifactError::InvalidOutputPath(
                    "generated Rust entrypoint must have a UTF-8 file stem".to_owned(),
                )
            })?;
        let directory = entrypoint.parent().unwrap_or_else(|| Path::new(""));
        let authored_directory_name = format!("{stem}.authored");
        let mut declarations = String::new();
        for module in &self.authored_rust_modules {
            use std::fmt::Write as _;
            let relative_path = Path::new(&authored_directory_name).join(&module.relative_path);
            writeln!(
                declarations,
                "#[path = {:?}]\nmod {};",
                relative_path.to_string_lossy(),
                module.name
            )
            .expect("writing to a string cannot fail");
            let output_path = directory.join(&relative_path);
            let path = output_path.to_str().ok_or_else(|| {
                RustArtifactError::InvalidOutputPath(
                    "authored Rust output path must be UTF-8".to_owned(),
                )
            })?;
            files.push(RenderedFile {
                path: path.to_owned(),
                contents: module.source.text().to_owned(),
                associations: vec![SourceAssociation {
                    generated_start: 0,
                    generated_end: module.source.text().len(),
                    source: Span::new(module.source.id(), 0, module.source.text().len()),
                }],
            });
        }
        let entrypoint_path = entrypoint.to_str().ok_or_else(|| {
            RustArtifactError::InvalidOutputPath(
                "generated Rust output path must be valid UTF-8".to_owned(),
            )
        })?;
        let entrypoint_file = files
            .iter_mut()
            .find(|file| file.path == entrypoint_path)
            .expect("rendered program always has an entrypoint");
        for association in &mut entrypoint_file.associations {
            association.generated_start += declarations.len();
            association.generated_end += declarations.len();
        }
        let header_end = self.rendered_rust.header.len();
        entrypoint_file
            .contents
            .insert_str(header_end, &declarations);
        Ok((files, generated_count))
    }

    /// Render the generated program as an entrypoint with an optional support file.
    ///
    /// When runtime or error infrastructure is needed, the entrypoint includes
    /// `<entrypoint-stem>.support.rs`, which lists the program's vendored support crates.
    /// Empty support is omitted together with its include.
    ///
    /// # Errors
    ///
    /// Returns [`RustArtifactError::InvalidOutputPath`] when `entrypoint` cannot derive a UTF-8
    /// support-file path, or [`RustArtifactError::Compilation`] when requested canonical Rust
    /// validation rejects either rendered file.
    pub fn rust_files_for(
        &self,
        entrypoint: &Path,
    ) -> Result<Vec<RenderedFile>, RustArtifactError> {
        let (files, generated_count) = self.rendered_files_for(entrypoint)?;
        if self.require_canonical_rust {
            validate_canonical_rust(
                &files[..generated_count],
                &self.sources,
                &self.source,
                self.entry_span,
            )
            .map_err(RustArtifactError::Compilation)?;
        }
        Ok(files)
    }

    /// Builds final-file debugger metadata for the exact generated Rust paths.
    ///
    /// Returns `None` unless [`CompilerOptions::debug_build`] is enabled.
    ///
    /// # Errors
    ///
    /// Returns [`RustArtifactError::InvalidOutputPath`] when `entrypoint` cannot identify the
    /// generated application and sibling support file.
    pub fn debug_information(
        &self,
        entrypoint: &Path,
    ) -> Result<Option<crate::debugging::DebugInformation>, RustArtifactError> {
        let Some(symbols) = &self.debug_symbols else {
            return Ok(None);
        };
        let (files, _) = self.rendered_files_for(entrypoint)?;
        Ok(Some(symbols.render(&files)))
    }
}

#[derive(Clone, Debug)]
pub struct CompilationFailure {
    source: SourceFile,
    diagnostics: Vec<Diagnostic>,
    mixed_origins: Option<Box<MixedDiagnosticOrigins>>,
}

#[derive(Clone, Debug)]
struct MixedDiagnosticOrigins {
    sources: Vec<SourceFile>,
    /// Zero selects `CompilationFailure::source`; other indices are one-based.
    indices: Vec<usize>,
}

impl MixedDiagnosticOrigins {
    fn source<'a>(&'a self, index: usize, first: &'a SourceFile) -> &'a SourceFile {
        match self.indices[index] {
            0 => first,
            index => &self.sources[index - 1],
        }
    }
}

impl CompilationFailure {
    #[must_use]
    pub fn new(source: SourceFile, diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            source,
            diagnostics,
            mixed_origins: None,
        }
    }

    /// Returns the source and diagnostic in reporting order. Even diagnostics without a
    /// primary span have a source, which may carry only the origin path.
    pub fn located_diagnostics(&self) -> impl Iterator<Item = (&SourceFile, &Diagnostic)> {
        self.diagnostics
            .iter()
            .enumerate()
            .map(|(index, diagnostic)| {
                let source = self
                    .mixed_origins
                    .as_deref()
                    .map_or(&self.source, |origins| origins.source(index, &self.source));
                (source, diagnostic)
            })
    }

    /// Drain diagnostics in reporting order without cloning their source files.
    pub(crate) fn drain_located_diagnostics(
        &mut self,
    ) -> impl Iterator<Item = (&SourceFile, Diagnostic)> {
        let source = &self.source;
        let origins = self.mixed_origins.as_deref();
        self.diagnostics
            .drain(..)
            .enumerate()
            .map(move |(index, diagnostic)| {
                (
                    origins.map_or(source, |origins| origins.source(index, source)),
                    diagnostic,
                )
            })
    }

    /// Pairs a nonempty stream with its origins, creating each source at most once.
    /// Origin keys must be unique within this stream, even when file IDs overlap.
    pub(crate) fn from_diagnostic_sources<K: Copy + Ord>(
        diagnostics: impl IntoIterator<Item = (K, Diagnostic)>,
        mut source_for: impl FnMut(K) -> SourceFile,
    ) -> Self {
        let mut incoming = diagnostics.into_iter();
        let (first, diagnostic) = incoming.next().expect("at least one diagnostic");
        let mut diagnostics = Vec::with_capacity(incoming.size_hint().0 + 1);
        diagnostics.push(diagnostic);
        let mut failure = Self::new(source_for(first), diagnostics);
        let mut indices_by_origin = BTreeMap::new();
        for (origin, diagnostic) in incoming {
            if origin != first || failure.mixed_origins.is_some() {
                let origins = failure.mixed_origins.get_or_insert_with(|| {
                    let mut indices = Vec::with_capacity(failure.diagnostics.capacity());
                    indices.resize(failure.diagnostics.len(), 0);
                    Box::new(MixedDiagnosticOrigins {
                        sources: Vec::new(),
                        indices,
                    })
                });
                let index = if origin == first {
                    0
                } else {
                    *indices_by_origin.entry(origin).or_insert_with(|| {
                        origins.sources.push(source_for(origin));
                        origins.sources.len()
                    })
                };
                origins.indices.push(index);
            }
            failure.diagnostics.push(diagnostic);
        }
        failure
    }
}

#[derive(Clone, Debug)]
pub enum RustArtifactError {
    InvalidOutputPath(String),
    Compilation(CompilationFailure),
}

impl std::ops::Deref for CompilationFailure {
    type Target = [Diagnostic];

    fn deref(&self) -> &Self::Target {
        &self.diagnostics
    }
}

/// Compiles one Terrane source file as an implicit, stable-identity package.
///
/// # Errors
///
/// Returns every source-oriented diagnostic produced by the shared frontend.
pub fn compile(path: impl Into<PathBuf>, text: String) -> Result<Compilation, CompilationFailure> {
    compile_with_options(path, text, CompilerOptions::default())
}

/// Compiles one Terrane source file with explicit compiler-development options.
///
/// # Errors
///
/// Returns every source-oriented diagnostic produced by the shared frontend,
/// including generated-Rust invariant failures requested by `options`.
pub fn compile_with_options(
    path: impl Into<PathBuf>,
    text: String,
    options: CompilerOptions,
) -> Result<Compilation, CompilationFailure> {
    compile_package_with_options(&Package::implicit(path, text), options)
}

/// Compiles every manifest-discovered source unit through the shared frontend.
///
/// # Errors
///
/// Returns frontend or declaration-consumer diagnostics. A consumer may reject
/// declarations from several files in a single response.
pub fn compile_package(package: &Package) -> Result<Compilation, CompilationFailure> {
    compile_package_with_options(package, CompilerOptions::default())
}

fn lowering_failure(
    semantic: &semantics::SemanticPackage,
    failure: crate::lowering::LoweringFailure,
) -> CompilationFailure {
    let source = semantic
        .units
        .iter()
        .find(|unit| unit.source.id() == failure.span.file)
        .map_or_else(
            || semantic.units[0].source.clone(),
            |unit| unit.source.clone(),
        );
    CompilationFailure::new(
        source,
        vec![
            Diagnostic::error("S9005", failure.message, failure.span).with_help(
                "this is an internal compiler defect; report the source program and compiler version",
            ),
        ],
    )
}

fn compilation_rust_dependencies(
    package: &Package,
    projection: &crate::rust_interop::projection::Projection,
) -> Vec<RustDependency> {
    let mut dependencies = package
        .rust_dependencies
        .iter()
        .map(|dependency| {
            let mut dependency = dependency.clone();
            if let Some(projected) = projection
                .dependencies
                .iter()
                .find(|projected| projected.name == dependency.name)
            {
                dependency.version = format!("={}", projected.version);
            }
            dependency
        })
        .collect::<Vec<_>>();
    for dependency in &projection.bound_dependencies {
        if let Some(existing) = dependencies
            .iter_mut()
            .find(|existing| existing.name == dependency.name)
        {
            existing
                .features
                .extend(dependency.features.iter().cloned());
            existing.features.sort();
            existing.features.dedup();
        } else {
            dependencies.push(RustDependency {
                name: dependency.name.clone(),
                package: dependency.package.clone(),
                version: dependency.version.clone(),
                features: dependency.features.clone(),
                default_features: false,
                target: None,
                effects: Vec::new(),
            });
        }
    }
    dependencies
}

fn bind_private_runtime_dependencies(
    program: &mut crate::rust_ir::Program,
    dependencies: &mut Vec<RustDependency>,
    testing: bool,
) {
    let uses_locks = program
        .runtime
        .iter()
        .flat_map(|module| &module.source_files)
        .any(|source| {
            matches!(
                *source,
                "async_native.rs"
                    | "task_groups_native.rs"
                    | "tasks_cooperative.rs"
                    | "tasks_threaded.rs"
            )
        });
    if uses_locks
        && !dependencies
            .iter()
            .any(|dependency| dependency.package == "parking_lot" && dependency.target.is_none())
    {
        dependencies.push(RustDependency {
            name: "parking_lot".to_owned(),
            package: "parking_lot".to_owned(),
            version: "=0.12.5".to_owned(),
            features: Vec::new(),
            default_features: true,
            target: None,
            effects: Vec::new(),
        });
    }
    if !program.requires_async_runtime
        && !program.requires_blocking_runtime
        && !program.requires_runtime_sync
        && !testing
    {
        return;
    }
    for package in ["tokio", "parking_lot"] {
        if let Some(dependency) = dependencies
            .iter()
            .find(|dependency| dependency.package == package && dependency.target.is_none())
            && dependency.name.replace('-', "_") != package
        {
            program
                .globals
                .push(crate::rust_ir::Item::generated(&format!(
                    "extern crate {} as {package};",
                    dependency.name.replace('-', "_")
                )));
        }
    }
}

fn package_entry<'a>(
    semantic: &'a semantics::SemanticPackage,
    package: &Package,
) -> Result<(&'a SourceFile, Span), CompilationFailure> {
    let entry_points = semantic
        .namespaces
        .values()
        .filter_map(|namespace| namespace.symbols.get("main"))
        .filter(|symbol| symbol.kind == SymbolKind::Function)
        .collect::<Vec<_>>();
    let invalid_library_entry = entry_points.iter().find(|entry| {
        package.artifact == crate::package::ArtifactKind::Library
            || entry
                .declaration_span
                .is_some_and(|span| package.library_source_ids.contains(&span.file))
    });
    if let Some(entry) = invalid_library_entry {
        let span = entry
            .declaration_span
            .unwrap_or_else(|| Span::new(semantic.units[0].source.id(), 0, 0));
        let source = semantic
            .units
            .iter()
            .find(|unit| unit.source.id() == span.file)
            .map_or(&semantic.units[0].source, |unit| &unit.source);
        return Err(CompilationFailure::new(
            source.clone(),
            vec![Diagnostic::error(
                "S2017",
                "Terrane library packages cannot declare a `main` function",
                span,
            )],
        ));
    }
    let application_entries = entry_points
        .into_iter()
        .filter(|entry| {
            entry
                .declaration_span
                .is_none_or(|span| !package.library_source_ids.contains(&span.file))
        })
        .collect::<Vec<_>>();
    if package.artifact == crate::package::ArtifactKind::Library {
        let source = &semantic.units[0].source;
        return Ok((source, Span::new(source.id(), 0, 0)));
    }
    let entry = match application_entries.as_slice() {
        [] => {
            let source = &semantic.units[0].source;
            return Err(CompilationFailure::new(
                source.clone(),
                vec![Diagnostic::error(
                    "S2015",
                    "package has no `main` function",
                    Span::new(source.id(), 0, 0),
                )],
            ));
        }
        [entry] => *entry,
        [_, ambiguous, ..] => {
            let span = ambiguous
                .declaration_span
                .unwrap_or_else(|| Span::new(semantic.units[0].source.id(), 0, 0));
            let source = semantic
                .units
                .iter()
                .find(|unit| unit.source.id() == span.file)
                .map_or(&semantic.units[0].source, |unit| &unit.source);
            return Err(CompilationFailure::new(
                source.clone(),
                vec![Diagnostic::error(
                    "S2016",
                    "package has more than one `main` function",
                    span,
                )],
            ));
        }
    };
    let entry_span = entry
        .declaration_span
        .unwrap_or_else(|| Span::new(semantic.units[0].source.id(), 0, 0));
    let unit = semantic
        .units
        .iter()
        .find(|unit| unit.source.id() == entry_span.file)
        .unwrap_or(&semantic.units[0]);
    Ok((&unit.source, entry_span))
}
fn collect_warnings(
    package: &Package,
    semantic: &crate::SemanticPackage,
    options: CompilerOptions,
) -> Vec<Diagnostic> {
    let mut warnings = semantics::warnings(
        semantic,
        options.lint_name_style,
        options.lint_unused_functions,
    );
    warnings.retain(|warning| {
        warning
            .primary
            .is_none_or(|span| !package.library_source_ids.contains(&span.file))
    });
    warnings
}
fn semantic_requires_unsafe_code(semantic: &crate::SemanticPackage) -> bool {
    fn contains_unsafe_rust(node: &crate::syntax::SyntaxNode) -> bool {
        node.kind == crate::syntax::SyntaxKind::UnsafeRustBlock
            || node.children.iter().any(contains_unsafe_rust)
    }

    semantic.units.iter().any(|unit| {
        unit.functions.iter().any(|function| function.is_unsafe)
            || unit
                .descriptors
                .iter()
                .any(|descriptor| descriptor.is_unsafe)
            || contains_unsafe_rust(&unit.tree.root)
    })
}

/// Prepares trusted consumers for editor tooling without publishing generated files.
///
/// # Errors
///
/// Returns declaration-analysis or consumer diagnostics.
pub fn prepare_package_for_tooling(
    package: &Package,
    trusted: bool,
) -> Result<Option<Package>, CompilationFailure> {
    prepare_tooling_consumers(package, trusted, None)
}

/// Keep at most one successful declaration pass, not the semantic graph or
/// consumer output. Consumers may read external inputs on every refresh.
#[derive(Debug, Default)]
pub(crate) struct ToolingDeclarations {
    cached: Option<(String, Vec<semantics::DeclarationMetadata>)>,
}

pub(crate) fn prepare_tooling_consumers(
    package: &Package,
    trusted: bool,
    declarations: Option<&mut ToolingDeclarations>,
) -> Result<Option<Package>, CompilationFailure> {
    if package.consumer_configs.is_empty() {
        return Ok(None);
    }
    if !trusted {
        let source = SourceFile::new(
            0,
            package.root.join(crate::MANIFEST_FILE_NAME),
            String::new(),
        );
        let consumers = package
            .consumer_configs
            .iter()
            .map(|consumer| format!("`{}`", consumer.name))
            .collect::<Vec<_>>()
            .join(", ");
        let diagnostic = Diagnostic::unlocated_error(
            "S2060",
            format!(
                "manifest `{}` configures compile-time consumers {consumers}; enable trusted consumer execution in editor tooling to run them",
                source.path().display()
            ),
        );
        return Err(CompilationFailure::new(source, vec![diagnostic]));
    }
    let plan = crate::consumers::ConsumerPlan::resolve(package)?;
    let expand = |records: &[semantics::DeclarationMetadata]| {
        let context = crate::consumers::PreparationContext { persist: false };
        plan.prepare(records, context).map(Some)
    };
    if !plan.needs_declarations() {
        return expand(&[]);
    }
    let mut inputs = declarations
        .as_ref()
        .and_then(|_| cache::capture(package, None));
    if let Some((key, records)) = declarations.as_ref().and_then(|slot| slot.cached.as_ref())
        && let Some(current) = inputs.as_ref()
        && cache::key(package, CompilerOptions::default(), current).as_ref() == Some(key)
    {
        return expand(records);
    }
    let records = consumer_declarations(package, &mut inputs, semantics::ProjectionReport::Skip)?;
    let expanded = expand(&records)?;
    if let (Some(slot), Some(before)) = (declarations, inputs)
        && before.is_resolved()
        && cache::capture(package, None).as_ref() == Some(&before)
        && let Some(key) = cache::key(package, CompilerOptions::default(), &before)
    {
        slot.cached = Some((key, records));
    }
    Ok(expanded)
}

fn consumer_declarations(
    package: &Package,
    inputs: &mut Option<cache::Inputs>,
    report: semantics::ProjectionReport,
) -> Result<Vec<semantics::DeclarationMetadata>, CompilationFailure> {
    let mut resolved = None;
    let semantic = semantics::analyze_declarations_observing_projection(
        package,
        Some(&mut observe_resolved_inputs(
            package,
            inputs.as_ref(),
            &mut resolved,
        )),
        report,
    )
    .map_err(|failure| CompilationFailure::new(failure.source, failure.diagnostics))?;
    if !package.rust_dependencies.is_empty() {
        *inputs = resolved;
    }
    Ok(semantic.into_consumer_declarations(&package.library_source_ids))
}

/// Rebase only on native inputs observed by the successful resolver, before
/// analysis or consumer execution. Never rebase changed caller-owned inputs.
fn observe_resolved_inputs<'a>(
    package: &'a Package,
    before: Option<&'a cache::Inputs>,
    resolved: &'a mut Option<cache::Inputs>,
) -> impl FnMut(&str) + 'a {
    move |sources| {
        *resolved = before.and_then(|before| {
            cache::after_projection(package, sources)
                .filter(|after| before.same_external_inputs(after))
        });
    }
}

/// Prepares consumers and analyzes declarations shared by compilation and test discovery.
fn prepare_package_for_analysis(
    package: &Package,
) -> Result<(Option<Package>, Option<cache::Inputs>, cache::Phases), CompilationFailure> {
    if package.consumer_configs.is_empty() {
        if !package.dependency_manifests.is_empty() {
            crate::consumers::reconcile_generated_sources(package)?;
        }
        let slot = cache::Phases::acquire(package);
        return Ok((None, cache::current(package), slot));
    }
    let plan = crate::consumers::ConsumerPlan::resolve(package)?;
    let needs_declarations = plan.needs_declarations();
    let timing = Timing::start("declarations", &package.identity, None);
    let slot = cache::Phases::acquire(package);
    let mut inputs = cache::current(package);
    let declaration_key = inputs
        .as_ref()
        .filter(|_| needs_declarations)
        .and_then(|inputs| cache::key(package, CompilerOptions::default(), inputs));
    let cached: Option<Vec<semantics::DeclarationMetadata>> = declaration_key
        .as_deref()
        .and_then(|key| slot.load("declarations", key));
    let reused_declarations = cached.is_some();
    let declarations = if !needs_declarations {
        timing.finish("not_required");
        Vec::new()
    } else if let Some(declarations) = cached {
        crate::compilation_progress::note("reusing declaration metadata", &package.identity);
        timing.finish("cache_hit");
        declarations
    } else {
        let progress = crate::compilation_progress::start(
            "analyzing declarations for consumers",
            &package.identity,
        );
        let declarations =
            consumer_declarations(package, &mut inputs, semantics::ProjectionReport::Publish)?;
        progress.finish();
        timing.finish("ok");
        declarations
    };
    drop(slot);
    // Publish successful declaration analysis after every consumer outcome, but only
    // when the resolved inputs remain unchanged through analysis and execution.
    let context = crate::consumers::PreparationContext { persist: true };
    let result = plan.prepare(&declarations, context);
    let slot = cache::Phases::acquire(package);
    let inputs = inputs.filter(|before| cache::current(package).as_ref() == Some(before));
    if needs_declarations
        && !reused_declarations
        && let Some(key) = inputs
            .as_ref()
            .and_then(|inputs| cache::key(package, CompilerOptions::default(), inputs))
    {
        slot.store("declarations", &key, &declarations);
    }
    let expanded = result?;
    if expanded.units.len() == package.units.len() {
        return Ok((None, inputs, slot));
    }
    Ok((Some(expanded), inputs, slot))
}

fn analyze_prepared_package(
    package: &Package,
    inputs: Option<cache::Inputs>,
) -> Result<(semantics::SemanticPackage, Option<cache::Inputs>), CompilationFailure> {
    let timing = Timing::start("semantic_analysis", &package.identity, None);
    let (semantic, resolved) = analyze_with_observed_projection(package, inputs.as_ref())?;
    let inputs = if package.rust_dependencies.is_empty() {
        inputs
    } else {
        resolved
    };
    timing.finish("ok");
    Ok((semantic, inputs))
}

fn analyze_with_observed_projection(
    package: &Package,
    before: Option<&cache::Inputs>,
) -> Result<(semantics::SemanticPackage, Option<cache::Inputs>), CompilationFailure> {
    let mut resolved = None;
    let semantic = semantics::analyze_observing_projection(
        package,
        Some(&mut observe_resolved_inputs(package, before, &mut resolved)),
    )
    .map_err(|failure| CompilationFailure::new(failure.source, failure.diagnostics))?;
    Ok((semantic, resolved))
}

/// Creates a source-independent declaration interface for a package.
///
/// # Errors
///
/// Returns declaration-analysis failures without executing configured consumers.
pub fn declaration_interface(
    package: &Package,
) -> Result<crate::DeclarationInterface, CompilationFailure> {
    let semantic = semantics::analyze_declarations(package)
        .map_err(|failure| CompilationFailure::new(failure.source, failure.diagnostics))?;
    Ok(semantic.declaration_interface())
}

/// Compiles every manifest-discovered source unit with explicit compiler options.
///
/// # Errors
///
/// Returns diagnostics from declaration consumers, source analysis, or generated-Rust checks.
pub fn compile_package_with_options(
    package: &Package,
    options: CompilerOptions,
) -> Result<Compilation, CompilationFailure> {
    let timing = Timing::start("compile", &package.identity, None);
    let preparation_timing = Timing::start("package_prepare", &package.identity, None);
    let preparation =
        crate::compilation_progress::start("preparing declaration consumers", &package.identity);
    let (prepared, inputs, slot) = prepare_package_for_analysis(package)?;
    preparation.finish();
    preparation_timing.finish("ok");
    let package = prepared.as_ref().unwrap_or(package);
    if let Some(key) = inputs
        .as_ref()
        .and_then(|inputs| cache::key(package, options, inputs))
        && let Some(compilation) = slot.load("compilation", &key)
    {
        crate::compilation_progress::note("reusing unchanged compilation", &package.identity);
        timing.finish("cache_hit");
        return Ok(compilation);
    }
    let analysis = crate::compilation_progress::start("semantic analysis", &package.identity);
    let (semantic, inputs) = analyze_prepared_package(package, inputs)?;
    analysis.finish();
    let emission = Timing::start("rust_emission", &package.identity, None);
    let compilation = compile_analyzed_package(package, &semantic, options)?;
    emission.finish("ok");
    if let Some(inputs) = inputs
        && cache::current(package).as_ref() == Some(&inputs)
        && let Some(key) = cache::key(package, options, &inputs)
    {
        slot.store("compilation", &key, &compilation);
    }
    timing.finish("ok");
    Ok(compilation)
}

pub(crate) fn compile_analyzed_package(
    package: &Package,
    semantic: &semantics::SemanticPackage,
    options: CompilerOptions,
) -> Result<Compilation, CompilationFailure> {
    let lowering = crate::compilation_progress::start("lowering to Rust", &package.identity);
    let (source, entry_span) = package_entry(semantic, package)?;
    let board = package.target.board().map_err(|message| {
        CompilationFailure::new(
            source.clone(),
            vec![Diagnostic::error("S2064", message, entry_span)],
        )
    })?;
    let sources = compilation_sources(semantic, package);
    let mut warnings = collect_warnings(package, semantic, options);
    if package.artifact == crate::package::ArtifactKind::Library {
        warnings.retain(|warning| warning.code != "W4005");
    }
    let mut rust_dependencies = compilation_rust_dependencies(package, &semantic.projection);
    let program = crate::checked_program::CheckedProgram::new(semantic);
    if board.is_some()
        && let Some(span) = program.requirements.standard_output
    {
        let origin = sources
            .iter()
            .find(|source| source.id() == span.file)
            .expect("a resolved print call belongs to a compilation source");
        return Err(CompilationFailure::new(
            origin.clone(),
            vec![
                Diagnostic::error("S2064", "standard output is unavailable in firmware", span)
                    .with_help(
                        "use a board-specific output device such as a UART instead of `print`",
                    ),
            ],
        ));
    }
    let mut rust_ir = crate::lowering::lower(&program, options.debug_build.enabled())
        .map_err(|failure| lowering_failure(semantic, failure))?;
    bind_private_runtime_dependencies(&mut rust_ir, &mut rust_dependencies, false);
    emission_demand::select(package, semantic, options, &mut rust_ir);
    lowering.finish();
    let rendering = crate::compilation_progress::start("rendering Rust", &package.identity);
    let mut rendered_rust = rust_ir.rendered();
    if let Some(board) = board {
        if rendered_rust.uses_vendored_support()
            || !rust_ir.runtime.is_empty()
            || rust_ir.requires_platform_support
            || rust_ir.requires_async_runtime
            || rust_ir.requires_blocking_runtime
            || rust_ir.requires_runtime_sync
            || !rust_dependencies.is_empty()
        {
            return Err(CompilationFailure::new(
                source.clone(),
                vec![Diagnostic::error(
                    "S2064",
                    "this program requires hosted runtime support unavailable in firmware",
                    entry_span,
                ).with_help("use synchronous, allocation-free code and fixed-width integers; arbitrary-precision arithmetic, checked failures, standard streams and async require the host runtime")],
            ));
        }
        board.append_startup(&mut rendered_rust.header);
    }
    let standalone_file = rendered_rust.standalone_file("<stdout>");
    rendering.finish();
    if options.require_canonical_rust {
        let validation =
            crate::compilation_progress::start("validating canonical Rust", &package.identity);
        validate_standalone_rust(
            &standalone_file,
            &package.authored_rust_modules,
            &sources,
            source,
            entry_span,
        )?;
        validation.finish();
    }
    let embedded_authored_rust = embedded_authored_rust(&package.authored_rust_modules);
    let mut rust = standalone_file.contents;
    rust.push_str(&embedded_authored_rust);
    let mut review_rust = rendered_rust.review_file();
    review_rust.push_str(&embedded_authored_rust);
    Ok(Compilation {
        source: (*source).clone(),
        sources,
        rust,
        review_rust,
        requires_regex_support: rendered_rust.requires_regex_support(),
        rendered_rust,
        debug_symbols: options.debug_build.enabled().then(|| {
            crate::debugging::DebugSymbols::from_semantic(
                semantic,
                options.debug_build.embeds_sources(),
                options.debug_build.embeds_generated_sources(),
            )
        }),
        require_canonical_rust: options.require_canonical_rust,
        entry_span,
        requires_platform_support: rust_ir.requires_platform_support,
        requires_child_process: rust_ir.requires_child_process,
        requires_process_signals: rust_ir.requires_process_signals,
        requires_async_runtime: rust_ir.requires_async_runtime,
        requires_blocking_runtime: rust_ir.requires_blocking_runtime,
        requires_runtime_sync: rust_ir.requires_runtime_sync,
        requires_unsafe_code: semantic_requires_unsafe_code(semantic),
        warnings,
        rust_dependencies,
        dependency_containment: semantic.projection.containment,
        dependency_snapshot: semantic.projection.dependency_snapshot.clone(),
        native_dependency_identity: (semantic.projection.dependency_snapshot.is_none()
            && !semantic.projection.dependencies.is_empty())
        .then(|| semantic.projection.native_build_identity().to_owned()),
        authored_rust_modules: package.authored_rust_modules.clone(),
    })
}

/// Compiles every populated test tier as an independent native dispatch runner.
///
/// Each tier is analyzed and lowered once. Test functions are ordinary top-level functions whose
/// names begin with `test-`; they may be asynchronous and throwing, but must take no parameters and
/// return `none`.
///
/// # Errors
///
/// Returns ordinary frontend diagnostics or source-oriented test-boundary diagnostics.
pub fn compile_test_package(
    test_package: &TestPackage,
    options: CompilerOptions,
) -> Result<Vec<crate::testing::TestTierCompilation>, CompilationFailure> {
    let tiers = test_package.tier_packages.keys().copied().collect();
    compile_test_package_tiers(test_package, options, &tiers)
}

/// Compiles only the selected populated test tiers as independent native dispatch runners.
///
/// # Errors
///
/// Returns ordinary frontend diagnostics or source-oriented test-boundary diagnostics.
pub fn compile_test_package_tiers(
    test_package: &TestPackage,
    options: CompilerOptions,
    tiers: &BTreeSet<TestTier>,
) -> Result<Vec<crate::testing::TestTierCompilation>, CompilationFailure> {
    let mut compiled: Vec<crate::testing::TestTierCompilation> = Vec::new();
    let mut identities = BTreeMap::new();
    for (&tier, package) in test_package
        .tier_packages
        .iter()
        .filter(|(tier, _)| tiers.contains(tier))
    {
        let discovery = discover_test_tier(package, tier, options)?;
        check_test_identities(&discovery, &mut identities, compiled.len(), |index| {
            &compiled[index].compilation.sources
        })?;
        compiled.push(compile_discovered_test_tier(discovery, options)?);
    }
    Ok(compiled)
}

/// Discovers test cases through semantic analysis without lowering native dispatch runners.
///
/// # Errors
///
/// Returns ordinary frontend diagnostics or source-oriented test-boundary diagnostics.
pub fn discover_test_package(
    test_package: &TestPackage,
    options: CompilerOptions,
) -> Result<Vec<TestTierDiscovery>, CompilationFailure> {
    let mut discovered: Vec<TestTierDiscovery> = Vec::new();
    let mut identities = BTreeMap::new();
    for (&tier, package) in &test_package.tier_packages {
        let discovery = discover_test_tier(package, tier, options)?;
        check_test_identities(&discovery, &mut identities, discovered.len(), |index| {
            &discovered[index].sources
        })?;
        discovered.push(discovery);
    }
    Ok(discovered)
}

fn check_test_identities<'a>(
    discovery: &TestTierDiscovery,
    identities: &mut BTreeMap<String, (usize, Span)>,
    tier_index: usize,
    previous_tier_sources: impl Fn(usize) -> &'a [SourceFile],
) -> Result<(), CompilationFailure> {
    for case in &discovery.cases {
        if let Some((previous_tier, previous_span)) =
            identities.insert(case.identity.clone(), (tier_index, case.source_span))
        {
            let previous_sources = if previous_tier == tier_index {
                &discovery.sources
            } else {
                previous_tier_sources(previous_tier)
            };
            let source = test_case_source(&discovery.sources, case.source_span);
            let previous_source = test_case_source(previous_sources, previous_span);
            return Err(duplicate_test_identity_failure(
                source,
                case,
                previous_source,
                previous_span,
            ));
        }
    }
    Ok(())
}

fn test_case_source(sources: &[SourceFile], span: Span) -> &SourceFile {
    sources
        .iter()
        .find(|source| source.id() == span.file)
        .expect("discovered test case must have a source")
}

fn duplicate_test_identity_failure(
    source: &SourceFile,
    case: &TestCase,
    previous_source: &SourceFile,
    previous: Span,
) -> CompilationFailure {
    let (line, column) = previous_source.line_column(previous.start);
    CompilationFailure::new(
        source.clone(),
        vec![
            Diagnostic::error(
                "S2052",
                format!("duplicate test identity `{}`", case.identity),
                case.source_span,
            )
            .with_help(format!(
                "the first test with this identity starts at {}:{line}:{column}",
                previous_source.path().display()
            )),
        ],
    )
}

#[derive(Clone, Debug)]
pub(crate) struct TestTierAnalysis {
    state: TestTierAnalysisState,
    snapshot: Option<(cache::Inputs, String)>,
}

#[derive(Clone, Debug)]
enum TestTierAnalysisState {
    Analyzed(semantics::SemanticPackage),
    Cached {
        prepared: Option<Package>,
        referenced: Vec<Span>,
    },
}

#[derive(serde::Serialize, serde::Deserialize)]
struct TestDiscoverySnapshot {
    cases: Vec<TestCase>,
    #[serde(with = "cache::warnings")]
    warnings: Vec<Diagnostic>,
    sources: Vec<SourceFile>,
}

fn test_cache_kind(tier: TestTier, phase: &str) -> String {
    format!("test-{}-{phase}", tier.name())
}

fn test_snapshot_is_current(package: &Package, before: &cache::Inputs) -> bool {
    cache::current(package).as_ref() == Some(before)
}

fn discover_test_tier(
    package: &Package,
    tier: TestTier,
    options: CompilerOptions,
) -> Result<TestTierDiscovery, CompilationFailure> {
    let (prepared, inputs, slot) = prepare_package_for_analysis(package)?;
    let prepared_package = prepared.as_ref().unwrap_or(package);
    if let Some(key) = inputs
        .as_ref()
        .and_then(|inputs| cache::key(prepared_package, options, inputs))
        && let Some(TestDiscoverySnapshot {
            cases,
            warnings,
            sources,
        }) = slot.load(&test_cache_kind(tier, "discovery"), &key)
    {
        let referenced = cases.iter().map(|case| case.source_span).collect();
        return Ok(TestTierDiscovery {
            tier,
            cases,
            warnings,
            sources,
            package: package.clone(),
            analysis: TestTierAnalysis {
                state: TestTierAnalysisState::Cached {
                    prepared,
                    referenced,
                },
                snapshot: inputs.map(|inputs| (inputs, key)),
            },
        });
    }
    let (mut semantic, inputs) = analyze_prepared_package(prepared_package, inputs)?;
    let discovered = discover_cases(prepared_package, &mut semantic, tier, options)?;
    let snapshot = inputs.and_then(|inputs| {
        if !test_snapshot_is_current(package, &inputs) {
            return None;
        }
        let key = cache::key(prepared_package, options, &inputs)?;
        Some((inputs, key))
    });
    if let Some((_, key)) = &snapshot {
        slot.store(&test_cache_kind(tier, "discovery"), key, &discovered);
    }
    Ok(TestTierDiscovery {
        tier,
        cases: discovered.cases,
        warnings: discovered.warnings,
        sources: discovered.sources,
        package: package.clone(),
        analysis: TestTierAnalysis {
            state: TestTierAnalysisState::Analyzed(semantic),
            snapshot,
        },
    })
}

fn discover_cases(
    package: &Package,
    semantic: &mut semantics::SemanticPackage,
    tier: TestTier,
    options: CompilerOptions,
) -> Result<TestDiscoverySnapshot, CompilationFailure> {
    let cases = discover_checked_cases(semantic, tier)?;
    semantic.mark_functions_referenced(cases.iter().map(|case| case.source_span));
    let sources = semantic
        .units
        .iter()
        .map(|unit| unit.source.clone())
        .collect();
    let warnings = collect_warnings(package, semantic, options);
    Ok(TestDiscoverySnapshot {
        cases,
        warnings,
        sources,
    })
}

/// Discover cases in an already checked view without changing its reference facts.
pub(crate) fn discover_checked_cases(
    semantic: &semantics::SemanticPackage,
    tier: TestTier,
) -> Result<Vec<TestCase>, CompilationFailure> {
    let role = match tier {
        TestTier::Unit => crate::SourceRole::UnitTest,
        TestTier::Integration => crate::SourceRole::IntegrationTest,
        TestTier::EndToEnd => crate::SourceRole::EndToEndTest,
    };
    let mut cases = Vec::new();
    let mut diagnostics = Vec::new();
    for unit in &semantic.units {
        if unit.role != role {
            continue;
        }
        for contract in unit.functions.iter().filter(|contract| {
            contract.span.file == unit.source.id()
                && contract.owner.is_none()
                && contract.name.starts_with("test-")
        }) {
            let returns_none = contract
                .return_type
                .as_ref()
                .is_none_or(|value| *value == ValueType::Scalar(ScalarType::None));
            if !contract.parameters.is_empty() || !returns_none {
                diagnostics.push(
                    Diagnostic::error(
                        "S2051",
                        format!(
                            "test function `{}` must be parameterless and return `none`",
                            contract.name
                        ),
                        contract.span,
                    )
                    .with_help(
                        "use ordinary local functions to supply table rows or parameterized setup",
                    ),
                );
                continue;
            }
            cases.push(TestCase {
                identity: format!(
                    "{}::{}",
                    unit.namespace.trim_end_matches('/'),
                    contract.name
                ),
                tier,
                source_path: unit.source_path.clone(),
                source_span: contract.span,
                is_async: contract.is_async,
                throws: contract.throws,
                selector: 0,
            });
        }
    }
    cases.sort_by(|left, right| {
        (&left.source_path, left.source_span.start, &left.identity).cmp(&(
            &right.source_path,
            right.source_span.start,
            &right.identity,
        ))
    });
    for (selector, case) in cases.iter_mut().enumerate() {
        case.selector = selector;
    }
    if !diagnostics.is_empty() {
        let fallback = &semantic.units[0].source;
        return Err(CompilationFailure::from_diagnostic_sources(
            diagnostics.into_iter().map(|diagnostic| {
                let file = diagnostic.primary.map_or(fallback.id(), |span| span.file);
                (file, diagnostic)
            }),
            |file| {
                semantic
                    .units
                    .iter()
                    .find(|unit| unit.source.id() == file)
                    .map_or(fallback, |unit| &unit.source)
                    .clone()
            },
        ));
    }
    Ok(cases)
}

/// Lowers one discovered test tier or reuses its exact cached runner compilation.
///
/// # Errors
///
/// Returns source-oriented lowering or generated-Rust validation diagnostics.
pub fn compile_discovered_test_tier(
    discovery: TestTierDiscovery,
    options: CompilerOptions,
) -> Result<crate::testing::TestTierCompilation, CompilationFailure> {
    let TestTierDiscovery {
        tier,
        cases,
        warnings: _,
        sources,
        package,
        analysis,
    } = discovery;
    let slot = cache::Phases::acquire(&package);
    let mut snapshot = analysis.snapshot.and_then(|(before, key)| {
        // Public discovery data can be edited by library callers. Use the
        // actual runner selectors and source associations, not the defaults.
        let key = cache::derived_key(&key, &(options, &cases, &sources))?;
        test_snapshot_is_current(&package, &before).then_some((before, key))
    });
    if let Some((_, key)) = &snapshot
        && let Some(compilation) = slot.load(&test_cache_kind(tier, "runner"), key)
    {
        return Ok(crate::testing::TestTierCompilation {
            tier,
            package,
            compilation,
            cases,
        });
    }
    let semantic = match analysis.state {
        TestTierAnalysisState::Analyzed(semantic) => semantic,
        TestTierAnalysisState::Cached {
            prepared,
            referenced,
        } => {
            let prepared = prepared.as_ref().unwrap_or(&package);
            let before = snapshot.as_ref().map(|(inputs, _)| inputs);
            let (mut semantic, resolved) = analyze_with_observed_projection(prepared, before)?;
            // Discovery came from the old key. Only cache a runner if this
            // separate analysis actually used the same inputs.
            if !prepared.rust_dependencies.is_empty() && resolved.as_ref() != before {
                snapshot = None;
            }
            semantic.mark_functions_referenced(referenced);
            semantic
        }
    };
    let compilation = lower_test_tier(&package, &semantic, &cases, sources, options)?;
    if let Some((before, key)) = &snapshot
        && test_snapshot_is_current(&package, before)
    {
        slot.store(&test_cache_kind(tier, "runner"), key, &compilation);
    }
    Ok(crate::testing::TestTierCompilation {
        tier,
        package,
        compilation,
        cases,
    })
}

fn lower_test_tier(
    package: &Package,
    semantic: &semantics::SemanticPackage,
    cases: &[TestCase],
    mut sources: Vec<SourceFile>,
    options: CompilerOptions,
) -> Result<Compilation, CompilationFailure> {
    sources.extend(
        package
            .authored_rust_modules
            .iter()
            .map(|module| module.source.clone()),
    );
    let runner_cases = cases
        .iter()
        .map(|case| crate::lowering::TestRunnerCase {
            span: case.source_span,
            is_async: case.is_async,
            throws: case.throws,
        })
        .collect::<Vec<_>>();
    let entry_span = cases.first().map_or_else(
        || Span::new(semantic.units[0].source.id(), 0, 0),
        |case| case.source_span,
    );
    let source = semantic
        .units
        .iter()
        .find(|unit| unit.source.id() == entry_span.file)
        .map_or_else(
            || semantic.units[0].source.clone(),
            |unit| unit.source.clone(),
        );
    let warnings = collect_warnings(package, semantic, options);
    let mut rust_dependencies = compilation_rust_dependencies(package, &semantic.projection);
    let program = crate::checked_program::CheckedProgram::new(semantic);
    let mut rust_ir =
        crate::lowering::lower_tests(&program, &runner_cases, options.debug_build.enabled())
            .map_err(|failure| lowering_failure(semantic, failure))?;
    bind_private_runtime_dependencies(&mut rust_ir, &mut rust_dependencies, true);
    emission_demand::select(package, semantic, options, &mut rust_ir);
    let rendered_rust = rust_ir.rendered();
    let mut standalone_file = rendered_rust.standalone_file("<stdout>");
    if options.require_canonical_rust {
        validate_standalone_rust(
            &standalone_file,
            &package.authored_rust_modules,
            &sources,
            &source,
            entry_span,
        )?;
    }
    let embedded_authored_rust = embedded_authored_rust(&package.authored_rust_modules);
    standalone_file.contents.push_str(&embedded_authored_rust);
    Ok(Compilation {
        source,
        sources,
        rust: standalone_file.contents,
        review_rust: {
            let mut review = rendered_rust.review_file();
            review.push_str(&embedded_authored_rust);
            review
        },
        requires_regex_support: rendered_rust.requires_regex_support(),
        rendered_rust,
        authored_rust_modules: package.authored_rust_modules.clone(),
        debug_symbols: options.debug_build.enabled().then(|| {
            crate::debugging::DebugSymbols::from_semantic(
                semantic,
                options.debug_build.embeds_sources(),
                options.debug_build.embeds_generated_sources(),
            )
        }),
        require_canonical_rust: options.require_canonical_rust,
        entry_span,
        requires_platform_support: rust_ir.requires_platform_support,
        requires_child_process: rust_ir.requires_child_process,
        requires_process_signals: rust_ir.requires_process_signals,
        requires_async_runtime: rust_ir.requires_async_runtime,
        requires_blocking_runtime: rust_ir.requires_blocking_runtime,
        requires_runtime_sync: rust_ir.requires_runtime_sync,
        requires_unsafe_code: semantic_requires_unsafe_code(semantic),
        warnings,
        rust_dependencies,
        dependency_containment: semantic.projection.containment,
        dependency_snapshot: semantic.projection.dependency_snapshot.clone(),
        native_dependency_identity: (semantic.projection.dependency_snapshot.is_none()
            && !semantic.projection.dependencies.is_empty())
        .then(|| semantic.projection.native_build_identity().to_owned()),
    })
}

fn validate_canonical_rust(
    files: &[RenderedFile],
    sources: &[SourceFile],
    fallback_source: &SourceFile,
    fallback_span: Span,
) -> Result<(), CompilationFailure> {
    for file in files {
        let canonical = canonical_rust(&file.contents).map_err(|error| {
            CompilationFailure::new(
                fallback_source.clone(),
                vec![
                    Diagnostic::error(
                        "S9004",
                        format!(
                            "generated Rust `{}` cannot be checked for canonical formatting: {error}",
                            file.path
                        ),
                        fallback_span,
                    )
                    .with_help("generated Rust must parse before its formatting can be validated"),
                ],
            )
        })?;
        if canonical != file.contents {
            let difference = first_difference(&file.contents, &canonical);
            let span = file
                .associations
                .iter()
                .find(|association| {
                    association.generated_start <= difference
                        && difference < association.generated_end
                })
                .map_or(fallback_span, |association| association.source);
            let source = sources
                .iter()
                .find(|source| source.id() == span.file)
                .unwrap_or(fallback_source);
            return Err(CompilationFailure::new(
                source.clone(),
                vec![
                    Diagnostic::error(
                        "S9004",
                        format!("generated Rust `{}` is not canonical", file.path),
                        span,
                    )
                    .with_help(format!(
                        "lowering first differs from the bundled formatter at generated byte {difference}"
                    )),
                ],
            ));
        }
    }
    Ok(())
}

fn canonical_rust(rust: &str) -> Result<String, syn::Error> {
    let metadata_end = rust
        .split_inclusive('\n')
        .take_while(|line| line.starts_with("//"))
        .map(str::len)
        .sum();
    let (metadata, body) = rust.split_at(metadata_end);
    Ok(format!(
        "{metadata}{}",
        crate::rust_ir::canonicalize_rust(body)?
    ))
}

fn first_difference(left: &str, right: &str) -> usize {
    left.bytes()
        .zip(right.bytes())
        .position(|(left, right)| left != right)
        .unwrap_or_else(|| left.len().min(right.len()))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{canonical_rust, first_difference, validate_standalone_rust};
    use crate::{
        AuthoredRustModule, SourceFile, Span,
        rust_ir::{RenderedFile, SourceAssociation},
    };

    #[test]
    fn canonical_formatter_preserves_generated_metadata() {
        let rust = "// Generated deterministically.\nfn main() {\n    println!(\"hello\");\n}\n";
        assert_eq!(canonical_rust(rust).unwrap(), rust);
    }

    #[test]
    fn first_difference_handles_changed_and_appended_text() {
        assert_eq!(first_difference("abc", "axc"), 1);
        assert_eq!(first_difference("abc", "abcd"), 3);
    }

    #[test]
    fn noncanonical_generated_rust_with_native_module_uses_source_span() {
        let fallback =
            SourceFile::new(0, PathBuf::from("entry.trn"), "function main;\n".to_owned());
        let authored = SourceFile::new(
            1,
            PathBuf::from("authored.trn"),
            "function affected;\n".to_owned(),
        );
        let source_span = Span::new(1, 0, 17);
        let rust = "fn affected(){ }\n";
        let failure = validate_standalone_rust(
            &RenderedFile {
                path: "src/main.rs".to_owned(),
                contents: rust.to_owned(),
                associations: vec![SourceAssociation {
                    generated_start: 0,
                    generated_end: rust.len(),
                    source: source_span,
                }],
            },
            &[AuthoredRustModule {
                name: "adapter".to_owned(),
                relative_path: PathBuf::from("adapter.rs"),
                source: SourceFile::new(
                    2,
                    PathBuf::from("adapter.rs"),
                    "// Authored layout is not checked.\nfn helper() {}\n".to_owned(),
                ),
            }],
            &[fallback.clone(), authored],
            &fallback,
            Span::new(0, 0, 13),
        )
        .unwrap_err();

        assert_eq!(failure.source.id(), 1);
        assert_eq!(failure.diagnostics[0].code.as_ref(), "S9004");
        assert_eq!(failure.diagnostics[0].primary, Some(source_span));
    }
}
