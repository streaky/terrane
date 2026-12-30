mod consumers;
use consumers::{parse_consumer_tools, parse_consumers};

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::shared_cache::{self, Kind};
use crate::{Diagnostic, SourceFile, Span};
use sha2::{Digest, Sha256};

pub const MANIFEST_FILE_NAME: &str = "package.toml";
pub const IMPLICIT_PACKAGE_ID: &str = "single-file";
/// Splits a canonical Terrane dependency identity into its borrowed owner and package names.
///
/// Canonical dependency identities have exactly two non-empty lowercase kebab-case segments.
#[must_use]
pub fn dependency_identity_parts(identity: &str) -> Option<(&str, &str)> {
    let (owner, package) = identity.split_once('/')?;
    (is_kebab_segment(owner) && is_kebab_segment(package)).then_some((owner, package))
}

pub(crate) fn is_kebab_segment(part: &str) -> bool {
    !part.is_empty()
        && part
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !part.starts_with('-')
        && !part.ends_with('-')
        && !part.contains("--")
}

pub(crate) fn dependency_mount_path(identity: &str) -> PathBuf {
    Path::new("dependencies").join(identity)
}

fn normalize_dependency_key(key: &str) -> Option<String> {
    dependency_identity_parts(key).map(|_| key.to_owned())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SourceRole {
    Production,
    UnitTest,
    IntegrationTest,
    EndToEndTest,
    Bundled,
}
#[derive(Clone, Debug, serde::Serialize)]
pub struct SourceUnit {
    /// Normalized path relative to [`Package::root`].
    ///
    /// Package construction guarantees that this contains only ordinary path components.
    pub relative_path: PathBuf,
    pub source: SourceFile,
    pub expected_namespace: Option<String>,
    pub prelude: bool,
    pub role: SourceRole,
}

impl SourceUnit {
    pub(crate) fn relative_path_text(&self) -> String {
        self.relative_path.to_string_lossy().replace('\\', "/")
    }
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AuthoredRustModule {
    pub name: String,
    /// Normalized path relative to [`Package::root`].
    pub relative_path: PathBuf,
    pub source: SourceFile,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum ReflectionProfile {
    Ordinary,
    Minimal,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum ExecutorProfile {
    Cooperative,
    Threaded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum PanicProfile {
    Unwind,
    Abort,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum BuildToolchain {
    Pinned,
    System,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub enum BuildTarget {
    Host,
    Firmware(crate::firmware::FirmwareTarget),
}

impl BuildTarget {
    /// Host builds have no board; firmware must have a validated selection.
    ///
    /// # Errors
    /// Returns a diagnostic if firmware is still unbound.
    pub fn board(&self) -> Result<Option<&crate::firmware::Board>, &'static str> {
        match self {
            Self::Host => Ok(None),
            Self::Firmware(target) => target
                .board
                .as_ref()
                .map(Some)
                .ok_or("firmware requires `--board <name-or-file.toml>`"),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum ArtifactKind {
    Executable,
    DynamicLibrary,
    Library,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum PackagePurpose {
    Production,
    Testing,
}

const CAPABILITY_NAMES: [&str; 10] = [
    "build",
    "clocks",
    "entropy",
    "filesystem",
    "logging",
    "networking",
    "process",
    "process-signals",
    "threads",
    "tls",
];

fn is_capability_name(name: &str) -> bool {
    CAPABILITY_NAMES.contains(&name)
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct CapabilityProfile {
    pub name: String,
    pub capabilities: Option<BTreeSet<String>>,
    pub panic: PanicProfile,
}

impl CapabilityProfile {
    #[must_use]
    pub fn unrestricted() -> Self {
        Self {
            name: "default".to_owned(),
            capabilities: None,
            panic: PanicProfile::Unwind,
        }
    }

    #[must_use]
    pub fn allows(&self, capability: &str) -> bool {
        self.capabilities
            .as_ref()
            .is_none_or(|capabilities| capabilities.contains(capability))
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RustDependency {
    pub name: String,
    pub package: String,
    pub version: String,
    pub features: Vec<String>,
    pub default_features: bool,
    pub target: Option<String>,
    pub effects: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub enum TerraneDependencySource {
    Path(PathBuf),
    Git { url: String, tag: String },
    Archive { url: String },
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct TerraneDependency {
    pub name: String,
    pub source: TerraneDependencySource,
    pub hash: Option<String>,
}

/// Returns dependency declarations with the required Tokio runtime features merged into any
/// directly declared Tokio package, including dependencies declared under a Cargo alias.
#[must_use]
pub fn with_tokio_runtime(
    dependencies: &[RustDependency],
    required_features: &[&str],
) -> Vec<RustDependency> {
    let mut merged = dependencies.to_vec();
    if let Some(tokio) = merged.iter_mut().find(|dependency| {
        dependency.package == "tokio" && dependency.cargo_manifest_table() == "dependencies"
    }) {
        tokio.features.extend(
            required_features
                .iter()
                .map(|feature| (*feature).to_owned()),
        );
        tokio.features.sort();
        tokio.features.dedup();
    } else {
        let mut features = required_features
            .iter()
            .map(|feature| (*feature).to_owned())
            .collect::<Vec<_>>();
        features.sort();
        features.dedup();
        merged.push(RustDependency {
            name: "tokio".to_owned(),
            package: "tokio".to_owned(),
            version: "=1.53.0".to_owned(),
            features,
            default_features: true,
            target: None,
            effects: Vec::new(),
        });
    }
    merged
}

impl RustDependency {
    #[must_use]
    pub fn cargo_manifest_table(&self) -> String {
        self.target.as_ref().map_or_else(
            || "dependencies".to_owned(),
            |target| format!("target.{target:?}.dependencies"),
        )
    }

    #[must_use]
    pub fn cargo_dependency_spec(&self) -> String {
        use std::fmt::Write as _;

        let mut entry = format!(
            "{} = {{ package = {:?}, version = {:?}, default-features = {}",
            self.name, self.package, self.version, self.default_features
        );
        if !self.features.is_empty() {
            write!(entry, ", features = {:?}", self.features)
                .expect("writing to a string cannot fail");
        }
        entry.push_str(" }\n");
        entry
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Package {
    pub identity: String,
    pub root: PathBuf,
    pub prelude: bool,
    pub reflection: ReflectionProfile,
    pub executor: ExecutorProfile,
    pub artifact: ArtifactKind,
    pub profile: CapabilityProfile,
    pub purpose: PackagePurpose,
    pub testing: crate::testing::TestConfiguration,
    pub build_toolchain: BuildToolchain,
    pub target: BuildTarget,
    pub units: Vec<SourceUnit>,
    pub rust_dependencies: Vec<RustDependency>,
    pub authored_rust_modules: Vec<AuthoredRustModule>,
    pub terrane_dependencies: Vec<TerraneDependency>,
    pub consumer_configs: Vec<ConsumerConfig>,
    pub consumer_tools: BTreeMap<String, ConsumerToolExport>,
    pub dependency_roots: BTreeMap<String, PathBuf>,
    pub dependency_manifests: Vec<PathBuf>,
    pub library_source_ids: BTreeSet<u32>,
}

/// The declaration metadata a consumer tool requests for configured identities.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConsumerSelection {
    Exact,
    ClassGraph,
    Annotated {
        root_annotation: String,
        branch_annotations: Vec<String>,
        member_annotations: Vec<String>,
        descriptor_annotations: Vec<String>,
        opaque_types: Vec<String>,
    },
    Files,
}

/// A tool package's manifest path, relative to the exporting package, and its selection mode.
#[derive(Clone, Debug, serde::Serialize)]
pub struct ConsumerToolExport {
    pub path: PathBuf,
    pub selection: ConsumerSelection,
}

#[derive(Clone, Debug, serde::Serialize)]
pub enum ConsumerExecutable {
    Command {
        executable: PathBuf,
        arguments: Vec<String>,
    },
    Buildable {
        dependency: String,
        tool: String,
        arguments: Vec<String>,
    },
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct ConsumerConfig {
    pub name: String,
    pub executable: ConsumerExecutable,
    pub declarations: Vec<String>,
    pub declarations_specified: bool,
    pub root: Option<String>,
    pub interfaces: Vec<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct PackageLoadError {
    pub source: SourceFile,
    pub diagnostic: Diagnostic,
}

impl PackageLoadError {
    fn new(path: PathBuf, text: String, message: impl Into<String>, span: Option<Span>) -> Self {
        let source = SourceFile::new(0, path, text);
        let mut diagnostic = Diagnostic::unlocated_error("S2001", message);
        diagnostic.primary = span;
        Self { source, diagnostic }
    }

    fn unreadable(path: PathBuf, message: impl Into<String>) -> Self {
        Self::new(path, String::new(), message, None)
    }
}

impl Package {
    #[must_use]
    pub fn implicit(path: impl Into<PathBuf>, text: String) -> Self {
        let path = path.into();
        let root = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        let relative_path = path
            .strip_prefix(&root)
            .map_or_else(|_| path.clone(), Path::to_path_buf);
        Self {
            identity: IMPLICIT_PACKAGE_ID.to_owned(),
            root,
            prelude: true,
            reflection: ReflectionProfile::Ordinary,
            executor: ExecutorProfile::Threaded,
            artifact: ArtifactKind::Executable,
            profile: CapabilityProfile::unrestricted(),
            purpose: PackagePurpose::Production,
            testing: crate::testing::TestConfiguration::conventional(
                CapabilityProfile::unrestricted(),
            ),
            build_toolchain: BuildToolchain::Pinned,
            target: BuildTarget::Host,
            units: vec![SourceUnit {
                relative_path,
                source: SourceFile::new(0, path, text),
                expected_namespace: None,
                prelude: true,
                role: SourceRole::Production,
            }],
            rust_dependencies: Vec::new(),
            authored_rust_modules: Vec::new(),
            terrane_dependencies: Vec::new(),
            consumer_tools: BTreeMap::new(),
            dependency_roots: BTreeMap::new(),
            consumer_configs: Vec::new(),
            dependency_manifests: Vec::new(),
            library_source_ids: BTreeSet::new(),
        }
    }

    /// Next source ID for an appended unit, accounting for authored Rust modules too.
    #[must_use]
    pub fn next_source_id(&self) -> u32 {
        self.units
            .iter()
            .map(|unit| unit.source.id())
            .chain(
                self.authored_rust_modules
                    .iter()
                    .map(|module| module.source.id()),
            )
            .max()
            .unwrap_or(0)
            .saturating_add(1)
    }

    /// The manifest is TOML with required `package` and `namespaces` fields plus
    /// optional package configuration and dependency tables. Sources are discovered in sorted
    /// path order, and Terrane library dependencies are composed recursively.
    ///
    /// # Errors
    ///
    /// Returns every manifest, dependency, or source file error.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, Vec<PackageLoadError>> {
        load_package_graph(&package_manifest_path(path.as_ref()))
    }

    /// Fetch the locked native dependencies of a package and its buildable consumer tools.
    ///
    /// Accepts a package directory or manifest path. This does not compile, project, or
    /// execute consumers, and does not create or update dependency locks.
    ///
    /// # Errors
    ///
    /// Returns diagnostics for invalid package graphs, missing locks, or unavailable crates.
    pub fn fetch(path: &Path) -> Result<(), String> {
        let manifest = package_manifest_path(path);
        let package = load_package_graph(&manifest).map_err(|errors| {
            errors
                .into_iter()
                .map(|error| error.diagnostic.render(&error.source))
                .collect::<String>()
        })?;
        let roots = crate::consumer_tools::discover_native_roots(&package, &manifest).map_err(
            |failure| {
                failure
                    .located_diagnostics()
                    .map(|(source, diagnostic)| diagnostic.render(source))
                    .collect::<String>()
            },
        )?;
        for (root, lease) in roots {
            crate::native_hydration::hydrate_locked_crates(&root, lease.as_ref())?;
        }
        Ok(())
    }

    pub(crate) fn load_for_testing(path: &Path) -> Result<Self, Vec<PackageLoadError>> {
        use crate::testing::test_load_error;

        let manifest_path = package_manifest_path(path);
        let manifest = read_package_manifest(&manifest_path)?;
        let Some(suite) = &manifest.testing.suite else {
            return load_package_graph_from_parsed(&manifest_path, manifest);
        };

        // A suite is a test-only target, not a dependency of the outer package.
        let root = package_manifest_root(&manifest_path);
        let canonical_root = root.canonicalize().map_err(|error| {
            vec![test_load_error(
                root.to_path_buf(),
                format!("cannot resolve testing package root: {error}"),
            )]
        })?;
        let requested = canonical_root.join(suite);
        let canonical = requested.canonicalize().map_err(|error| {
            vec![test_load_error(
                requested.clone(),
                format!("cannot resolve testing suite manifest: {error}"),
            )]
        })?;
        if !canonical.starts_with(&canonical_root)
            || canonical.parent() == Some(canonical_root.as_path())
            || !canonical.is_file()
        {
            return Err(vec![test_load_error(
                requested,
                "testing suite must be a manifest in a subdirectory of the package".to_owned(),
            )]);
        }
        let selected = read_package_manifest(&canonical)?;
        if selected.testing.suite.is_some() {
            return Err(vec![test_load_error(
                canonical,
                "a selected testing suite cannot select another suite".to_owned(),
            )]);
        }
        load_package_graph_from_parsed(&canonical, selected)
    }

    pub(crate) fn from_tooling_sources(
        manifest_path: &Path,
        manifest_text: &str,
        units: Vec<SourceUnit>,
        testing: bool,
    ) -> Result<Self, Vec<PackageLoadError>> {
        let manifest = parse_manifest(manifest_path, manifest_text)?;
        let root = manifest_path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        let (mut units, external_units): (Vec<_>, Vec<_>) = units.into_iter().partition(|unit| {
            unit.source
                .path()
                .strip_prefix(&root)
                .ok()
                .and_then(Path::parent)
                .is_some_and(|parent| {
                    manifest
                        .namespace_roots
                        .iter()
                        .any(|mapping| parent.starts_with(&mapping.directory))
                })
        });
        let mut errors = Vec::new();
        for unit in &mut units {
            let relative_path = unit
                .source
                .path()
                .strip_prefix(&root)
                .expect("root package unit was partitioned by path");
            let parent = relative_path.parent().unwrap_or_else(|| Path::new(""));
            let mapping = manifest
                .namespace_roots
                .iter()
                .filter(|mapping| parent.starts_with(&mapping.directory))
                .max_by_key(|mapping| mapping.directory.components().count());
            let Some(mapping) = mapping else {
                errors.push(PackageLoadError::unreadable(
                    unit.source.path().to_path_buf(),
                    "snapshot source is outside every declared namespace root",
                ));
                continue;
            };
            let suffix = parent
                .strip_prefix(&mapping.directory)
                .expect("matched namespace directory");
            match expected_namespace(&mapping.namespace, suffix) {
                Ok(namespace) => unit.expected_namespace = Some(namespace),
                Err(message) => errors.push(PackageLoadError::unreadable(
                    unit.source.path().to_path_buf(),
                    message,
                )),
            }
            unit.prelude = manifest.prelude;
            unit.relative_path = relative_path.to_path_buf();
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        let authored_rust_modules =
            load_authored_rust_modules(&root, &manifest.authored_rust_modules, units.len())?;
        let mut package = Self {
            identity: manifest.identity,
            root,
            prelude: manifest.prelude,
            reflection: manifest.reflection,
            executor: manifest.executor,
            artifact: manifest.artifact,
            profile: manifest.profile,
            purpose: PackagePurpose::Production,
            testing: manifest.testing,
            build_toolchain: manifest.build_toolchain,
            target: manifest.target,
            units,
            rust_dependencies: manifest.rust_dependencies,
            authored_rust_modules,
            consumer_tools: manifest.consumer_tools,
            dependency_roots: BTreeMap::new(),
            terrane_dependencies: manifest.terrane_dependencies,
            consumer_configs: manifest.consumer_configs,
            dependency_manifests: vec![manifest_path.to_path_buf()],
            library_source_ids: BTreeSet::new(),
        };
        compose_package_dependencies(manifest_path, &mut package, None)?;
        let mut overlays = external_units
            .into_iter()
            .map(|unit| (unit.source.path().to_path_buf(), unit.source))
            .collect();
        if testing {
            crate::testing::attach_tooling_tier(&mut package, &mut overlays)?;
        }
        overlay_tooling_sources(&mut package, overlays)?;
        Ok(package)
    }
}

pub(crate) fn overlay_tooling_sources(
    package: &mut Package,
    mut overlays: BTreeMap<PathBuf, SourceFile>,
) -> Result<(), Vec<PackageLoadError>> {
    for unit in &mut package.units {
        if overlays.is_empty() {
            return Ok(());
        }
        let path = unit.source.path();
        let overlay = overlays.remove(path).or_else(|| {
            let canonical = path.canonicalize().ok()?;
            overlays.remove(&canonical)
        });
        if let Some(mut overlay) = overlay {
            overlay.package_lease = unit.source.package_lease.take();
            unit.source = overlay.with_id(unit.source.id());
        }
    }
    if overlays.is_empty() {
        return Ok(());
    }
    Err(overlays
        .into_keys()
        .map(|path| {
            PackageLoadError::unreadable(
                path,
                "snapshot source is outside the composed package graph",
            )
        })
        .collect())
}

fn package_manifest_path(path: &Path) -> PathBuf {
    if path.is_dir() {
        path.join(MANIFEST_FILE_NAME)
    } else {
        path.to_path_buf()
    }
}

fn package_manifest_root(manifest_path: &Path) -> &Path {
    manifest_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

fn load_package_graph(manifest_path: &Path) -> Result<Package, Vec<PackageLoadError>> {
    load_package_graph_from_parsed(manifest_path, read_package_manifest(manifest_path)?)
}

pub(crate) fn load_editor_graph(path: &Path) -> Result<(Package, String), Vec<PackageLoadError>> {
    let (manifest, text) = read_manifest_text(path)?;
    Ok((load_package_graph_from_parsed(path, manifest)?, text))
}

fn load_package_graph_from_parsed(
    manifest_path: &Path,
    manifest: ParsedManifest,
) -> Result<Package, Vec<PackageLoadError>> {
    let mut package = load_package_unit_from_parsed(manifest_path, manifest)?;
    compose_package_dependencies(manifest_path, &mut package, None)?;
    Ok(package)
}

/// The tool manifest is canonical. Retain the exporting tree's pin and
/// boundary even when the tool has no remote dependencies of its own.
pub(crate) fn load_consumer_tool(
    manifest: &Path,
    parent: Option<&shared_cache::Lease>,
) -> Result<Package, Vec<PackageLoadError>> {
    let mut package = load_package_unit(manifest)?;
    let origin = parent.and_then(|lease| lease.for_source(manifest));
    compose_package_dependencies(manifest, &mut package, origin)?;
    Ok(package)
}

fn load_package_unit_from_parsed(
    manifest_path: &Path,
    manifest: ParsedManifest,
) -> Result<Package, Vec<PackageLoadError>> {
    let root = package_manifest_root(manifest_path).to_path_buf();
    let units = discover_source_units(&root, &manifest.namespace_roots, manifest.prelude)?;
    let authored_rust_modules =
        load_authored_rust_modules(&root, &manifest.authored_rust_modules, units.len())?;
    Ok(Package {
        identity: manifest.identity,
        root,
        prelude: manifest.prelude,
        reflection: manifest.reflection,
        executor: manifest.executor,
        artifact: manifest.artifact,
        profile: manifest.profile,
        purpose: PackagePurpose::Production,
        testing: manifest.testing,
        build_toolchain: manifest.build_toolchain,
        target: manifest.target,
        units,
        rust_dependencies: manifest.rust_dependencies,
        authored_rust_modules,
        terrane_dependencies: manifest.terrane_dependencies,
        consumer_tools: manifest.consumer_tools,
        dependency_roots: BTreeMap::new(),
        consumer_configs: manifest.consumer_configs,
        dependency_manifests: vec![manifest_path.to_path_buf()],
        library_source_ids: BTreeSet::new(),
    })
}

fn compose_package_dependencies(
    manifest_path: &Path,
    package: &mut Package,
    mut lease: Option<shared_cache::Lease>,
) -> Result<(), Vec<PackageLoadError>> {
    let root_key = package
        .root
        .canonicalize()
        .unwrap_or_else(|_| package.root.clone());
    let mut loaded = BTreeSet::from([root_key.clone()]);
    let mut identities = BTreeMap::from([(package.identity.clone(), root_key.clone())]);
    let mut stack = vec![(root_key, package.identity.clone())];
    let boundary = lease
        .as_ref()
        .and_then(|lease| lease.source_root(manifest_path))
        .map(Path::to_owned);
    compose_dependencies(
        manifest_path,
        package,
        boundary.as_deref(),
        &mut lease,
        &mut loaded,
        &mut identities,
        &mut stack,
    )?;
    if package.target != BuildTarget::Host && !package.rust_dependencies.is_empty() {
        return Err(vec![PackageLoadError::unreadable(
            manifest_path.to_path_buf(),
            "firmware does not support projected Rust dependencies, including those from libraries"
                .to_owned(),
        )]);
    }
    if let Some(lease) = lease {
        // Share the graph's pins with its source snapshots, including overlays.
        for unit in &mut package.units {
            unit.source.package_lease = Some(lease.clone());
        }
        for module in &mut package.authored_rust_modules {
            module.source.package_lease = Some(lease.clone());
        }
    }
    Ok(())
}

/// Read current tool exports without recomposing an already resolved dependency.
/// Tool packages themselves still load their complete current source graph.
pub(crate) fn consumer_tool_exports(
    manifest_path: &Path,
) -> Result<BTreeMap<String, ConsumerToolExport>, Vec<PackageLoadError>> {
    let text = fs::read_to_string(manifest_path).map_err(|error| {
        vec![PackageLoadError::unreadable(
            manifest_path.to_path_buf(),
            format!("cannot read package manifest: {error}"),
        )]
    })?;
    Ok(parse_manifest(manifest_path, &text)?.consumer_tools)
}

fn validate_manifest_semantics(
    manifest_path: &Path,
    text: &str,
    manifest: &ParsedManifest,
) -> Result<(), Vec<PackageLoadError>> {
    if manifest.target != BuildTarget::Host {
        let error = if manifest.artifact != ArtifactKind::Executable {
            Some("firmware requires an executable package")
        } else if manifest.profile.panic != PanicProfile::Abort {
            Some("firmware requires `panic = \"abort\"` in [profile]")
        } else if !manifest.profile.allows("build") {
            Some("firmware hardware support requires the `build` capability")
        } else {
            None
        };
        if let Some(message) = error {
            return Err(vec![manifest_error(
                manifest_path,
                text,
                message,
                Some("target"),
            )]);
        }
    }
    if manifest.artifact == ArtifactKind::Library {
        let namespace_identity = format!("/{}", manifest.identity.trim_start_matches('/'));
        let prefix = format!("{namespace_identity}/");
        if let Some(mapping) = manifest.namespace_roots.iter().find(|mapping| {
            mapping.namespace != namespace_identity && !mapping.namespace.starts_with(&prefix)
        }) {
            return Err(vec![manifest_error(
                manifest_path,
                text,
                format!(
                    "library namespace `{}` must equal or descend from package identity `{}`",
                    mapping.namespace, manifest.identity
                ),
                Some(&mapping.namespace),
            )]);
        }
    }
    Ok(())
}

fn load_package_unit(manifest_path: &Path) -> Result<Package, Vec<PackageLoadError>> {
    load_package_unit_from_parsed(manifest_path, read_package_manifest(manifest_path)?)
}

fn read_package_manifest(manifest_path: &Path) -> Result<ParsedManifest, Vec<PackageLoadError>> {
    read_manifest_text(manifest_path).map(|(manifest, _)| manifest)
}

fn read_manifest_text(
    manifest_path: &Path,
) -> Result<(ParsedManifest, String), Vec<PackageLoadError>> {
    let text = fs::read_to_string(manifest_path).map_err(|error| {
        vec![PackageLoadError::unreadable(
            manifest_path.to_path_buf(),
            format!("cannot read package manifest: {error}"),
        )]
    })?;
    let manifest = parse_manifest(manifest_path, &text)?;
    validate_manifest_semantics(manifest_path, &text, &manifest)?;
    Ok((manifest, text))
}

fn compose_dependencies(
    manifest_path: &Path,
    package: &mut Package,
    source_boundary: Option<&Path>,
    lease: &mut Option<shared_cache::Lease>,
    loaded: &mut BTreeSet<PathBuf>,
    identities: &mut BTreeMap<String, PathBuf>,
    stack: &mut Vec<(PathBuf, String)>,
) -> Result<(), Vec<PackageLoadError>> {
    let dependencies = package.terrane_dependencies.clone();
    for dependency in dependencies {
        let dependency_root =
            resolve_terrane_dependency(&package.root, source_boundary, lease, &dependency)
                .map_err(|message| {
                    vec![dependency_error(manifest_path, &dependency.name, message)]
                })?;
        let dependency_key = dependency_root
            .canonicalize()
            .unwrap_or_else(|_| dependency_root.clone());
        if let Some((_, identity)) = stack.iter().find(|(path, _)| path == &dependency_key) {
            let chain = stack
                .iter()
                .map(|(_, identity)| identity.as_str())
                .chain(std::iter::once(identity.as_str()))
                .collect::<Vec<_>>()
                .join(" -> ");
            return Err(vec![dependency_error(
                manifest_path,
                &dependency.name,
                format!("Terrane dependency cycle detected: {chain}"),
            )]);
        }
        if loaded.contains(&dependency_key) {
            let declared = identities
                .iter()
                .find_map(|(identity, path)| (path == &dependency_key).then_some(identity.as_str()))
                .expect("loaded dependency has a recorded identity");
            verify_dependency_identity(manifest_path, &dependency.name, declared)?;
            continue;
        }
        package
            .dependency_roots
            .insert(dependency.name.clone(), dependency_root.clone());
        let dependency_manifest = dependency_root.join(MANIFEST_FILE_NAME);
        let mut library = load_package_unit(&dependency_manifest)?;
        verify_dependency_identity(manifest_path, &dependency.name, &library.identity)?;
        if library.artifact != ArtifactKind::Library {
            return Err(vec![dependency_error(
                manifest_path,
                &dependency.name,
                format!(
                    "dependency package `{}` must declare `artifact = \"library\"`",
                    library.identity
                ),
            )]);
        }
        if let Some(existing) = identities.get(&library.identity)
            && existing != &dependency_key
        {
            return Err(vec![dependency_error(
                manifest_path,
                &dependency.name,
                format!(
                    "library identity `{}` is already loaded from `{}` and cannot also be loaded from `{}`",
                    library.identity,
                    existing.display(),
                    dependency_key.display()
                ),
            )]);
        }
        identities.insert(library.identity.clone(), dependency_key.clone());
        stack.push((dependency_key.clone(), library.identity.clone()));
        compose_dependencies(
            &dependency_manifest,
            &mut library,
            if matches!(dependency.source, TerraneDependencySource::Path(_)) {
                source_boundary
            } else {
                Some(&dependency_key)
            },
            lease,
            loaded,
            identities,
            stack,
        )?;
        stack.pop();
        package.dependency_roots.extend(
            library
                .dependency_roots
                .iter()
                .map(|(identity, root)| (identity.clone(), root.clone())),
        );
        loaded.insert(dependency_key);
        merge_library(package, library, manifest_path, &dependency.name)?;
    }
    Ok(())
}

fn verify_dependency_identity(
    manifest_path: &Path,
    expected: &str,
    declared: &str,
) -> Result<(), Vec<PackageLoadError>> {
    if expected == declared {
        return Ok(());
    }
    Err(vec![dependency_error(
        manifest_path,
        expected,
        format!(
            "resolved package identity `{declared}` does not match dependency identity `{expected}`"
        ),
    )])
}

fn dependency_error(
    manifest_path: &Path,
    dependency: &str,
    message: impl Into<String>,
) -> PackageLoadError {
    let text = fs::read_to_string(manifest_path).unwrap_or_default();
    let mut headers = vec![
        format!("[terrane-dependencies.{dependency}]"),
        format!("[terrane-dependencies.{dependency:?}]"),
    ];
    if let Some((owner, package)) = dependency_identity_parts(dependency) {
        headers.push(format!("[terrane-dependencies.{owner}.{package}]"));
    }
    let span = headers
        .iter()
        .find_map(|header| {
            text.find(header)
                .map(|start| Span::new(0, start, start + header.len()))
        })
        .or_else(|| {
            text.find("[terrane-dependencies]")
                .map(|start| Span::new(0, start, start + "[terrane-dependencies]".len()))
        });
    PackageLoadError::new(
        manifest_path.to_path_buf(),
        text,
        format!("Terrane dependency `{dependency}`: {}", message.into()),
        span,
    )
}

fn resolve_terrane_dependency(
    root: &Path,
    source_boundary: Option<&Path>,
    lease: &mut Option<shared_cache::Lease>,
    dependency: &TerraneDependency,
) -> Result<PathBuf, String> {
    let resolved = match &dependency.source {
        TerraneDependencySource::Path(path) => {
            let resolved = root.join(path);
            // A downloaded manifest must not use a relative path to load an
            // unrelated entry from its new, shared parent directory.
            if let Some(boundary) = source_boundary {
                let canonical = resolved
                    .canonicalize()
                    .map_err(|error| format!("cannot resolve `{}`: {error}", resolved.display()))?;
                if !canonical.starts_with(boundary) {
                    return Err(format!(
                        "path `{}` escapes the verified package tree",
                        path.display()
                    ));
                }
                canonical
            } else {
                resolved
            }
        }
        TerraneDependencySource::Git { url, tag } => {
            let hash = dependency
                .hash
                .as_deref()
                .expect("Git dependencies are parsed with a required hash");
            with_content_addressed_package_cache(lease, hash, |temporary| {
                clone_git_tag(url, tag, temporary)
            })?
        }
        TerraneDependencySource::Archive { url } => {
            let hash = dependency
                .hash
                .as_deref()
                .expect("archive dependencies are parsed with a required hash");
            with_content_addressed_package_cache(lease, hash, |temporary| {
                crate::package_archive::unpack_source_archive(url, temporary)
            })?
        }
    };
    if !resolved.is_dir() {
        return Err(format!(
            "source directory `{}` does not exist",
            resolved.display()
        ));
    }
    if matches!(dependency.source, TerraneDependencySource::Path(_))
        && let Some(expected) = dependency.hash.as_deref()
    {
        let actual = source_tree_hash(&resolved)?;
        if actual != expected {
            return Err(format!(
                "source hash mismatch: expected `{expected}`, found `{actual}`"
            ));
        }
    }
    Ok(resolved)
}

fn with_content_addressed_package_cache(
    lease: &mut Option<shared_cache::Lease>,
    hash: &str,
    stage: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let digest = hash
        .strip_prefix("sha256:")
        .expect("validated dependency hash");
    let key = digest.as_bytes();
    let valid = |path: &Path| {
        fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
            && hash_source_tree(path, TreeMode::Cached).is_ok_and(|actual| actual == hash)
    };
    let retain =
        |lease: &mut Option<shared_cache::Lease>, entry: &shared_cache::Entry, path: PathBuf| {
            lease
                .get_or_insert_with(shared_cache::Lease::default)
                .retain(entry, &path)
                .map_err(|error| format!("cannot retain shared package sources: {error}"))?;
            Ok(path)
        };
    let entry = shared_cache::read(Kind::Packages, key)
        .map_err(|error| format!("cannot read shared package cache: {error}"))?;
    let destination = entry.path().join("source");
    if valid(&destination) {
        return retain(lease, &entry, destination);
    }
    // Never upgrade a reader in place: competing misses must release their
    // shared locks before waiting for a publisher, then check its result.
    drop(entry);
    let entry = shared_cache::lock(Kind::Packages, key)
        .map_err(|error| format!("cannot lock shared package cache: {error}"))?;
    if valid(&destination) {
        return retain(lease, &entry, destination);
    }
    if !entry
        .can_repair_package()
        .map_err(|error| format!("cannot check package lease: {error}"))?
    {
        return Err(format!(
            "cached package `{hash}` is damaged and still in use"
        ));
    }
    remove_package_cache_path(&destination)?;
    let staging = entry.path().join("stage");
    remove_package_cache_path(&staging)?;
    fs::create_dir(&staging)
        .map_err(|error| format!("cannot create temporary package cache: {error}"))?;
    let temporary = staging.join("source");
    let result = (|| {
        stage(&temporary)?;
        let actual = hash_source_tree(&temporary, TreeMode::Staged)?;
        if actual != hash {
            return Err(format!(
                "source hash mismatch: expected `{hash}`, found `{actual}`"
            ));
        }
        fs::rename(&temporary, &destination)
            .map_err(|error| format!("cannot publish package cache entry: {error}"))?;
        Ok(())
    })();
    let cleanup = remove_package_cache_path(&staging);
    result?;
    cleanup?;
    retain(lease, &entry, destination)
}

fn remove_package_cache_path(path: &Path) -> Result<(), String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("cannot inspect package cache path: {error}")),
    };
    if metadata.file_type().is_symlink() {
        fs::remove_file(path).map_err(|error| format!("cannot remove package cache link: {error}"))
    } else if metadata.is_dir() {
        fs::remove_dir_all(path)
            .map_err(|error| format!("cannot remove package cache path: {error}"))
    } else {
        fs::remove_file(path).map_err(|error| format!("cannot remove package cache file: {error}"))
    }
}

fn clone_git_tag(url: &str, tag: &str, destination: &Path) -> Result<(), String> {
    let output = Command::new("git")
        .args([
            "clone",
            "--depth",
            "1",
            "--single-branch",
            "--branch",
            tag,
            "--",
        ])
        .arg(url)
        .arg(destination)
        .output()
        .map_err(|error| format!("cannot launch Git: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cannot clone tag `{tag}` from `{url}`: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let tagged = Command::new("git")
        .arg("-C")
        .arg(destination)
        .args([
            "rev-parse",
            "--verify",
            &format!("refs/tags/{tag}^{{commit}}"),
        ])
        .output()
        .map_err(|error| format!("cannot inspect cloned Git tag: {error}"))?;
    if !tagged.status.success() {
        return Err(format!("Git reference `{tag}` is not a tag"));
    }
    let head = Command::new("git")
        .arg("-C")
        .arg(destination)
        .args(["rev-parse", "--verify", "HEAD"])
        .output()
        .map_err(|error| format!("cannot inspect cloned Git revision: {error}"))?;
    if !head.status.success() || head.stdout != tagged.stdout {
        return Err(format!(
            "Git checkout does not resolve exactly to tag `{tag}`"
        ));
    }
    Ok(())
}

fn with_git_tag<T>(
    url: &str,
    tag: &str,
    inspect: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| format!("system clock is before the Unix epoch: {error}"))?
        .as_nanos();
    let temporary = std::env::temp_dir().join(format!(
        "terrane-package-hash-{}-{nonce}",
        std::process::id()
    ));
    let result = clone_git_tag(url, tag, &temporary).and_then(|()| inspect(&temporary));
    let cleanup = fs::remove_dir_all(&temporary);
    if let Err(error) = &result {
        return Err(error.clone());
    }
    if let Err(error) = cleanup
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(format!("cannot remove temporary Git checkout: {error}"));
    }
    result
}

/// Clones one exact Git tag and computes its deterministic Terrane package source hash.
///
/// # Errors
///
/// Returns an error when Git cannot clone or verify the tag, or when the checked-out source tree
/// cannot be hashed.
pub fn git_source_tree_hash(url: &str, tag: &str) -> Result<String, String> {
    with_git_tag(url, tag, source_tree_hash)
}

/// Reads the identity and deterministic source hash of a Terrane library at one exact Git tag.
///
/// # Errors
///
/// Returns an error when Git cannot clone or verify the tag, or when the checkout is not a valid
/// Terrane library package.
pub fn git_library_metadata(url: &str, tag: &str) -> Result<(String, String), String> {
    with_git_tag(url, tag, |root| {
        let hash = source_tree_hash(root)?;
        let package = Package::load(root).map_err(|errors| {
            errors
                .into_iter()
                .map(|error| error.diagnostic.message)
                .collect::<Vec<_>>()
                .join("; ")
        })?;
        if package.artifact != ArtifactKind::Library {
            return Err(format!(
                "package `{}` must declare `artifact = \"library\"`",
                package.identity
            ));
        }
        Ok((package.identity, hash))
    })
}

/// Downloads and hashes one Terrane source archive as a normalized package source tree.
///
/// # Errors
///
/// Returns an error if the archive cannot be downloaded, extracted, or hashed.
pub fn archive_source_tree_hash(url: &str) -> Result<String, String> {
    crate::package_archive::with_source_archive(url, source_tree_hash)
}

/// Reads the identity and deterministic source hash of a Terrane library source archive.
///
/// # Errors
///
/// Returns an error if the archive cannot be downloaded, extracted, hashed, or loaded as a library.
pub fn archive_library_metadata(url: &str) -> Result<(String, String), String> {
    crate::package_archive::with_source_archive(url, |root| {
        let hash = source_tree_hash(root)?;
        let package = Package::load(root).map_err(|errors| {
            errors
                .into_iter()
                .map(|error| error.diagnostic.message)
                .collect::<Vec<_>>()
                .join("; ")
        })?;
        if package.artifact != ArtifactKind::Library {
            return Err(format!(
                "package `{}` must declare `artifact = \"library\"`",
                package.identity
            ));
        }
        Ok((package.identity, hash))
    })
}

/// Computes the deterministic content hash used by Terrane package dependency declarations.
///
/// # Errors
///
/// Returns an error when the tree cannot be read, contains a symbolic link, or has a non-UTF-8
/// relative path.
pub fn source_tree_hash(root: &Path) -> Result<String, String> {
    hash_source_tree(root, TreeMode::Local)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TreeMode {
    Local,
    Staged,
    Cached,
}

fn hash_source_tree(root: &Path, mode: TreeMode) -> Result<String, String> {
    fn collect(
        root: &Path,
        directory: &Path,
        files: &mut Vec<PathBuf>,
        mode: TreeMode,
    ) -> Result<(), String> {
        let mut entries = fs::read_dir(directory)
            .map_err(|error| format!("cannot read source tree: {error}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("cannot read source tree entry: {error}"))?;
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries {
            let path = entry.path();
            let name = entry.file_name();
            let file_type = entry
                .file_type()
                .map_err(|error| format!("cannot inspect source tree entry: {error}"))?;
            if file_type.is_symlink() {
                return Err(format!(
                    "source tree contains unsupported symbolic link `{}`",
                    path.display()
                ));
            }
            if mode != TreeMode::Local && name.as_encoded_bytes().contains(&b'\\') {
                return Err(format!("ambiguous package cache path `{}`", path.display()));
            }
            if file_type.is_dir() {
                if name != ".git" && name != ".trn" {
                    collect(root, &path, files, mode)?;
                } else {
                    match mode {
                        TreeMode::Local => {}
                        TreeMode::Staged => remove_package_cache_path(&path)?,
                        TreeMode::Cached => {
                            return Err(format!(
                                "unverified metadata in package cache `{}`",
                                path.display()
                            ));
                        }
                    }
                }
            } else if file_type.is_file() {
                files.push(
                    path.strip_prefix(root)
                        .expect("walked source path is below root")
                        .to_path_buf(),
                );
            } else if mode != TreeMode::Local {
                return Err(format!(
                    "unsupported package cache entry `{}`",
                    path.display()
                ));
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    collect(root, root, &mut files, mode)?;
    files.sort();
    let mut hasher = Sha256::new();
    for relative in files {
        let path = relative
            .to_str()
            .ok_or_else(|| "source tree contains a non-UTF-8 path".to_owned())?
            .replace('\\', "/");
        let contents = fs::read(root.join(&relative))
            .map_err(|error| format!("cannot read source tree file `{path}`: {error}"))?;
        hasher.update((path.len() as u64).to_le_bytes());
        hasher.update(path.as_bytes());
        hasher.update((contents.len() as u64).to_le_bytes());
        hasher.update(contents);
    }
    Ok(format!("sha256:{:x}", hasher.finalize()))
}

fn merge_library(
    package: &mut Package,
    mut library: Package,
    manifest_path: &Path,
    dependency_name: &str,
) -> Result<(), Vec<PackageLoadError>> {
    for dependency in &library.rust_dependencies {
        if let Some(existing) = package
            .rust_dependencies
            .iter()
            .find(|existing| existing.name == dependency.name)
        {
            if existing != dependency {
                return Err(vec![dependency_error(
                    manifest_path,
                    dependency_name,
                    format!(
                        "Rust dependency alias `{}` conflicts with another package",
                        dependency.name
                    ),
                )]);
            }
        } else {
            package.rust_dependencies.push(dependency.clone());
        }
        for effect in std::iter::once("build").chain(dependency.effects.iter().map(String::as_str))
        {
            if !package.profile.allows(effect) {
                return Err(vec![dependency_error(
                    manifest_path,
                    dependency_name,
                    format!(
                        "profile `{}` forbids effect `{effect}` required by Rust dependency `{}`",
                        package.profile.name, dependency.name
                    ),
                )]);
            }
        }
    }
    for module in &library.authored_rust_modules {
        if package
            .authored_rust_modules
            .iter()
            .any(|existing| existing.name == module.name)
        {
            return Err(vec![dependency_error(
                manifest_path,
                dependency_name,
                format!(
                    "authored Rust module `{}` conflicts with another package",
                    module.name
                ),
            )]);
        }
        if !package.profile.allows("build") {
            return Err(vec![dependency_error(
                manifest_path,
                dependency_name,
                format!(
                    "profile `{}` forbids effect `build` required by authored Rust module `{}`",
                    package.profile.name, module.name
                ),
            )]);
        }
    }
    let prefix = dependency_mount_path(&library.identity);
    let mut id = package.next_source_id();
    for mut unit in library.units.drain(..) {
        unit.relative_path = prefix.join(&unit.relative_path);
        unit.source = unit.source.with_id(id);
        package.library_source_ids.insert(id);
        package.units.push(unit);
        id = id.saturating_add(1);
    }
    for mut module in library.authored_rust_modules.drain(..) {
        module.relative_path = prefix.join(&module.relative_path);
        module.source = module.source.with_id(id);
        package.authored_rust_modules.push(module);
        id = id.saturating_add(1);
    }
    package.dependency_roots.extend(library.dependency_roots);
    package
        .dependency_manifests
        .extend(library.dependency_manifests);
    package
        .rust_dependencies
        .sort_by(|left, right| left.name.cmp(&right.name));
    Ok(())
}

struct ParsedManifest {
    identity: String,
    prelude: bool,
    artifact: ArtifactKind,
    reflection: ReflectionProfile,
    build_toolchain: BuildToolchain,
    target: BuildTarget,
    executor: ExecutorProfile,
    profile: CapabilityProfile,
    testing: crate::testing::TestConfiguration,
    namespace_roots: Vec<NamespaceRoot>,
    rust_dependencies: Vec<RustDependency>,
    authored_rust_modules: Vec<(String, PathBuf)>,
    terrane_dependencies: Vec<TerraneDependency>,
    consumer_tools: BTreeMap<String, ConsumerToolExport>,
    consumer_configs: Vec<ConsumerConfig>,
}

#[derive(Clone, Debug)]
struct NamespaceRoot {
    namespace: String,
    directory: PathBuf,
}

#[expect(
    clippy::too_many_lines,
    reason = "linear validation of one manifest table"
)]
fn parse_manifest(
    manifest_path: &Path,
    text: &str,
) -> Result<ParsedManifest, Vec<PackageLoadError>> {
    let table = text.parse::<toml::Table>().map_err(|error| {
        let span = error
            .span()
            .map(|range| Span::new(0, range.start, range.end));
        vec![PackageLoadError::new(
            manifest_path.to_path_buf(),
            text.to_owned(),
            format!("invalid TOML: {error}"),
            span,
        )]
    })?;
    let mut errors = Vec::new();
    for key in table.keys() {
        if !matches!(
            key.as_str(),
            "package"
                | "prelude"
                | "artifact"
                | "reflection"
                | "executor"
                | "rust-toolchain"
                | "target"
                | "required-pins"
                | "profile"
                | "testing"
                | "namespaces"
                | "terrane-dependencies"
                | "rust-dependencies"
                | "rust-modules"
                | "consumers"
                | "consumer-tools"
        ) {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("unknown manifest field `{key}`"),
                Some(key),
            ));
        }
    }
    let identity = match table.get("package") {
        Some(toml::Value::String(value)) if !value.is_empty() => Some(value.clone()),
        Some(_) => {
            errors.push(manifest_error(
                manifest_path,
                text,
                "`package` must be a non-empty string",
                Some("package"),
            ));
            None
        }
        None => {
            errors.push(manifest_error(
                manifest_path,
                text,
                "missing `package` identity",
                None,
            ));
            None
        }
    };
    let artifact = match table.get("artifact") {
        None => ArtifactKind::Executable,
        Some(toml::Value::String(value)) if value == "executable" => ArtifactKind::Executable,
        Some(toml::Value::String(value)) if value == "dynamic-library" => {
            ArtifactKind::DynamicLibrary
        }
        Some(toml::Value::String(value)) if value == "library" => ArtifactKind::Library,
        Some(_) => {
            errors.push(manifest_error(
                manifest_path,
                text,
                "`artifact` must be either `executable` or `dynamic-library`, or `library`",
                Some("artifact"),
            ));
            ArtifactKind::Executable
        }
    };
    let target = table
        .get("target")
        .map_or(Some("host"), toml::Value::as_str);
    let target = match (target, table.get("required-pins")) {
        (Some("host"), None) => BuildTarget::Host,
        (Some("host"), Some(_)) => {
            errors.push(manifest_error(
                manifest_path,
                text,
                "`required-pins` requires `target = \"firmware\"`",
                Some("required-pins"),
            ));
            BuildTarget::Host
        }
        (Some("firmware"), pins) => match crate::firmware::FirmwareTarget::parse(pins) {
            Ok(target) => BuildTarget::Firmware(target),
            Err(message) => {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    message,
                    Some("required-pins"),
                ));
                BuildTarget::Host
            }
        },
        _ => {
            errors.push(manifest_error(
                manifest_path,
                text,
                "`target` must be `host` or `firmware`; select a board or chip with `--board`",
                Some("target"),
            ));
            BuildTarget::Host
        }
    };
    let prelude = match table.get("prelude") {
        Some(toml::Value::Boolean(value)) => *value,
        Some(_) => {
            errors.push(manifest_error(
                manifest_path,
                text,
                "`prelude` must be a boolean",
                Some("prelude"),
            ));
            true
        }
        None => true,
    };
    let build_toolchain = match table.get("rust-toolchain") {
        None => BuildToolchain::Pinned,
        Some(toml::Value::String(value)) if value == "pinned" => BuildToolchain::Pinned,
        Some(toml::Value::String(value)) if value == "system" => BuildToolchain::System,
        Some(_) => {
            errors.push(manifest_error(
                manifest_path,
                text,
                "`rust-toolchain` must be either `pinned` or `system`",
                Some("rust-toolchain"),
            ));
            BuildToolchain::Pinned
        }
    };
    let reflection = match table.get("reflection") {
        Some(toml::Value::String(value)) if value == "ordinary" => ReflectionProfile::Ordinary,
        Some(toml::Value::String(value)) if value == "minimal" => ReflectionProfile::Minimal,
        Some(_) => {
            errors.push(manifest_error(
                manifest_path,
                text,
                "`reflection` must be either `ordinary` or `minimal`",
                Some("reflection"),
            ));
            ReflectionProfile::Ordinary
        }
        None => ReflectionProfile::Ordinary,
    };
    let executor = match table.get("executor") {
        Some(toml::Value::String(value)) if value == "cooperative" => ExecutorProfile::Cooperative,
        Some(toml::Value::String(value)) if value == "threaded" => ExecutorProfile::Threaded,
        Some(_) => {
            errors.push(manifest_error(
                manifest_path,
                text,
                "`executor` must be either `cooperative` or `threaded`",
                Some("executor"),
            ));
            ExecutorProfile::Threaded
        }
        None => ExecutorProfile::Threaded,
    };
    let profile = parse_capability_profile(manifest_path, text, &table, &mut errors);
    let namespace_roots = parse_namespace_roots(manifest_path, text, &table, &mut errors);
    let rust_dependencies = parse_rust_dependencies(manifest_path, text, &table, &mut errors);
    let terrane_dependencies = parse_terrane_dependencies(manifest_path, text, &table, &mut errors);
    let authored_rust_modules =
        parse_authored_rust_modules(manifest_path, text, &table, &mut errors);
    if !authored_rust_modules.is_empty() && !profile.allows("build") {
        errors.push(manifest_error(
            manifest_path,
            text,
            format!(
                "profile `{}` forbids effect `build` required by authored Rust modules",
                profile.name
            ),
            Some("rust-modules"),
        ));
    }
    for dependency in &rust_dependencies {
        for effect in std::iter::once("build").chain(dependency.effects.iter().map(String::as_str))
        {
            if !profile.allows(effect) {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!(
                        "profile `{}` forbids effect `{effect}` required by Rust dependency `{}`",
                        profile.name, dependency.name
                    ),
                    Some(&dependency.name),
                ));
            }
        }
    }
    let consumer_tools = parse_consumer_tools(manifest_path, text, &table, &mut errors);
    let consumer_configs = parse_consumers(manifest_path, text, &table, &mut errors);
    let testing = match crate::testing::parse_configuration(manifest_path, text, &table, &profile) {
        Ok(configuration) => Some(configuration),
        Err(mut testing_errors) => {
            errors.append(&mut testing_errors);
            None
        }
    };
    if errors.is_empty() {
        Ok(ParsedManifest {
            identity: identity.expect("validated package identity"),
            prelude,
            reflection,
            artifact,
            build_toolchain,
            target,
            executor,
            profile,
            namespace_roots,
            rust_dependencies,
            authored_rust_modules,
            terrane_dependencies,
            consumer_tools,
            consumer_configs,
            testing: testing.expect("validated testing configuration"),
        })
    } else {
        Err(errors)
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "linear validation of one dependency declaration table"
)]
fn parse_terrane_dependencies(
    manifest_path: &Path,
    text: &str,
    table: &toml::Table,
    errors: &mut Vec<PackageLoadError>,
) -> Vec<TerraneDependency> {
    let Some(value) = table.get("terrane-dependencies") else {
        return Vec::new();
    };
    let Some(dependencies) = value.as_table() else {
        errors.push(manifest_error(
            manifest_path,
            text,
            "`terrane-dependencies` must be a table",
            Some("terrane-dependencies"),
        ));
        return Vec::new();
    };
    let mut entries = Vec::<(String, &toml::Value)>::new();
    for (key, value) in dependencies {
        if let Some(identity) = normalize_dependency_key(key) {
            entries.push((identity, value));
            continue;
        }
        let Some(owner_table) = value
            .as_table()
            .filter(|table| table.values().all(toml::Value::is_table))
        else {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("Terrane dependency `{key}` must use a canonical owner/package identity; ownerless dependencies are reserved for core and unsupported"),
                Some(key),
            ));
            continue;
        };
        if owner_table.is_empty() {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("Terrane dependency owner `{key}` must contain at least one package"),
                Some(key),
            ));
            continue;
        }
        for (package, declaration) in owner_table {
            let identity = format!("{key}/{package}");
            if dependency_identity_parts(&identity).is_none() {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!(
                        "invalid Terrane dependency identity `{identity}`; expected owner/package"
                    ),
                    Some(key),
                ));
                continue;
            }
            entries.push((identity, declaration));
        }
    }
    entries.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    let mut duplicate = false;
    for pair in entries.windows(2) {
        if pair[0].0 == pair[1].0 {
            duplicate = true;
            errors.push(manifest_error(
                manifest_path,
                text,
                format!(
                    "duplicate Terrane dependency identity `{}` after normalization",
                    pair[1].0
                ),
                Some(&pair[1].0),
            ));
        }
    }
    if duplicate {
        return Vec::new();
    }
    entries
        .into_iter()
        .filter_map(|(name, value)| {
            let Some(fields) = value.as_table() else {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("Terrane dependency `{name}` must be a table"),
                    Some(&name),
                ));
                return None;
            };
            for field in fields.keys() {
                if !matches!(field.as_str(), "path" | "git" | "archive" | "tag" | "hash") {
                    errors.push(manifest_error(
                        manifest_path,
                        text,
                        format!("unknown field `{field}` in Terrane dependency `{name}`"),
                        Some(field),
                    ));
                }
            }
            let path = fields.get("path").and_then(toml::Value::as_str);
            let git = fields.get("git").and_then(toml::Value::as_str);
            let archive = fields.get("archive").and_then(toml::Value::as_str);
            let tag = fields.get("tag").and_then(toml::Value::as_str);
            let hash = fields.get("hash").and_then(toml::Value::as_str);
            if fields.get("path").is_some_and(|value| !value.is_str())
                || fields.get("git").is_some_and(|value| !value.is_str())
                || fields.get("archive").is_some_and(|value| !value.is_str())
                || fields.get("tag").is_some_and(|value| !value.is_str())
                || fields.get("hash").is_some_and(|value| !value.is_str())
            {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("Terrane dependency `{name}` fields must be strings"),
                    Some(&name),
                ));
                return None;
            }
            let source = match (path, git, archive) {
                (Some(path), None, None) => {
                    let path = Path::new(path);
                    let Some(path) = (!path.as_os_str().is_empty() && !path.is_absolute())
                        .then(|| path.to_path_buf())
                    else {
                        errors.push(manifest_error(
                            manifest_path,
                            text,
                            format!("Terrane dependency `{name}` path must be relative"),
                            Some(&name),
                        ));
                        return None;
                    };
                    if tag.is_some() {
                        errors.push(manifest_error(
                            manifest_path,
                            text,
                            format!("local Terrane dependency `{name}` cannot declare `tag`"),
                            Some("tag"),
                        ));
                        return None;
                    }
                    TerraneDependencySource::Path(path)
                }
                (None, Some(url), None) if !url.is_empty() => {
                    let Some(tag) = tag.filter(|tag| !tag.is_empty()) else {
                        errors.push(manifest_error(
                            manifest_path,
                            text,
                            format!("Git Terrane dependency `{name}` requires a non-empty `tag`"),
                            Some(&name),
                        ));
                        return None;
                    };
                    if hash.is_none() {
                        errors.push(manifest_error(
                            manifest_path,
                            text,
                            format!("Git Terrane dependency `{name}` requires `hash`"),
                            Some(&name),
                        ));
                        return None;
                    }
                    TerraneDependencySource::Git {
                        url: url.to_owned(),
                        tag: tag.to_owned(),
                    }
                }
                (None, None, Some(url)) if !url.is_empty() => {
                    if tag.is_some() {
                        errors.push(manifest_error(
                            manifest_path,
                            text,
                            format!("archive Terrane dependency `{name}` cannot declare `tag`"),
                            Some("tag"),
                        ));
                        return None;
                    }
                    if hash.is_none() {
                        errors.push(manifest_error(
                            manifest_path,
                            text,
                            format!("archive Terrane dependency `{name}` requires `hash`"),
                            Some(&name),
                        ));
                        return None;
                    }
                    TerraneDependencySource::Archive {
                        url: url.to_owned(),
                    }
                }
                _ => {
                    errors.push(manifest_error(
                        manifest_path,
                        text,
                        format!(
                            "Terrane dependency `{name}` must declare exactly one of `path`, `git`, or `archive`"
                        ),
                        Some(&name),
                    ));
                    return None;
                }
            };
            let hash = match hash {
                Some(hash) if valid_tree_hash(hash) => Some(hash.to_owned()),
                Some(hash) => {
                    errors.push(manifest_error(
                        manifest_path,
                        text,
                        format!(
                            "Terrane dependency `{name}` hash must be `sha256:` followed by 64 lowercase hexadecimal digits"
                        ),
                        Some(hash),
                    ));
                    return None;
                }
                None => None,
            };
            Some(TerraneDependency {
                name,
                source,
                hash,
            })
        })
        .collect()
}

fn valid_tree_hash(hash: &str) -> bool {
    hash.strip_prefix("sha256:").is_some_and(|digest| {
        digest.len() == 64
            && digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
    })
}

fn parse_authored_rust_modules(
    manifest_path: &Path,
    text: &str,
    table: &toml::Table,
    errors: &mut Vec<PackageLoadError>,
) -> Vec<(String, PathBuf)> {
    let Some(value) = table.get("rust-modules") else {
        return Vec::new();
    };
    let Some(modules) = value.as_table() else {
        errors.push(manifest_error(
            manifest_path,
            text,
            "`rust-modules` must be a table mapping module names to relative `.rs` paths",
            Some("rust-modules"),
        ));
        return Vec::new();
    };
    modules
        .iter()
        .filter_map(|(name, value)| {
            if syn::parse_str::<syn::Ident>(name).is_err() {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("authored Rust module name `{name}` is not a Rust identifier"),
                    Some(name),
                ));
                return None;
            }
            let Some(path) = value.as_str().and_then(normalized_relative_directory) else {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("authored Rust module `{name}` must name a relative `.rs` path"),
                    Some(name),
                ));
                return None;
            };
            if path.extension().and_then(|extension| extension.to_str()) != Some("rs") {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("authored Rust module `{name}` path must end in `.rs`"),
                    Some(name),
                ));
                return None;
            }
            Some((name.clone(), path))
        })
        .collect()
}

