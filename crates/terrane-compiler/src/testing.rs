use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::{
    CapabilityProfile, Diagnostic, Package, PackageLoadError, PanicProfile, SourceFile, SourceUnit,
    Span,
};

/// Conventional isolation tier for a Terrane test source.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum TestTier {
    Unit,
    Integration,
    EndToEnd,
}

impl TestTier {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Unit => "unit",
            Self::Integration => "integration",
            Self::EndToEnd => "end-to-end",
        }
    }

    const fn order(self) -> u8 {
        match self {
            Self::Unit => 0,
            Self::Integration => 1,
            Self::EndToEnd => 2,
        }
    }
}

impl Ord for TestTier {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.order().cmp(&other.order())
    }
}

impl PartialOrd for TestTier {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Manifest-selected roots and capability profile used by `terrane test`.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct TestConfiguration {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suite: Option<PathBuf>,
    pub compiler: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    pub roots: BTreeMap<TestTier, PathBuf>,
    pub profile: CapabilityProfile,
}

impl TestConfiguration {
    #[must_use]
    pub fn conventional(profile: CapabilityProfile) -> Self {
        Self {
            suite: None,
            compiler: false,
            timeout_ms: None,
            roots: BTreeMap::from([
                (TestTier::Unit, PathBuf::from("tests/unit")),
                (TestTier::Integration, PathBuf::from("tests/integration")),
                (TestTier::EndToEnd, PathBuf::from("tests/end-to-end")),
            ]),
            profile,
        }
    }

    /// Identify candidate overlays for a test document without loading its siblings.
    /// The selected tier's file discovery still validates membership and containment.
    #[must_use]
    pub fn tier_for_source(&self, relative_path: &Path) -> Option<TestTier> {
        if self.suite.is_some() || relative_path.extension()? != "trn" {
            return None;
        }
        self.roots.iter().find_map(|(&tier, root)| {
            let suffix = relative_path.strip_prefix(root).ok()?;
            (!suffix.components().any(|part| part.as_os_str() == ".trn")).then_some(tier)
        })
    }
}

/// A production package plus independently compiled test-tier packages.
#[derive(Clone, Debug)]
pub struct TestPackage {
    pub package: Package,
    pub configuration: TestConfiguration,
    pub tier_packages: BTreeMap<TestTier, Package>,
}

/// One compiler-discovered ordinary Terrane test function.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TestCase {
    pub identity: String,
    pub tier: TestTier,
    pub source_path: String,
    pub source_span: Span,
    pub is_async: bool,
    pub throws: bool,
    /// Stable dispatch selector in the generated runner for this compiled test set.
    pub selector: usize,
}

/// Test cases and warnings discovered by semantic analysis without lowering a native runner.
#[derive(Clone, Debug)]
pub struct TestTierDiscovery {
    pub tier: TestTier,
    pub cases: Vec<TestCase>,
    pub warnings: Vec<Diagnostic>,
    pub sources: Vec<SourceFile>,
    pub(crate) package: Package,
    pub(crate) analysis: crate::compiler::TestTierAnalysis,
}

/// One independently analyzed and lowered test tier.
#[derive(Clone, Debug)]
pub struct TestTierCompilation {
    pub tier: TestTier,
    pub package: Package,
    pub compilation: crate::Compilation,
    pub cases: Vec<TestCase>,
}

impl TestPackage {
    /// Loads production sources plus independently isolated test-tier source sets.
    ///
    /// Test roots are optional. Every discovered test source remains an ordinary package input and
    /// therefore participates in parsing, semantic analysis, lowering, and cache identity.
    ///
    /// # Errors
    ///
    /// Returns package, manifest, containment, or source-read diagnostics.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, Vec<PackageLoadError>> {
        let package = Package::load_for_testing(path.as_ref())?;
        if package.target != crate::BuildTarget::Host {
            return Err(vec![test_load_error(
                package.root.join(crate::MANIFEST_FILE_NAME),
                "firmware cannot run as a host test executable; select a host [testing] suite"
                    .to_owned(),
            )]);
        }
        let tier_packages = test_units(&package, None, &mut BTreeMap::new())?
            .into_iter()
            .map(|(tier, units)| {
                let mut tier_package = package.clone();
                attach_tests(&mut tier_package, units);
                (tier, tier_package)
            })
            .collect();
        Ok(Self {
            configuration: package.testing.clone(),
            package,
            tier_packages,
        })
    }
}

