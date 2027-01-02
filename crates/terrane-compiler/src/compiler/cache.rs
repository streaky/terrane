//! Successful compiler outputs are reusable only against the complete current input snapshot.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::Digest as _;

use crate::{CompilerOptions, Package};

const FORMAT: u32 = 5;

struct Fingerprint(crate::cache_io::HashWriter);
impl Fingerprint {
    fn new() -> Self {
        Self(crate::cache_io::HashWriter::new())
    }
    fn part(&mut self, bytes: &[u8]) {
        self.0.part(bytes);
    }
    fn file(&mut self, path: &Path) -> Option<()> {
        self.part(path.as_os_str().as_encoded_bytes());
        match fs::read(path) {
            Ok(bytes) => {
                self.part(b"present");
                self.part(&bytes);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => self.part(b"absent"),
            Err(_) => return None,
        }
        Some(())
    }
}

/// External inputs are captured independently of in-memory source and options.
/// Resolution can refresh its generated files without changing the other inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Inputs {
    external: String,
    projection: Option<String>,
}

impl Inputs {
    pub(super) fn is_resolved(&self) -> bool {
        self.projection.is_some()
    }

    pub(super) fn same_external_inputs(&self, other: &Self) -> bool {
        self.external == other.external
    }
}

pub(super) fn current(package: &Package) -> Option<Inputs> {
    if !crate::cache_scope::enabled() {
        return None;
    }
    capture(package, None)
}

/// Capture the final Cargo graph and its source identity before resolution releases its lock.
pub(super) fn after_projection(package: &Package, sources: &str) -> Option<Inputs> {
    capture(package, Some(sources)).filter(Inputs::is_resolved)
}

/// Editor declaration reuse needs the same complete fingerprint without
/// enabling persistent compilation caches for the overlay package.
pub(super) fn capture(package: &Package, expected_sources: Option<&str>) -> Option<Inputs> {
    let mut hash = Fingerprint::new();
    hash.part(crate::cache_identity::COMPILER.as_bytes());
    let root = std::path::absolute(&package.root).ok()?;
    hash.part(root.as_os_str().as_encoded_bytes());
    // Consumers are executed before compilation lookup; their actual generated output is part
    // of the expanded package key, so arbitrary consumer environment is not cached here.
    // Shell/tool environment is still relevant to Cargo and Rust dependency resolution.
    // The driver's private admission address changes on every run and is
    // removed before invoking the native toolchain.
    let mut environment = std::env::vars_os()
        .filter(|(name, _)| name != terrane_rust_analysis::TestBuild::POOL)
        .collect::<Vec<_>>();
    environment.sort();
    let include_all_environment = !package.rust_dependencies.is_empty();
    for (name, value) in environment.into_iter().filter(|(name, _)| {
        include_all_environment
            || name.to_str().is_some_and(|name| {
                name.starts_with("CARGO_")
                    || name.starts_with("RUST")
                    || name.starts_with("TERRANE_")
                    || matches!(
                        name,
                        "PATH"
                            | "HOME"
                            | "CARGO_HOME"
                            | "RUSTUP_HOME"
                            | "RUSTUP_TOOLCHAIN"
                            | "CC"
                            | "CXX"
                            | "AR"
                            | "TARGET"
                            | "HOST"
                            | "PKG_CONFIG_PATH"
                            | "LIBRARY_PATH"
                    )
            })
    }) {
        hash.part(name.as_encoded_bytes());
        hash.part(value.as_encoded_bytes());
    }
    for ancestor in root.ancestors() {
        hash.file(&ancestor.join(".cargo/config"))?;
        hash.file(&ancestor.join(".cargo/config.toml"))?;
    }
    if let Some(home) = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cargo")))
    {
        hash.file(&home.join("config"))?;
        hash.file(&home.join("config.toml"))?;
    }
    for manifest in &package.dependency_manifests {
        hash.file(manifest)?;
    }
    for consumer in &package.consumer_configs {
        for interface in &consumer.interfaces {
            hash.file(&package.root.join(interface))?;
        }
    }
    for name in [
        ".trn/dependencies/.cargo/config",
        ".trn/dependencies/.cargo/config.toml",
    ] {
        hash.file(&root.join(name))?;
    }
    let external = hash.0.finish_hex();
    let projection = projection_inputs(package, &root, expected_sources);
    Some(Inputs {
        external,
        projection,
    })
}