fn load_authored_rust_modules(
    root: &Path,
    modules: &[(String, PathBuf)],
    source_id_start: usize,
) -> Result<Vec<AuthoredRustModule>, Vec<PackageLoadError>> {
    let mut loaded = Vec::with_capacity(modules.len());
    let mut errors = Vec::new();
    for (offset, (name, relative_path)) in modules.iter().enumerate() {
        let path = root.join(relative_path);
        let Ok(source_id) = u32::try_from(source_id_start + offset) else {
            errors.push(PackageLoadError::unreadable(
                path,
                "package has too many source units",
            ));
            continue;
        };
        match fs::read_to_string(&path) {
            Ok(text) => loaded.push(AuthoredRustModule {
                name: name.clone(),
                relative_path: relative_path.clone(),
                source: SourceFile::loaded(source_id, path, text),
            }),
            Err(error) => errors.push(PackageLoadError::unreadable(
                path,
                format!("cannot read authored Rust module: {error}"),
            )),
        }
    }
    if errors.is_empty() {
        Ok(loaded)
    } else {
        Err(errors)
    }
}

fn parse_capability_profile(
    manifest_path: &Path,
    text: &str,
    table: &toml::Table,
    errors: &mut Vec<PackageLoadError>,
) -> CapabilityProfile {
    let Some(value) = table.get("profile") else {
        return CapabilityProfile::unrestricted();
    };
    let Some(fields) = value.as_table() else {
        errors.push(manifest_error(
            manifest_path,
            text,
            "`profile` must be a table",
            Some("profile"),
        ));
        return CapabilityProfile::unrestricted();
    };
    for key in fields.keys() {
        if !matches!(key.as_str(), "name" | "capabilities" | "panic") {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("unknown profile field `{key}`"),
                Some(key),
            ));
        }
    }
    let name = fields
        .get("name")
        .and_then(toml::Value::as_str)
        .unwrap_or("default")
        .to_owned();
    let capabilities = match fields.get("capabilities") {
        Some(toml::Value::Array(values)) if values.iter().all(|value| value.as_str().is_some()) => {
            let values = values
                .iter()
                .filter_map(toml::Value::as_str)
                .collect::<Vec<_>>();
            for capability in &values {
                if !is_capability_name(capability) {
                    errors.push(manifest_error(
                        manifest_path,
                        text,
                        format!("unknown profile capability `{capability}`"),
                        Some(capability),
                    ));
                }
            }
            Some(values.into_iter().map(str::to_owned).collect())
        }
        Some(_) => {
            errors.push(manifest_error(
                manifest_path,
                text,
                "profile `capabilities` must be an array of strings",
                Some("capabilities"),
            ));
            Some(BTreeSet::new())
        }
        None => None,
    };
    let panic = match fields.get("panic") {
        Some(toml::Value::String(value)) if value == "unwind" => PanicProfile::Unwind,
        Some(toml::Value::String(value)) if value == "abort" => PanicProfile::Abort,
        Some(_) => {
            errors.push(manifest_error(
                manifest_path,
                text,
                "profile `panic` must be either `unwind` or `abort`",
                Some("panic"),
            ));
            PanicProfile::Unwind
        }
        None => PanicProfile::Unwind,
    };
    CapabilityProfile {
        name,
        capabilities,
        panic,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "linear validation keeps every dependency field diagnostic together"
)]
fn parse_rust_dependencies(
    manifest_path: &Path,
    text: &str,
    table: &toml::Table,
    errors: &mut Vec<PackageLoadError>,
) -> Vec<RustDependency> {
    let Some(value) = table.get("rust-dependencies") else {
        return Vec::new();
    };
    let Some(dependencies) = value.as_table() else {
        errors.push(manifest_error(
            manifest_path,
            text,
            "`rust-dependencies` must be a table",
            Some("rust-dependencies"),
        ));
        return Vec::new();
    };
    let mut parsed = Vec::new();
    for (name, value) in dependencies {
        let Some(fields) = value.as_table() else {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("Rust dependency `{name}` must be a table"),
                Some(name),
            ));
            continue;
        };
        for key in fields.keys() {
            if !matches!(
                key.as_str(),
                "package" | "version" | "features" | "default-features" | "target" | "effects"
            ) {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("unknown field `{key}` in Rust dependency `{name}`"),
                    Some(key),
                ));
            }
        }
        let package = fields
            .get("package")
            .and_then(toml::Value::as_str)
            .unwrap_or(name);
        let Some(version) = fields.get("version").and_then(toml::Value::as_str) else {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("Rust dependency `{name}` requires a string `version`"),
                Some(name),
            ));
            continue;
        };
        let features = match fields.get("features") {
            None => Vec::new(),
            Some(toml::Value::Array(values))
                if values.iter().all(|value| value.as_str().is_some()) =>
            {
                values
                    .iter()
                    .filter_map(toml::Value::as_str)
                    .map(str::to_owned)
                    .collect()
            }
            Some(_) => {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("Rust dependency `{name}` has a non-string `features` entry"),
                    Some(name),
                ));
                continue;
            }
        };
        let effects = match fields.get("effects") {
            None => Vec::new(),
            Some(toml::Value::Array(values))
                if values.iter().all(|value| value.as_str().is_some()) =>
            {
                let values = values
                    .iter()
                    .filter_map(toml::Value::as_str)
                    .collect::<Vec<_>>();
                for effect in &values {
                    if !is_capability_name(effect) {
                        errors.push(manifest_error(
                            manifest_path,
                            text,
                            format!("Rust dependency `{name}` declares unknown effect `{effect}`"),
                            Some(effect),
                        ));
                    }
                }
                values.into_iter().map(str::to_owned).collect()
            }
            Some(_) => {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("Rust dependency `{name}` has a non-string `effects` entry"),
                    Some(name),
                ));
                continue;
            }
        };
        let default_features = match fields.get("default-features") {
            None => true,
            Some(toml::Value::Boolean(value)) => *value,
            Some(_) => {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("Rust dependency `{name}` has a non-boolean `default-features`"),
                    Some(name),
                ));
                continue;
            }
        };
        let target = match fields.get("target") {
            None => None,
            Some(toml::Value::String(value)) => Some(value.clone()),
            Some(_) => {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("Rust dependency `{name}` has a non-string `target`"),
                    Some(name),
                ));
                continue;
            }
        };
        parsed.push(RustDependency {
            name: name.clone(),
            package: package.to_owned(),
            version: version.to_owned(),
            features,
            default_features,
            target,
            effects,
        });
    }
    parsed.sort_by(|left, right| left.name.cmp(&right.name));
    parsed
}

