//! Warms Cargo's package cache from an operator lock without building or projecting code.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) const DEPENDENCY_LOCK_FILE: &str = "terrane-dependencies.lock";
const PROJECTION_ROOT: &str = "terrane_dependency_projection";
const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";
static SCRATCH_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(crate) fn hydrate_locked_crates(
    root: &Path,
    lease: Option<&crate::shared_cache::Lease>,
) -> Result<(), String> {
    let lock_path = root.join(DEPENDENCY_LOCK_FILE);
    let text = fs::read_to_string(&lock_path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            format!(
                "missing {DEPENDENCY_LOCK_FILE} at `{}`; use a package with a completed dependency lock",
                lock_path.display()
            )
        } else {
            format!("cannot read `{}`: {error}", lock_path.display())
        }
    })?;
    let lock = parse_lock(&text)
        .and_then(|lock| {
            validate_projection_root(&lock)?;
            Ok(lock)
        })
        .map_err(|error| format!("invalid dependency lock `{}`: {error}", lock_path.display()))?;
    let expected = registry_packages(&lock)
        .map_err(|error| format!("invalid dependency lock `{}`: {error}", lock_path.display()))?;
    if expected.is_empty() {
        // Local patches already refer to operator-owned files, not fetchable archives.
        return Ok(());
    }

    // Preserve Cargo's directory-based configuration (including path patches and source
    // replacements) without writing into an existing projection workspace or its lock.
    let staging;
    let verified = lease.and_then(|lease| lease.source_root(root)).is_some();
    let scratch = if verified {
        // A verified provider's entire tree is immutable, including the tool root.
        staging = crate::shared_cache::read(crate::shared_cache::Kind::Tool, b"hydration")
            .map_err(|error| format!("cannot stage Cargo hydration: {error}"))?;
        Scratch::create(staging.path())?
    } else {
        Scratch::create(&root.join(".trn/dependencies"))?
    };
    let directory = scratch.path();
    let cwd = if verified { root } else { directory };
    let mut manifest = format!(
        "[package]\nname = {PROJECTION_ROOT:?}\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\npath = \"hydrate.rs\"\n\n[workspace]\n\n[dependencies]\n"
    );
    for (i, &(name, version)) in expected.keys().enumerate() {
        writeln!(
            manifest,
            "locked_{i} = {{ package = {name:?}, version = \"={version}\", default-features = false }}"
        )
        .expect("writing to a string cannot fail");
    }
    for (name, contents) in [
        ("Cargo.toml", manifest.as_str()),
        ("hydrate.rs", ""),
        ("Cargo.lock", &text),
    ] {
        fs::write(directory.join(name), contents)
            .map_err(|error| format!("cannot stage Cargo hydration {name}: {error}"))?;
    }

    // The synthetic root requests archives rather than recreating projection features. Use
    // the input lock as Cargo's resolution seed, then assert the complete source-backed
    // package set and checksums before letting Cargo download from the synthetic graph.
    run_cargo(cwd, directory, &["update", "--workspace"])?;
    let resolved = fs::read_to_string(directory.join("Cargo.lock"))
        .map_err(|error| format!("cannot read staged Cargo resolution: {error}"))?;
    let resolved = parse_lock(&resolved)?;
    let actual = registry_packages(&resolved)?;
    if actual != expected {
        let changed = expected
            .iter()
            .find(|(key, checksum)| actual.get(*key) != Some(*checksum))
            .or_else(|| actual.iter().find(|(key, _)| !expected.contains_key(*key)))
            .map_or_else(
                || "unknown package".to_owned(),
                |(&(name, version), _)| format!("{name} {version}"),
            );
        return Err(format!(
            "locked Cargo hydration failed: staged resolution changed the locked identity or checksum for `{changed}`"
        ));
    }
    run_cargo(cwd, directory, &["fetch", "--locked"])
}

pub(crate) fn lock_contains_registry_package(
    root: &Path,
    name: &str,
    version: Option<&str>,
) -> bool {
    fs::read_to_string(root.join(DEPENDENCY_LOCK_FILE))
        .ok()
        .and_then(|text| parse_lock(&text).ok())
        .is_some_and(|lock| {
            validate_projection_root(&lock).is_ok()
                && registry_packages(&lock).is_ok_and(|packages| match version {
                    Some(version) => packages.contains_key(&(name, version)),
                    None => packages.keys().any(|&(locked, _)| locked == name),
                })
        })
}