pub(crate) fn attach_tooling_tier(
    package: &mut Package,
    overlays: &mut BTreeMap<PathBuf, SourceFile>,
) -> Result<(), Vec<PackageLoadError>> {
    let missing_tier = || {
        vec![test_load_error(
            package.root.join(crate::MANIFEST_FILE_NAME),
            "testing snapshot requires a source in a configured test tier".to_owned(),
        )]
    };
    let tier = overlays
        .keys()
        .find_map(|path| {
            package
                .testing
                .tier_for_source(path.strip_prefix(&package.root).ok()?)
        })
        .ok_or_else(missing_tier)?;
    let units = test_units(package, Some(tier), overlays)?
        .remove(&tier)
        .ok_or_else(missing_tier)?;
    attach_tests(package, units);
    Ok(())
}

pub(crate) fn attach_tests(package: &mut Package, units: Vec<SourceUnit>) {
    package.profile = package.testing.profile.clone();
    package.purpose = crate::PackagePurpose::Testing;
    package.units.extend(units);
}

pub(crate) fn test_units(
    package: &Package,
    selected: Option<TestTier>,
    overlays: &mut BTreeMap<PathBuf, SourceFile>,
) -> Result<BTreeMap<TestTier, Vec<SourceUnit>>, Vec<PackageLoadError>> {
    let root = &package.root;
    let mut paths = BTreeMap::<PathBuf, TestTier>::new();
    let mut errors = Vec::new();
    for (tier, relative_root) in &package.testing.roots {
        // Overlapping roots must still diagnose a file assigned to two tiers.
        if let Some(selected) = selected {
            let target = &package.testing.roots[&selected];
            if !target.starts_with(relative_root) && !relative_root.starts_with(target) {
                continue;
            }
        }
        let absolute_root = root.join(relative_root);
        if absolute_root.exists() {
            discover_test_files(&absolute_root, root, *tier, &mut paths, &mut errors);
        }
    }
    for unit in &package.units {
        if let Some((_, tier)) = paths.get_key_value(&unit.relative_path) {
            errors.push(test_load_error(
                unit.source.path().to_path_buf(),
                format!(
                    "{} test source is also included in the production namespace roots",
                    tier.name()
                ),
            ));
        }
    }
    let first_test_id = package.next_source_id();
    let mut tier_units = BTreeMap::<TestTier, Vec<SourceUnit>>::new();
    for (offset, (relative_path, tier)) in paths.into_iter().enumerate() {
        if selected.is_some_and(|selected| selected != tier) {
            continue;
        }
        let source_path = root.join(&relative_path);
        let Some(source_id) = u32::try_from(offset)
            .ok()
            .and_then(|offset| first_test_id.checked_add(offset))
        else {
            errors.push(test_load_error(
                source_path,
                "package has too many test sources".to_owned(),
            ));
            continue;
        };
        let source = if let Some(overlay) = overlays.remove(&source_path) {
            overlay.with_id(source_id)
        } else {
            match fs::read_to_string(&source_path) {
                Ok(text) => SourceFile::loaded(source_id, source_path, text),
                Err(error) => {
                    errors.push(test_load_error(
                        source_path,
                        format!("cannot read test source: {error}"),
                    ));
                    continue;
                }
            }
        };
        tier_units.entry(tier).or_default().push(SourceUnit {
            relative_path,
            source,
            expected_namespace: None,
            prelude: package.prelude,
            role: match tier {
                TestTier::Unit => crate::SourceRole::UnitTest,
                TestTier::Integration => crate::SourceRole::IntegrationTest,
                TestTier::EndToEnd => crate::SourceRole::EndToEndTest,
            },
        });
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(tier_units)
}

#[expect(
    clippy::too_many_lines,
    reason = "testing manifest diagnostics retain field-local source context in one parser"
)]
pub(crate) fn parse_configuration(
    manifest_path: &Path,
    text: &str,
    table: &toml::Table,
    ordinary_profile: &CapabilityProfile,
) -> Result<TestConfiguration, Vec<PackageLoadError>> {
    let Some(testing) = table.get("testing") else {
        return Ok(TestConfiguration::conventional(ordinary_profile.clone()));
    };
    let TestConfiguration {
        suite,
        mut roots,
        mut profile,
        ..
    } = TestConfiguration::conventional(ordinary_profile.clone());
    let Some(testing) = testing.as_table() else {
        return Err(vec![manifest_test_error(
            manifest_path,
            text,
            "`testing` must be a table",
            "testing",
        )]);
    };
    let mut errors = Vec::new();
    for key in testing.keys() {
        if !matches!(
            key.as_str(),
            "suite" | "compiler" | "timeout-ms" | "unit" | "integration" | "end-to-end" | "profile"
        ) {
            errors.push(manifest_test_error(
                manifest_path,
                text,
                format!("unknown testing field `{key}`"),
                key,
            ));
        }
    }
    if let Some(suite) = testing.get("suite") {
        let manifest = suite
            .as_str()
            .and_then(normalized_relative_path)
            .filter(|path| {
                path.file_name().is_some_and(|name| name == "package.toml")
                    && path.components().count() > 1
            });
        if manifest.is_none() {
            errors.push(manifest_test_error(
                manifest_path,
                text,
                "`testing.suite` must be a bounded relative path to a nested package.toml",
                "suite",
            ));
        }
        if testing.keys().any(|key| key != "suite") {
            errors.push(manifest_test_error(
                manifest_path,
                text,
                "`testing.suite` cannot be combined with other testing settings",
                "suite",
            ));
        }
        return if errors.is_empty() {
            Ok(TestConfiguration {
                suite: manifest,
                compiler: false,
                timeout_ms: None,
                roots,
                profile,
            })
        } else {
            Err(errors)
        };
    }
    let compiler = match testing.get("compiler") {
        None => false,
        Some(toml::Value::Boolean(enabled)) => *enabled,
        Some(_) => {
            errors.push(manifest_test_error(
                manifest_path,
                text,
                "`testing.compiler` must be a boolean",
                "compiler",
            ));
            false
        }
    };
    let timeout_ms = testing.get("timeout-ms").and_then(|value| {
        let timeout = value
            .as_integer()
            .and_then(|value| u64::try_from(value).ok())
            .filter(|value| *value > 0);
        if timeout.is_none() {
            errors.push(manifest_test_error(
                manifest_path,
                text,
                "`testing.timeout-ms` must be a positive integer",
                "timeout-ms",
            ));
        }
        timeout
    });
    for (key, tier) in [
        ("unit", TestTier::Unit),
        ("integration", TestTier::Integration),
        ("end-to-end", TestTier::EndToEnd),
    ] {
        if let Some(value) = testing.get(key) {
            match value.as_str().and_then(normalized_relative_path) {
                Some(path) => {
                    roots.insert(tier, path);
                }
                None => errors.push(manifest_test_error(
                    manifest_path,
                    text,
                    format!("testing root `{key}` must be a bounded relative path"),
                    key,
                )),
            }
        }
    }
    if let Some(value) = testing.get("profile") {
        let Some(fields) = value.as_table() else {
            errors.push(manifest_test_error(
                manifest_path,
                text,
                "testing `profile` must be a table",
                "profile",
            ));
            return Err(errors);
        };
        for key in fields.keys() {
            if !matches!(key.as_str(), "name" | "capabilities" | "panic") {
                errors.push(manifest_test_error(
                    manifest_path,
                    text,
                    format!("unknown testing profile field `{key}`"),
                    key,
                ));
            }
        }
        if let Some(name) = fields.get("name").and_then(toml::Value::as_str) {
            if name.is_empty() {
                errors.push(manifest_test_error(
                    manifest_path,
                    text,
                    "testing profile `name` must not be empty",
                    "name",
                ));
            } else {
                name.clone_into(&mut profile.name);
            }
        }
        if let Some(capabilities) = fields.get("capabilities") {
            match capabilities.as_array() {
                Some(values) if values.iter().all(|value| value.as_str().is_some()) => {
                    profile.capabilities = Some(
                        values
                            .iter()
                            .filter_map(toml::Value::as_str)
                            .map(str::to_owned)
                            .collect::<BTreeSet<_>>(),
                    );
                }
                _ => errors.push(manifest_test_error(
                    manifest_path,
                    text,
                    "testing profile `capabilities` must be an array of strings",
                    "capabilities",
                )),
            }
        }
        if let Some(panic) = fields.get("panic") {
            profile.panic = match panic.as_str() {
                Some("unwind") => PanicProfile::Unwind,
                Some("abort") => PanicProfile::Abort,
                _ => {
                    errors.push(manifest_test_error(
                        manifest_path,
                        text,
                        "testing profile `panic` must be `unwind` or `abort`",
                        "panic",
                    ));
                    profile.panic
                }
            };
        }
    }
    if errors.is_empty() {
        Ok(TestConfiguration {
            suite,
            compiler,
            timeout_ms,
            roots,
            profile,
        })
    } else {
        Err(errors)
    }
}