fn parse_namespace_roots(
    manifest_path: &Path,
    text: &str,
    table: &toml::Table,
    errors: &mut Vec<PackageLoadError>,
) -> Vec<NamespaceRoot> {
    let Some(toml::Value::Table(mappings)) = table.get("namespaces") else {
        errors.push(manifest_error(
            manifest_path,
            text,
            "package must declare a non-empty `namespaces` mapping table",
            Some("namespaces"),
        ));
        return Vec::new();
    };
    if mappings.is_empty() {
        errors.push(manifest_error(
            manifest_path,
            text,
            "`namespaces` must be a non-empty mapping table",
            Some("namespaces"),
        ));
    }
    let mut directories = BTreeMap::<PathBuf, String>::new();
    let mut roots = Vec::new();
    for (namespace, value) in mappings {
        if namespace == "/" {
            errors.push(manifest_error(
                manifest_path,
                text,
                "namespace root `/` cannot be declared by a source file",
                Some(namespace),
            ));
            continue;
        }
        let path = namespace.trim_start_matches('/');
        if let Some(segment) = path
            .split('/')
            .find(|segment| !valid_namespace_segment(segment))
        {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("namespace segment `{segment}` must match `[a-z]([a-z0-9]|-[a-z0-9])*`"),
                Some(namespace),
            ));
            continue;
        }
        if let Some(segment) = path
            .split('/')
            .find(|segment| reserved_namespace_segment(segment))
        {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("namespace segment `{segment}` is reserved"),
                Some(namespace),
            ));
            continue;
        }
        let canonical = format!("/{path}");
        let Some(directory) = value.as_str().and_then(normalized_relative_directory) else {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("directory for namespace root `{namespace}` must be a relative path"),
                Some(namespace),
            ));
            continue;
        };
        if let Some(existing) = directories.insert(directory.clone(), namespace.clone()) {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!(
                    "namespace roots `{existing}` and `{namespace}` map to the same directory `{}`",
                    directory.display()
                ),
                Some(namespace),
            ));
            continue;
        }
        roots.push(NamespaceRoot {
            namespace: canonical,
            directory,
        });
    }
    roots.sort_by(|left, right| left.namespace.cmp(&right.namespace));
    roots
}