#[derive(serde::Deserialize)]
struct Lock {
    version: u32,
    package: Vec<LockedPackage>,
}

#[derive(serde::Deserialize)]
struct LockedPackage {
    name: String,
    version: String,
    source: Option<String>,
    checksum: Option<String>,
    #[serde(default)]
    dependencies: Vec<String>,
}

/// Cargo may qualify an edge with a version or source only after runtime
/// packages are added. Compare resolved identities, not lockfile spellings.
pub(crate) fn verify_generated_lock(
    seed: &str,
    generated: &str,
    generated_root: &str,
) -> Result<(), String> {
    let expected = parse_lock(seed)?;
    validate_projection_root(&expected)?;
    let actual = parse_lock(generated)?;
    let before = LockIndex::new(&expected);
    let after = LockIndex::new(&actual);
    for package in &expected.package {
        let current = if package.id() == (PROJECTION_ROOT, "0.0.0", None) {
            after
                .packages
                .get(&(generated_root, "0.0.0", None))
                .copied()
        } else {
            after.packages.get(&package.id()).copied()
        };
        if let Some(current) = current
            && package.checksum == current.checksum
        {
            let edges = after.edges(current)?;
            if before.edges(package)?.is_subset(&edges) {
                continue;
            }
        }
        return Err(format!(
            "generated Cargo workspace changed projected dependency `{} {}`",
            package.name, package.version
        ));
    }
    Ok(())
}

type PackageId<'a> = (&'a str, &'a str, Option<&'a str>);

impl LockedPackage {
    fn id(&self) -> PackageId<'_> {
        (&self.name, &self.version, self.source.as_deref())
    }
}

struct LockIndex<'a> {
    packages: std::collections::BTreeMap<PackageId<'a>, &'a LockedPackage>,
}

impl<'a> LockIndex<'a> {
    fn new(lock: &'a Lock) -> Self {
        Self {
            packages: lock.package.iter().map(|p| (p.id(), p)).collect(),
        }
    }

    fn edges(
        &self,
        package: &LockedPackage,
    ) -> Result<std::collections::BTreeSet<PackageId<'a>>, String> {
        package
            .dependencies
            .iter()
            .map(|edge| {
                let mut parts = edge.splitn(3, ' ');
                let name = parts.next().unwrap_or_default();
                let version = parts.next();
                let source = parts.next().map(|s| s.trim_matches(['(', ')']));
                self.packages
                    .range((name, version.unwrap_or_default(), source)..)
                    .next()
                    .map(|(_, p)| p.id())
                    .filter(|id| {
                        id.0 == name
                            && version.is_none_or(|v| id.1 == v)
                            && source.is_none_or(|s| id.2 == Some(s))
                    })
                    .ok_or_else(|| format!("cannot resolve Cargo lock dependency `{edge}`"))
            })
            .collect()
    }
}

fn parse_lock(text: &str) -> Result<Lock, String> {
    let lock: Lock = toml::from_str(text).map_err(|error| error.to_string())?;
    if lock.version != 4 {
        return Err(format!(
            "unsupported Cargo lock format {} (expected 4)",
            lock.version
        ));
    }
    Ok(lock)
}

fn validate_projection_root(lock: &Lock) -> Result<(), String> {
    let mut roots = lock.package.iter().filter(|package| {
        package.source.is_none() && package.name == PROJECTION_ROOT && package.version == "0.0.0"
    });
    if roots.next().is_none() || roots.next().is_some() || lock.package.len() <= 1 {
        return Err("expected a completed dependency projection lock with a single projection root and at least one dependency".to_owned());
    }
    Ok(())
}