fn normalized_relative_path(value: &str) -> Option<PathBuf> {
    let path = Path::new(value);
    if value.is_empty()
        || path.is_absolute()
        || path.components().any(|component| {
            !matches!(component, Component::Normal(_)) || component.as_os_str().to_str().is_none()
        })
    {
        None
    } else {
        Some(path.to_path_buf())
    }
}

fn discover_test_files(
    directory: &Path,
    package_root: &Path,
    tier: TestTier,
    paths: &mut BTreeMap<PathBuf, TestTier>,
    errors: &mut Vec<PackageLoadError>,
) {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            errors.push(test_load_error(
                directory.to_path_buf(),
                format!("cannot read test root: {error}"),
            ));
            return;
        }
    };
    let mut entries = entries.filter_map(Result::ok).collect::<Vec<_>>();
    entries.sort_by_key(std::fs::DirEntry::path);
    for entry in entries {
        if entry.file_name() == ".trn" {
            continue;
        }
        let path = entry.path();
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(error) => {
                errors.push(test_load_error(
                    path,
                    format!("cannot inspect test source: {error}"),
                ));
                continue;
            }
        };
        if file_type.is_symlink() {
            errors.push(test_load_error(
                path,
                "test roots may not contain symbolic links".to_owned(),
            ));
        } else if file_type.is_dir() {
            discover_test_files(&path, package_root, tier, paths, errors);
        } else if file_type.is_file()
            && path.extension().is_some_and(|extension| extension == "trn")
        {
            let relative = path
                .strip_prefix(package_root)
                .expect("test discovery remains beneath the package root")
                .to_path_buf();
            if let Some(previous) = paths.insert(relative.clone(), tier) {
                errors.push(test_load_error(
                    path,
                    format!(
                        "test source belongs to both {} and {} roots",
                        previous.name(),
                        tier.name()
                    ),
                ));
            }
        }
    }
}

fn manifest_test_error(
    path: &Path,
    text: &str,
    message: impl Into<String>,
    needle: &str,
) -> PackageLoadError {
    let start = text.find(needle).unwrap_or(0);
    PackageLoadError {
        source: SourceFile::new(u32::MAX, path.to_path_buf(), text.to_owned()),
        diagnostic: Diagnostic::error(
            "S2050",
            message,
            Span::new(u32::MAX, start, start.saturating_add(needle.len())),
        ),
    }
}

pub(crate) fn test_load_error(path: PathBuf, message: String) -> PackageLoadError {
    PackageLoadError {
        source: SourceFile::new(u32::MAX, path, String::new()),
        diagnostic: Diagnostic::unlocated_error("S2050", message),
    }
}