fn manifest_error(
    path: &Path,
    text: &str,
    message: impl Into<String>,
    needle: Option<&str>,
) -> PackageLoadError {
    let span = needle.and_then(|needle| {
        text.find(needle)
            .map(|start| Span::new(0, start, start + needle.len()))
    });
    PackageLoadError::new(path.to_path_buf(), text.to_owned(), message, span)
}

fn discover_source_units(
    root: &Path,
    namespace_roots: &[NamespaceRoot],
    prelude: bool,
) -> Result<Vec<SourceUnit>, Vec<PackageLoadError>> {
    let mut discovered = BTreeMap::<PathBuf, (usize, String)>::new();
    let mut errors = Vec::new();
    for mapping in namespace_roots {
        let directory = root.join(&mapping.directory);
        let mut paths = BTreeSet::new();
        let errors_before_discovery = errors.len();
        discover_trn_files(&directory, root, &mut paths, &mut errors);
        if paths.is_empty() && errors.len() == errors_before_discovery {
            errors.push(PackageLoadError::unreadable(
                directory,
                format!(
                    "namespace root `{}` contains no `.trn` source files",
                    mapping.namespace
                ),
            ));
        }
        let depth = mapping.directory.components().count();
        for relative_path in paths {
            let suffix = relative_path
                .parent()
                .expect("discovered source has a parent")
                .strip_prefix(&mapping.directory)
                .expect("discovered source is beneath its normalized namespace root");
            let expected = match expected_namespace(&mapping.namespace, suffix) {
                Ok(expected) => expected,
                Err(message) => {
                    errors.push(PackageLoadError::unreadable(
                        root.join(&relative_path),
                        message,
                    ));
                    continue;
                }
            };
            match discovered.get(&relative_path) {
                Some((existing_depth, _)) if *existing_depth >= depth => {}
                _ => {
                    discovered.insert(relative_path, (depth, expected));
                }
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let mut units = Vec::with_capacity(discovered.len());
    for (id, (relative_path, (_, expected_namespace))) in discovered.into_iter().enumerate() {
        let source_path = root.join(&relative_path);
        let Ok(source_id) = u32::try_from(id) else {
            errors.push(PackageLoadError::unreadable(
                source_path,
                "package has too many source units",
            ));
            continue;
        };
        match fs::read_to_string(&source_path) {
            Ok(source_text) => units.push(SourceUnit {
                relative_path,
                source: SourceFile::loaded(source_id, source_path, source_text),
                expected_namespace: Some(expected_namespace),
                prelude,
                role: SourceRole::Production,
            }),
            Err(error) => errors.push(PackageLoadError::unreadable(
                source_path,
                format!("cannot read package source: {error}"),
            )),
        }
    }
    if errors.is_empty() {
        Ok(units)
    } else {
        Err(errors)
    }
}

fn discover_trn_files(
    directory: &Path,
    root: &Path,
    paths: &mut BTreeSet<PathBuf>,
    errors: &mut Vec<PackageLoadError>,
) {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            errors.push(PackageLoadError::unreadable(
                directory.to_path_buf(),
                format!("cannot read namespace directory: {error}"),
            ));
            return;
        }
    };
    let mut entries = entries.filter_map(Result::ok).collect::<Vec<_>>();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        if entry.file_name() == ".trn" {
            continue;
        }
        let path = entry.path();
        let file_type = match entry.file_type() {
            Ok(file_type) if file_type.is_symlink() => match fs::metadata(&path) {
                Ok(metadata) => metadata.file_type(),
                Err(error) => {
                    errors.push(PackageLoadError::unreadable(
                        path,
                        format!("cannot inspect symlinked namespace source entry: {error}"),
                    ));
                    continue;
                }
            },
            Ok(file_type) => file_type,
            Err(_) => {
                errors.push(PackageLoadError::unreadable(
                    path,
                    "cannot inspect namespace source entry",
                ));
                continue;
            }
        };
        if file_type.is_dir() {
            discover_trn_files(&path, root, paths, errors);
        } else if file_type.is_file()
            && path.extension().is_some_and(|extension| extension == "trn")
        {
            match path.strip_prefix(root) {
                Ok(relative) => {
                    paths.insert(relative.to_path_buf());
                }
                Err(_) => errors.push(PackageLoadError::unreadable(
                    path,
                    "discovered source escapes the package root",
                )),
            }
        }
    }
}