fn projection_inputs(
    package: &Package,
    root: &Path,
    expected_sources: Option<&str>,
) -> Option<String> {
    let mut hash = Fingerprint::new();
    for name in [
        "terrane-dependencies.lock",
        ".trn/projection-cache.json",
        ".trn/dependencies/Cargo.toml",
        ".trn/dependencies/Cargo.lock",
    ] {
        hash.file(&root.join(name))?;
    }
    if !package.rust_dependencies.is_empty() {
        let artifact =
            crate::rust_interop::projection::artifact_fingerprint(&root.join(".trn/dependencies"))?;
        hash.part(artifact.as_bytes());
        let current;
        let sources = if let Some(sources) = expected_sources {
            sources
        } else {
            current =
                crate::cache_identity::local_rust_sources(&root.join(".trn/dependencies")).ok()?;
            &current
        };
        if fs::read(root.join(".trn/dependencies/local-source-identity"))
            .ok()?
            .as_slice()
            != sources.as_bytes()
        {
            return None;
        }
        hash.part(sources.as_bytes());
    }
    Some(hash.0.finish_hex())
}

/// In-memory source content is authoritative, including generated consumer output.
pub(super) fn key(package: &Package, options: CompilerOptions, inputs: &Inputs) -> Option<String> {
    let mut hash = crate::cache_io::HashWriter::new();
    hash.part(inputs.external.as_bytes());
    hash.part(inputs.projection.as_deref()?.as_bytes());
    serde_json::to_writer(&mut hash, package).ok()?;
    hash.part(b"package-end");
    serde_json::to_writer(&mut hash, &options).ok()?;
    Some(hash.finish_hex())
}

pub(super) fn derived_key(base: &str, context: &impl Serialize) -> Option<String> {
    let mut hash = crate::cache_io::HashWriter::new();
    hash.part(base.as_bytes());
    serde_json::to_writer(&mut hash, context).ok()?;
    Some(hash.finish_hex())
}
#[derive(Deserialize, Serialize)]
struct Envelope<T> {
    format: u32,
    compiler: String,
    key: String,
    checksum: String,
    value: T,
}

/// Hold one canonical package slot through the final freshness comparison and
/// publication. No phase guard may be held while invoking dependency tools.
pub(super) struct Phases(Option<PhaseSlot>);

struct PhaseSlot {
    canonical: crate::shared_cache::Entry,
    alias: Option<crate::shared_cache::Entry>,
}

impl Phases {
    pub(super) fn acquire(package: &Package) -> Self {
        let entry = crate::cache_scope::enabled()
            .then(|| {
                let source = if package.identity == crate::package::IMPLICIT_PACKAGE_ID {
                    package.units.first()?.source.path()
                } else {
                    &package.root
                };
                let path = source.canonicalize().ok()?;
                let kind = crate::shared_cache::Kind::Phase;
                let canonical =
                    crate::shared_cache::lock(kind, path.as_os_str().as_encoded_bytes()).ok()?;
                // Package paths survive in diagnostics and debug data, and the
                // spelled root selects Cargo config ancestors. Keep the exact
                // input key, but let each spelling age out independently.
                let alias = if source.as_os_str() == path.as_os_str() {
                    None
                } else {
                    // Always lock canonical first. NUL separates alias keys
                    // from every possible filesystem path (canonical key).
                    let mut key = path.into_os_string().into_encoded_bytes();
                    key.push(0);
                    key.extend_from_slice(source.as_os_str().as_encoded_bytes());
                    if source.is_relative() {
                        key.push(0);
                        key.extend_from_slice(
                            std::env::current_dir().ok()?.as_os_str().as_encoded_bytes(),
                        );
                    }
                    Some(crate::shared_cache::lock(kind, &key).ok()?)
                };
                Some(PhaseSlot { canonical, alias })
            })
            .flatten();
        Self(entry)
    }

    fn path(&self, kind: &str, editor_tool: bool) -> Option<PathBuf> {
        let prefix = if editor_tool { "editor-tool-" } else { "" };
        let slot = self.0.as_ref()?;
        let entry = slot.alias.as_ref().unwrap_or(&slot.canonical);
        Some(entry.path().join(format!("{prefix}{kind}.json")))
    }