fn registry_packages(lock: &Lock) -> Result<BTreeMap<(&str, &str), &str>, String> {
    let mut packages = BTreeMap::new();
    for package in &lock.package {
        let Some(source) = package.source.as_deref() else {
            continue;
        };
        if source != CRATES_IO {
            return Err(format!(
                "unsupported Cargo source `{source}` for `{}`",
                package.name
            ));
        }
        let name = &package.name;
        let version = &package.version;
        if name.is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
            || version.is_empty()
            || !version
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".-+".contains(&byte))
        {
            return Err(format!("invalid locked Cargo identity `{name} {version}`"));
        }
        let checksum = package
            .checksum
            .as_deref()
            .filter(|checksum| {
                checksum.len() == 64 && checksum.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
            .ok_or_else(|| format!("missing or invalid Cargo checksum for `{name} {version}`"))?;
        if packages
            .insert((name.as_str(), version.as_str()), checksum)
            .is_some()
        {
            return Err(format!(
                "duplicate locked Cargo identity `{name} {version}`"
            ));
        }
    }
    Ok(packages)
}

fn run_cargo(cwd: &Path, directory: &Path, arguments: &[&str]) -> Result<(), String> {
    offline_first(|offline| {
        let mut command = Command::new("cargo");
        crate::rust_interop::configure_projection_cargo_command(&mut command);
        command.args(arguments).current_dir(cwd);
        if cwd != directory {
            command
                .arg("--manifest-path")
                .arg(directory.join("Cargo.toml"));
        }
        if offline {
            command.arg("--offline");
        }
        command
            .output()
            .map_err(|error| format!("cannot run Cargo hydration: {error}"))
    })
}

fn offline_first(mut execute: impl FnMut(bool) -> Result<Output, String>) -> Result<(), String> {
    if execute(true)?.status.success() {
        return Ok(());
    }
    // Cargo's failure text is not stable. Let the second attempt report the error if
    // access to the network does not resolve it, while respecting Cargo's own config.
    let output = execute(false)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "locked Cargo hydration failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

pub(crate) struct Scratch(PathBuf);

impl Scratch {
    pub(crate) fn create(parent: &Path) -> Result<Self, String> {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create Cargo staging parent: {error}"))?;
        loop {
            let sequence = SCRATCH_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!("fetch-{}-{sequence}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
                Err(error) => {
                    return Err(format!("cannot create Cargo staging workspace: {error}"));
                }
            }
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt as _;

    fn cargo_output(exit: i32, stderr: &str) -> Output {
        Output {
            status: std::process::ExitStatus::from_raw(exit << 8),
            stdout: Vec::new(),
            stderr: stderr.as_bytes().to_vec(),
        }
    }

    #[test]
    fn generated_lock_cannot_redirect_a_projected_edge() {
        let seed = r#"version = 4
[[package]]
name = "terrane_dependency_projection"
version = "0.0.0"
dependencies = ["client"]
[[package]]
name = "client"
version = "1.0.0"
dependencies = ["wire"]
[[package]]
name = "wire"
version = "1.0.0"
"#;
        let expanded = seed
            .replace("[\"wire\"]", "[\"wire 1.0.0\"]")
            .replace(PROJECTION_ROOT, "terrane_program_application")
            + "[[package]]\nname = \"wire\"\nversion = \"2.0.0\"\n";
        super::verify_generated_lock(seed, &expanded, "terrane_program_application").unwrap();
        let redirected = expanded.replace("wire 1.0.0", "wire 2.0.0");
        assert!(
            super::verify_generated_lock(seed, &redirected, "terrane_program_application")
                .unwrap_err()
                .contains("client")
        );
    }

    #[test]
    fn generated_lock_uses_exact_role_root() {
        let seed = r#"version = 4
[[package]]
name = "terrane_dependency_projection"
version = "0.0.0"
dependencies = ["terrane_program_aaa"]
[[package]]
name = "terrane_program_aaa"
version = "0.0.0"
"#;
        let generated = r#"version = 4
[[package]]
name = "terrane_program_aaa"
version = "0.0.0"
[[package]]
name = "terrane_program_application"
version = "0.0.0"
dependencies = ["terrane_program_aaa"]
"#;
        verify_generated_lock(seed, generated, "terrane_program_application").unwrap();
        assert!(verify_generated_lock(seed, generated, "terrane_program_test_unit").is_err());
    }

    #[test]
    fn successful_hydration_stays_offline() {
        offline_first(|offline| {
            assert!(offline);
            Ok(cargo_output(0, ""))
        })
        .unwrap();
    }

    #[test]
    fn retry_reports_online_error() {
        for exit in [0, 101] {
            let mut attempts = [true, false].into_iter();
            let result = offline_first(|offline| {
                assert_eq!(attempts.next(), Some(offline));
                Ok(if offline {
                    cargo_output(101, "unrecognized wording")
                } else {
                    cargo_output(exit, "online diagnostic")
                })
            });
            assert_eq!(attempts.next(), None);
            if exit == 0 {
                result.unwrap();
            } else {
                assert_eq!(
                    result.unwrap_err(),
                    "locked Cargo hydration failed: online diagnostic"
                );
            }
        }
    }
}