fn expected_namespace(root: &str, suffix: &Path) -> Result<String, String> {
    let mut segments = Vec::new();
    for component in suffix.components() {
        let std::path::Component::Normal(value) = component else {
            return Err("source directory is not a normalized relative path".to_owned());
        };
        let Some(segment) = value.to_str() else {
            return Err("source directory contains a non-UTF-8 namespace segment".to_owned());
        };
        if !valid_namespace_segment(segment) {
            return Err(format!(
                "source directory segment `{segment}` must match `[a-z]([a-z0-9]|-[a-z0-9])*`"
            ));
        }
        if reserved_namespace_segment(segment) {
            return Err(format!("source directory segment `{segment}` is reserved"));
        }
        segments.push(segment);
    }
    if segments.is_empty() {
        Ok(root.to_owned())
    } else {
        Ok(format!("{root}/{}", segments.join("/")))
    }
}

fn valid_namespace_segment(segment: &str) -> bool {
    let mut bytes = segment.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    let mut previous_hyphen = false;
    for byte in bytes {
        if byte == b'-' {
            if previous_hyphen {
                return false;
            }
            previous_hyphen = true;
        } else if byte.is_ascii_lowercase() || byte.is_ascii_digit() {
            previous_hyphen = false;
        } else {
            return false;
        }
    }
    !previous_hyphen
}