    pub(super) fn load<T: serde::de::DeserializeOwned>(&self, kind: &str, key: &str) -> Option<T> {
        // One slot per phase and owner, not per environment. Prefer the editor's
        // own slot on warm hits, but reuse a matching build without copying it.
        if crate::cache_scope::editor_tool()
            && let Some(value) = read_entry(&self.path(kind, true)?, key)
        {
            return Some(value);
        }
        read_entry(&self.path(kind, false)?, key)
    }

    pub(super) fn store<T: Serialize>(&self, kind: &str, key: &str, value: &T) {
        if let Some(path) = self.path(kind, crate::cache_scope::editor_tool()) {
            write_entry(&path, key, value);
        }
    }
}

pub(crate) fn read_entry<T: serde::de::DeserializeOwned>(path: &Path, key: &str) -> Option<T> {
    let bytes = fs::read(path).ok()?;
    let mut deserializer = serde_json::Deserializer::from_slice(&bytes);
    let entry: Envelope<&serde_json::value::RawValue> =
        Envelope::deserialize(&mut deserializer).ok()?;
    deserializer.end().ok()?;
    if entry.format != FORMAT
        || entry.compiler != crate::cache_identity::COMPILER
        || entry.key != key
        || format!("{:x}", sha2::Sha256::digest(entry.value.get().as_bytes())) != entry.checksum
    {
        return None;
    }
    serde_json::from_str(entry.value.get()).ok()
}

pub(crate) fn write_entry<T: Serialize>(path: &Path, key: &str, value: &T) {
    let Ok(encoded) = serde_json::to_vec(value) else {
        return;
    };
    let checksum = format!("{:x}", sha2::Sha256::digest(&encoded));
    let value = std::str::from_utf8(&encoded).expect("JSON serialization is UTF-8");
    let Ok(mut bytes) = serde_json::to_vec(&serde_json::json!({
        "format": FORMAT,
        "compiler": crate::cache_identity::COMPILER,
        "key": key,
        "checksum": checksum,
    })) else {
        return;
    };
    bytes.pop();
    bytes.extend_from_slice(b",\"value\":");
    bytes.extend_from_slice(value.as_bytes());
    bytes.push(b'}');
    crate::cache_io::atomic_write(path, &bytes);
}

// Diagnostic codes are owned by Diagnostic, so future codes round-trip without a cache-side list.
pub(super) mod warnings {
    use serde::{Deserialize, Serialize};
    #[derive(Serialize)]
    struct Borrowed<'a> {
        code: &'a str,
        message: &'a str,
        primary: Option<crate::Span>,
        help: &'a Option<String>,
    }
    #[derive(Deserialize)]
    struct Stored {
        code: String,
        message: String,
        primary: Option<crate::Span>,
        help: Option<String>,
    }
    pub fn serialize<S: serde::Serializer>(
        values: &[crate::Diagnostic],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(values.len()))?;
        for value in values {
            seq.serialize_element(&Borrowed {
                code: value.code.as_ref(),
                message: &value.message,
                primary: value.primary,
                help: &value.help,
            })?;
        }
        seq.end()
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<crate::Diagnostic>, D::Error> {
        Vec::<Stored>::deserialize(deserializer)?
            .into_iter()
            .map(|value| {
                Ok(crate::Diagnostic {
                    severity: crate::diagnostic::Severity::Warning,
                    code: std::borrow::Cow::Owned(value.code),
                    message: value.message,
                    primary: value.primary,
                    help: value.help,
                })
            })
            .collect()
    }
}

#[cfg(test)]
#[test]
fn cached_warning_round_trips_new_owned_code() {
    #[derive(Serialize, Deserialize)]
    struct Snapshot(#[serde(with = "warnings")] Vec<crate::Diagnostic>);

    let original = Snapshot(vec![crate::Diagnostic::warning(
        "W4999",
        "new warning",
        crate::Span::new(1, 2, 3),
    )]);
    let bytes = serde_json::to_vec(&original).unwrap();
    let restored: Snapshot = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(restored.0[0].code.as_ref(), "W4999");
    assert_eq!(restored.0[0].primary, Some(crate::Span::new(1, 2, 3)));
}