fn reserved_namespace_segment(segment: &str) -> bool {
    matches!(segment, "con" | "prn" | "aux" | "nul")
        || segment
            .strip_prefix("com")
            .or_else(|| segment.strip_prefix("lpt"))
            .is_some_and(|suffix| suffix.len() == 1 && matches!(suffix.as_bytes()[0], b'1'..=b'9'))
}

fn normalized_relative_directory(value: &str) -> Option<PathBuf> {
    let path = Path::new(value);
    if value.is_empty() || path.is_absolute() {
        return None;
    }
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::Normal(component) => normalized.push(component),
            _ => return None,
        }
    }
    Some(normalized)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn implicit_source_paths_normalize_to_package_root() {
        let package = Package::implicit("/workspace/example/app/main.trn", String::new());
        assert_eq!(package.root, PathBuf::from("/workspace/example/app"));
        assert_eq!(package.units[0].relative_path, PathBuf::from("main.trn"));
        assert_eq!(package.units[0].relative_path_text(), "main.trn");
    }

    #[test]
    fn package_relative_paths_have_platform_independent_text() {
        let unit = SourceUnit {
            relative_path: ["app", "support", "values.trn"].iter().collect(),
            source: SourceFile::new(0, PathBuf::from("values.trn"), String::new()),
            expected_namespace: None,
            prelude: true,
            role: SourceRole::Production,
        };
        assert_eq!(unit.relative_path_text(), "app/support/values.trn");
    }

    #[test]
    fn arbitrary_source_paths_render_without_panicking() {
        for (path, expected) in [
            ("../shared/main.trn", "../shared/main.trn"),
            ("/workspace/main.trn", "/workspace/main.trn"),
            (r"C:\workspace\main.trn", "C:/workspace/main.trn"),
        ] {
            let unit = SourceUnit {
                relative_path: PathBuf::from(path),
                source: SourceFile::new(0, PathBuf::from(path), String::new()),
                expected_namespace: None,
                prelude: true,
                role: SourceRole::Production,
            };
            assert_eq!(unit.relative_path_text(), expected);
        }
    }

    #[test]
    fn generated_projection_inventory_is_not_an_authored_source_unit() {
        let root = std::env::temp_dir().join(format!(
            "terrane-generated-projection-discovery-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".trn")).unwrap();
        fs::write(root.join("main.trn"), "namespace app\n").unwrap();
        fs::write(
            root.join(crate::rust_interop::projection::GENERATED_PROJECTION_FILE),
            "# generated projection inventory\n",
        )
        .unwrap();
        fs::write(root.join(".trn/cache.trn"), "not authored Terrane source").unwrap();
        let mut paths = BTreeSet::new();
        let mut errors = Vec::new();

        discover_trn_files(&root, &root, &mut paths, &mut errors);

        assert!(errors.is_empty());
        assert_eq!(paths, BTreeSet::from([PathBuf::from("main.trn")]));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn dependency_manifest_preserves_target_alias_and_features() {
        let dependency = RustDependency {
            name: "date-codec".to_owned(),
            package: "httpdate".to_owned(),
            version: "=1.0.3".to_owned(),
            features: vec!["clock".to_owned(), "serde".to_owned()],
            default_features: false,
            target: Some("cfg(unix)".to_owned()),
            effects: Vec::new(),
        };
        assert_eq!(
            dependency.cargo_manifest_table(),
            "target.\"cfg(unix)\".dependencies"
        );
        assert_eq!(
            dependency.cargo_dependency_spec(),
            "date-codec = { package = \"httpdate\", version = \"=1.0.3\", default-features = false, features = [\"clock\", \"serde\"] }\n"
        );
    }
    #[test]
    fn authored_rust_module_paths_cannot_escape_the_package() {
        let manifest = r#"
package = "example"

[namespaces]
app = "src"

[rust-modules]
adapters = "../escape.rs"
"#;
        let Err(errors) = parse_manifest(Path::new("package.toml"), manifest) else {
            panic!("parent traversal must be rejected");
        };
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors[0].diagnostic.message,
            "authored Rust module `adapters` must name a relative `.rs` path"
        );
    }

    #[test]
    fn consumer_config_rejects_malformed_arrays_and_unknown_fields() {
        for manifest in [
            "package = \"example\"\n[namespaces]\napp = \"src\"\n[consumers.cli]\ncommand = \"tool\"\nargs = \"--help\"\ndeclarations = [\"/app/main\"]\n",
            "package = \"example\"\n[namespaces]\napp = \"src\"\n[consumers.cli]\ncommand = \"tool\"\nargs = [\"--help\", 1]\ndeclarations = [\"/app/main\"]\n",
            "package = \"example\"\n[namespaces]\napp = \"src\"\n[consumers.cli]\ncommand = \"tool\"\nargs = []\ndeclarations = \" /app/main\"\n",
            "package = \"example\"\n[namespaces]\napp = \"src\"\n[consumers.cli]\ncommand = \"tool\"\ndeclarations = [\"/app/main\"]\nextra = true\n",
            "package = \"example\"\n[namespaces]\napp = \"src\"\n[consumers.cli]\ncommand = \"tool\"\ndeclarations = [\"/app/main\"]\nselection = \"class-graph\"\n",
            "package = \"example\"\n[namespaces]\napp = \"src\"\n[consumers.cli]\ncommand = \"tool\"\ndeclarations = [\"/app/main\"]\ninterfaces = [1]\n",
            "package = \"example\"\n[namespaces]\napp = \"src\"\n[consumers.cli]\ncommand = \" \"\ndeclarations = [\"/app/main\"]\n",
            "package = \"example\"\n[namespaces]\napp = \"src\"\n[consumers.cli]\ncommand = \"tool\"\ndeclarations = [\" \"]\n",
        ] {
            assert!(
                parse_manifest(Path::new("package.toml"), manifest).is_err(),
                "malformed consumer configuration accepted: {manifest}"
            );
        }
    }
    #[test]
    fn buildable_consumers_use_canonical_dependency_tool_identity() {
        let manifest = r#"
package = "example"
[namespaces]
app = "src"
[consumers.generator]
tool = "streaky/template::template"
args = ["--generate"]
declarations = ["/app/main"]
"#;
        let parsed = parse_manifest(Path::new("package.toml"), manifest).unwrap();
        assert!(matches!(
            parsed.consumer_configs[0].executable,
            ConsumerExecutable::Buildable { ref dependency, ref tool, ref arguments }
                if dependency == "streaky/template" && tool == "template"
                    && arguments == &["--generate"]
        ));
        for invalid in [
            "streaky/template",
            "template::template",
            "streaky/template::",
            "streaky/template::template::other",
        ] {
            let manifest = format!(
                "package = \"example\"\n[namespaces]\napp = \"src\"\n[consumers.generator]\ntool = {invalid:?}\ndeclarations = [\"/app/main\"]\n"
            );
            assert!(parse_manifest(Path::new("package.toml"), &manifest).is_err());
        }
    }

    #[test]
    fn consumer_tool_exports_support_legacy_paths_and_selection_modes() {
        let manifest = r"
package = 'example'
[namespaces]
app = 'src'
[consumer-tools]
legacy = 'legacy/package.toml'
[consumer-tools.default]
path = 'default/package.toml'
[consumer-tools.exact]
path = 'exact/package.toml'
selection = 'exact'
[consumer-tools.graph]
path = 'graph/package.toml'
selection = 'class-graph'
";
        let parsed = parse_manifest(Path::new("package.toml"), manifest).unwrap();
        for (name, selection) in [
            ("legacy", ConsumerSelection::Exact),
            ("default", ConsumerSelection::Exact),
            ("exact", ConsumerSelection::Exact),
            ("graph", ConsumerSelection::ClassGraph),
        ] {
            let export = &parsed.consumer_tools[name];
            assert_eq!(export.path, PathBuf::from(format!("{name}/package.toml")));
            assert_eq!(export.selection, selection);
        }
    }

    #[test]
    fn consumer_exports_parse_annotated_and_files_selections() {
        let manifest = r"
package = 'example'
[namespaces]
app = 'src'
[consumer-tools.graph]
path = 'graph/package.toml'
selection = 'annotated'
root-annotation = '/model::root'
branch-annotations = ['/model::branch']
member-annotations = ['/model::member']
descriptor-annotations = ['/model::descriptor']
opaque-types = ['/model::opaque']
[consumer-tools.files]
path = 'files/package.toml'
selection = 'files'
[consumers.render]
tool = 'owner/package::graph'
root = '/app::root'
[consumers.scan]
tool = 'owner/package::files'
";
        let parsed = parse_manifest(Path::new("package.toml"), manifest).unwrap();
        assert_eq!(
            parsed.consumer_tools["graph"].selection,
            ConsumerSelection::Annotated {
                root_annotation: "/model::root".into(),
                branch_annotations: vec!["/model::branch".into()],
                member_annotations: vec!["/model::member".into()],
                descriptor_annotations: vec!["/model::descriptor".into()],
                opaque_types: vec!["/model::opaque".into()],
            }
        );
        assert_eq!(
            parsed.consumer_tools["files"].selection,
            ConsumerSelection::Files
        );
        assert_eq!(
            parsed.consumer_configs[0].root.as_deref(),
            Some("/app::root")
        );
        assert!(!parsed.consumer_configs[0].declarations_specified);
        assert!(!parsed.consumer_configs[1].declarations_specified);
    }

    #[test]
    fn consumer_selection_rejects_invalid_manifest_options() {
        for fields in [
            "selection = 'annotated'",
            "selection = 'annotated'\nroot-annotation = ' '",
            "selection = 'annotated'\nroot-annotation = '/x'",
            "selection = 'annotated'\nroot-annotation = '/bad--namespace::root'",
            "selection = 'annotated'\nroot-annotation = '/x::root'\nmember-annotations = [1]",
            "selection = 'annotated'\nroot-annotation = '/x::root'\nopaque-types = ['']",
            "selection = 'annotated'\nroot-annotation = '/x::root'\nbranch-annotations = ['/x::branch', '/x::branch']",
            "selection = 'annotated'\nroot-annotation = '/x::root'\nopaque-types = ['/x::type', '/x::type']",
            "selection = 'annotated'\nroot-annotation = '/x::root'\ndescriptor-annotations = ['x::descriptor']",
            "selection = 'files'\nroot-annotation = '/x::root'",
        ] {
            let manifest = format!(
                "package = 'example'\n[namespaces]\napp = 'src'\n[consumer-tools.gen]\npath = 'tool/package.toml'\n{fields}\n"
            );
            assert!(
                parse_manifest(Path::new("package.toml"), &manifest).is_err(),
                "{fields}"
            );
        }
        for fields in [
            "tool = 'owner/package::gen'\ndeclarations = []",
            "tool = 'owner/package::gen'\ndeclarations = ['/x::root']\nroot = '/x::root'",
            "tool = 'owner/package::gen'\nroot = ''",
            "tool = 'owner/package::gen'\nroot = '/x'",
            "tool = 'owner/package::gen'\nroot = 'x::root'",
            "tool = 'owner/package::gen'\nroot = '/x::'",
            "tool = 'owner/package::gen'\nroot = '/bad--namespace::root'",
            "command = 'tool'",
        ] {
            let manifest = format!(
                "package = 'example'\n[namespaces]\napp = 'src'\n[consumers.gen]\n{fields}\n"
            );
            assert!(
                parse_manifest(Path::new("package.toml"), &manifest).is_err(),
                "{fields}"
            );
        }
    }

    #[test]
    fn consumer_tool_export_tables_reject_invalid_fields() {
        for (fields, message) in [
            (
                "path = 'tool/package.toml'\nselection = 'class_graph'",
                "consumer tool `generator` selection must be `exact`, `class-graph`, `annotated`, or `files`",
            ),
            (
                "path = 'tool/package.toml'\nselection = true",
                "consumer tool `generator` selection must be `exact`, `class-graph`, `annotated`, or `files`",
            ),
            (
                "path = 'tool/package.toml'\nseletion = 'class-graph'",
                "consumer tool `generator` has unknown field `seletion`",
            ),
            (
                "selection = 'class-graph'",
                "consumer tool `generator` must name a non-empty manifest path",
            ),
        ] {
            let manifest = format!(
                "package = 'example'\n[namespaces]\napp = 'src'\n[consumer-tools.generator]\n{fields}\n"
            );
            let Err(errors) = parse_manifest(Path::new("package.toml"), &manifest) else {
                panic!("malformed export accepted: {manifest}");
            };
            assert_eq!(errors.len(), 1);
            assert_eq!(errors[0].diagnostic.message, message);
        }
    }

    #[test]
    fn consumer_tool_exports_must_stay_inside_owner_package() {
        for path in ["../outside.toml", "/absolute/package.toml"] {
            for export in [
                format!("[consumer-tools]\ntemplate = {path:?}"),
                format!("[consumer-tools.template]\npath = {path:?}"),
            ] {
                let manifest =
                    format!("package = 'example'\n[namespaces]\napp = 'src'\n{export}\n");
                assert!(parse_manifest(Path::new("package.toml"), &manifest).is_err());
            }
        }
    }
}
