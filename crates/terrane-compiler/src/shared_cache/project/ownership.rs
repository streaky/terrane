//! A name alone never makes a local file disposable. This module recognizes
//! workspace evidence as well as the file formats in `legacy`.
use std::fs::File;
use std::io::{self, BufReader, Read as _};
use std::path::Path;

use serde::Deserialize;

use super::{Category, ROLES, Role, files, legacy, profile};

//# SECURITY-BEGIN [cache.project-clean]
// Only classify a legacy candidate; the locked selection must also verify
// the matching workspace or independent published copy before removal.
type Class = (Category, &'static str);
const UNKNOWN: Class = (Category::Unclassified, "unrecognized file or export");

fn prefix(root: &File, path: &Path, magic: &[u8]) -> bool {
    let mut buf = [0; 256];
    files::regular(root, path)
        .and_then(|mut f| f.read_exact(&mut buf[..magic.len()]))
        .is_ok()
        && &buf[..magic.len()] == magic
}

fn role(name: &str) -> Option<Role> {
    ROLES.into_iter().find(|role| role.directory() == name)
}

fn generated(root: &File, name: &str) -> bool {
    let directory = Path::new("build").join(name);
    let package = role(name).map_or("terrane_program", Role::cargo_name);
    prefix(
        root,
        &directory.join("Cargo.toml"),
        format!("[package]\nname = \"{package}\"\nversion = \"0.0.0\"\n").as_bytes(),
    ) && prefix(
        root,
        &directory.join("terrane-build.toml"),
        b"version = 1\n\n[[sources]]\npath = ",
    )
}

fn dependency_workspace(root: &File) -> bool {
    prefix(
        root,
        Path::new("dependencies/Cargo.toml"),
        b"[package]\nname = \"terrane_dependency_projection\"\nversion = \"0.0.0\"\n",
    )
}

fn published_copy(root: &File, path: &Path, profile: &str, role: Role) -> bool {
    let published = Path::new("build")
        .join(role.directory())
        .join("artifacts")
        .join(profile)
        .join("terrane_program");
    let compare = || -> io::Result<bool> {
        let mut left = files::regular(root, path)?;
        let mut right = files::regular(root, &published)?;
        let len = left.metadata()?.len();
        if len == 0 || right.metadata()?.len() != len {
            return Ok(false);
        }
        let mut a = vec![0; 64 * 1024];
        let mut b = vec![0; a.len()];
        loop {
            let n = left.read(&mut a)?;
            if n == 0 {
                return Ok(true);
            }
            right.read_exact(&mut b[..n])?;
            if a[..n] != b[..n] {
                return Ok(false);
            }
        }
    };
    generated(root, role.directory())
        && prefix(root, path, b"\x7fELF")
        && compare().unwrap_or(false)
}

fn staging(relative: &str) -> Option<(&str, Role)> {
    let (profile_name, name) = relative.strip_prefix("cache/target/")?.split_once('/')?;
    if !profile(profile_name) {
        return None;
    }
    let role = ROLES.into_iter().find(|role| name == role.cargo_name())?;
    Some((profile_name, role))
}

// The old checkout may have moved. Match complete output suffixes, but
// never resolve or open a path from a compiler-generated dep-info file.
fn script_receipt(root: &File, path: &Path) -> bool {
    let Ok(file) = files::regular(root, &path.with_extension("d")) else {
        return false;
    };
    let Ok(Some(text)) = files::text(file, 1 << 20) else {
        return false;
    };
    let mut records = text.lines().filter_map(|line| line.split_once(": "));
    let (Some((dep, sources)), Some((binary, inputs))) = (records.next(), records.next()) else {
        return false;
    };
    dep.strip_suffix(".d") == Some(binary)
        && sources == inputs
        && sources
            .split_whitespace()
            .any(|input| Path::new(input).extension().is_some_and(|ext| ext == "rs"))
        && Path::new(binary).ends_with(Path::new(".trn").join(path))
}

pub(super) fn confirmed(root: &File, path: &Path) -> bool {
    let Some(relative) = path.to_str() else {
        return false;
    };
    if path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(legacy::build_script)
        && !script_receipt(root, path)
    {
        return false;
    }
    if relative.starts_with("dependencies/") {
        dependency_workspace(root)
    } else if let Some((profile, role)) = staging(relative) {
        published_copy(root, path, profile, role)
    } else if relative.starts_with("cache/target/") {
        ROLES.iter().any(|role| generated(root, role.directory()))
    } else if let Some((name, _)) = relative
        .strip_prefix("build/")
        .and_then(|s| s.split_once('/'))
    {
        generated(root, name)
    } else {
        relative.starts_with("cache/")
    }
}

fn build(root: &File, path: &Path, name: &str, rest: &str) -> Class {
    if name == Role::ConsumerTool.directory() || legacy::hex(name, 64) {
        if matches!(rest, "Cargo.toml" | "terrane-build.toml") && generated(root, name) {
            return (
                Category::Protected,
                "generated workspace ownership evidence",
            );
        }
        let signature = match rest {
            "src/main.rs" | "src/lib.rs" => {
                b"// Generated deterministically by Terrane ".as_slice()
            }
            "src/main.support.rs" | "src/lib.support.rs" => b"// Vendored support crates: terrane-",
            _ => return UNKNOWN,
        };
        if prefix(root, path, signature) && generated(root, name) {
            return (Category::Legacy, "superseded generated build sources");
        }
        return UNKNOWN;
    }
    let Some(role) = role(name) else {
        return UNKNOWN;
    };
    if let Some((profile_name, file)) = rest
        .strip_prefix("artifacts/")
        .and_then(|s| s.split_once('/'))
        && profile(profile_name)
        && !file.contains('/')
        && {
            let artifact = file.strip_suffix(".terrane-debug.json").unwrap_or(file);
            matches!(
                artifact,
                "terrane_program" | "terrane_program.exe" | "libterrane_program.rlib"
            ) || artifact
                .strip_prefix("lib")
                .unwrap_or(artifact)
                .strip_prefix(role.cargo_name())
                .is_some_and(|ext| matches!(ext, ".so" | ".dylib" | ".dll" | ".dll.lib" | ".rlib"))
        }
    {
        return (
            Category::Deliverable,
            "profile binaries, libraries and debug metadata",
        );
    }
    // The old CLI wrote one lowercase SHA-256 digest, without a newline, at
    // the role root. As for other build candidates, confirmed() checks both
    // workspace manifests before selection. Sysroot markers are unrelated.
    if rest == ".artifact-identity"
        && let Ok(Some(digest)) = files::regular(root, path).and_then(|f| files::text(f, 64))
        && legacy::hex(&digest, 64)
    {
        return (Category::Legacy, "obsolete role fingerprint");
    }
    if rest.starts_with("src/")
        || rest.starts_with("support/")
        || matches!(
            rest,
            "Cargo.toml"
                | "rust-toolchain.toml"
                | "terrane-build.toml"
                | "artifacts/check-success"
                | "terrane-debug.json"
                | "terrane-debug-disassembly-v2.json"
        )
        || rest.ends_with(".terrane-identity")
    {
        return (
            Category::Rebuildable,
            "generated build workspaces and freshness records",
        );
    }
    UNKNOWN
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Proofs {
    identity: String,
    bounds: std::collections::BTreeMap<String, terrane_rust_analysis::ProbeEvidence>,
    calls: std::collections::BTreeMap<String, terrane_rust_analysis::CallProbeEvidence>,
}

// The last hash-named projections predate native build IDs. Recognize the
// producer's envelope without materializing a potentially large, obsolete IR.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HashedProjection {
    cache_identity: String,
    content_hash: String,
    dependencies: Vec<LegacyDependency>,
    #[serde(default, rename = "native_owner_aliases")]
    _aliases: std::collections::BTreeMap<String, String>,
    #[serde(rename = "containment")]
    _containment: terrane_rust_analysis::Containment,
    #[serde(rename = "bound_dependencies")]
    _bounds: Vec<serde::de::IgnoredAny>,
    #[serde(rename = "source")]
    _source: crate::rust_interop::projection::ProjectionSource,
    #[serde(rename = "probes")]
    _probes: Vec<serde::de::IgnoredAny>,
    #[serde(rename = "probe_wall_time_ms")]
    _time: u128,
    #[serde(rename = "resolution")]
    _resolution: crate::rust_interop::projection::ProjectionResolution,
    #[serde(rename = "removed")]
    _removed: Vec<serde::de::IgnoredAny>,
}

#[derive(Deserialize)]
struct LegacyDependency {
    name: String,
    package: String,
    version: String,
    #[serde(rename = "items")]
    _items: Vec<serde::de::IgnoredAny>,
    #[serde(rename = "declined")]
    _declined: Vec<serde::de::IgnoredAny>,
}

// Per-batch files contained the complete set of submitted questions, not
// the later workspace-wide map keyed by individual question digests.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Batch<E> {
    evidence: Vec<E>,
    compiled_probe_count: usize,
    #[serde(rename = "wall_time_ms")]
    _time: u128,
}

fn batch<E: serde::de::DeserializeOwned>(file: File) -> io::Result<bool> {
    Ok(legacy::read_json::<Batch<E>>(file)?.is_some_and(|report| {
        !report.evidence.is_empty() && report.evidence.len() == report.compiled_probe_count
    }))
}

fn hashed_dependency(root: &File, path: &Path, rest: &str) -> io::Result<Class> {
    let Some((family, key)) = rest.strip_suffix(".json").and_then(|s| s.rsplit_once('-')) else {
        return Ok(UNKNOWN);
    };
    if !legacy::hex(key, 64) {
        return Ok(UNKNOWN);
    }
    let open = || files::regular(root, path);
    let reason = match family {
        "projection" => legacy::read_json::<HashedProjection>(open()?)?
            .is_some_and(|record| {
                record.cache_identity == key
                    && legacy::hex(&record.content_hash, 64)
                    && !record.dependencies.is_empty()
                    && record.dependencies.iter().all(|dep| {
                        !dep.name.is_empty() && !dep.package.is_empty() && !dep.version.is_empty()
                    })
            })
            .then_some("superseded dependency projection"),
        "owner-rustdoc" => legacy::read_json::<Document>(open()?)?
            .is_some_and(|doc| doc.format_version > 0 && doc.includes_private.is_some())
            .then_some("superseded Rustdoc data"),
        "oracle" => batch::<terrane_rust_analysis::ProbeEvidence>(open()?)?
            .then_some("old workspace proof answers"),
        "oracle-calls" => batch::<terrane_rust_analysis::CallProbeEvidence>(open()?)?
            .then_some("old workspace proof answers"),
        _ => None,
    };
    Ok(reason.map_or(UNKNOWN, |reason| (Category::Legacy, reason)))
}

#[derive(Deserialize)]
struct Document {
    includes_private: Option<bool>,
    #[serde(rename = "root")]
    _root: u32,
    #[serde(rename = "index")]
    _index: serde::de::IgnoredAny,
    #[serde(rename = "paths")]
    _paths: serde::de::IgnoredAny,
    format_version: u32,
    terrane_cache_identity: Option<String>,
    terrane_cache_crate: Option<String>,
    terrane_cache_package: Option<String>,
}

fn rustdoc(root: &File, path: &Path, rest: &str) -> bool {
    let Some((parent, name)) = rest.strip_suffix(".json").and_then(|s| s.rsplit_once('/')) else {
        return false;
    };
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
        return false;
    }
    let cached = parent
        .strip_prefix("target/terrane-rustdoc-cache/")
        .and_then(|s| s.split_once('/'))
        .is_some_and(|(role, hash)| {
            matches!(role, "owner" | "dependency") && legacy::hex(hash, 64)
        });
    let sysroot = parent
        .strip_prefix("rust-survey/sysroot/core/")
        .filter(|target| name == "core" && !target.contains('/'));
    let staged = parent
        .strip_prefix("target/rustdoc-")
        .and_then(|s| s.split_once('/'))
        .is_some_and(|(version, tail)| {
            version.parse::<u32>().is_ok()
                && (tail == "doc" || tail.strip_suffix("/doc").is_some_and(legacy::crate_name))
        });
    if !cached
        && !staged
        && sysroot.is_none()
        && !matches!(parent, "owner-rustdoc" | "dependency-rustdoc")
    {
        return false;
    }
    let Ok(file) = files::regular(root, path) else {
        return false;
    };
    let Ok(document) = serde_json::from_reader::<_, Document>(BufReader::new(file)) else {
        return false;
    };
    if cached {
        return document
            .terrane_cache_identity
            .is_some_and(|id| legacy::hex(&id, 64))
            && document.terrane_cache_crate.as_deref() == Some(name)
            && document
                .terrane_cache_package
                .is_some_and(|id| !id.is_empty());
    }
    if let Some(target) = sysroot {
        return files::regular(root, &path.with_file_name(".artifact-identity"))
            .ok()
            .and_then(|file| files::text(file, 1024).ok().flatten())
            .is_some_and(|text| {
                text.starts_with("build-toolchain=")
                    && text.contains(&format!(
                        "\nrustdoc-format={}\ntarget={target}\n",
                        document.format_version
                    ))
            });
    }
    document.format_version > 0
}

fn rustdoc_cache_tag(rest: &str) -> bool {
    let Some(name) = rest.strip_prefix("target/rustdoc-57/") else {
        return false;
    };
    // Cargo tags the staging root and the selected target, not its doc subtree.
    name == "CACHEDIR.TAG"
        || name
            .strip_suffix("/CACHEDIR.TAG")
            .is_some_and(|target| target.contains('-') && target.split('.').all(legacy::crate_name))
}

fn dependencies(root: &File, path: &Path, rest: &str) -> io::Result<Class> {
    Ok(match rest {
        "projection.json" => (
            Category::Protected,
            "local projection, possibly required offline",
        ),
        "projection.ref"
        | "Cargo.toml"
        | "src/lib.rs"
        | "local-source-identity"
        | "target/.rustc_info.json"
        | "target/rustdoc-57/.rustc_info.json" => (
            Category::Rebuildable,
            "dependency workspace and projection reference",
        ),
        _ if rustdoc_cache_tag(rest) => (Category::Rebuildable, "Rustdoc cache directory marker"),
        "oracle.json" | "program-oracle.json" => {
            let valid =
                legacy::read_json::<Proofs>(files::regular(root, path)?)?.is_some_and(|proofs| {
                    legacy::hex(&proofs.identity, 64)
                        && proofs
                            .bounds
                            .keys()
                            .chain(proofs.calls.keys())
                            .all(|key| legacy::hex(key, 64))
                });
            if valid {
                (Category::Legacy, "old workspace proof answers")
            } else {
                UNKNOWN
            }
        }
        _ if rustdoc(root, path, rest) => (Category::Legacy, "superseded Rustdoc data"),
        _ => hashed_dependency(root, path, rest)?,
    })
}

pub(super) fn classify(root: &File, path: &Path) -> io::Result<Class> {
    let Some(relative) = path.to_str() else {
        return Ok(UNKNOWN);
    };
    if path.extension().is_some_and(|ext| ext == "lock")
        || path.ends_with(".lock")
        || relative.ends_with("-lock")
        || relative.starts_with("locks/")
    {
        return Ok((Category::Protected, "coordination and dependency locks"));
    }
    if let Some((name, rest)) = relative
        .strip_prefix("build/")
        .and_then(|s| s.split_once('/'))
    {
        return Ok(build(root, path, name, rest));
    }
    if let Some(reason) = legacy::recognize(path, || files::regular(root, path))? {
        return Ok((Category::Legacy, reason));
    }
    if let Some(rest) = relative.strip_prefix("dependencies/") {
        return dependencies(root, path, rest);
    }
    Ok(match relative {
        "terrane-projection.generated.trn" => {
            (Category::Rebuildable, "generated projection source")
        }
        "projection-cache.json" => (Category::Protected, "project projection history"),
        _ if relative.starts_with("generated/") => (Category::Protected, "consumer outputs"),
        _ if staging(relative).is_some() => (Category::Legacy, "duplicate staged Cargo executable"),
        _ => UNKNOWN,
    })
}
//# SECURITY-END [cache.project-clean]

#[cfg(test)]
mod tests {
    use super::{Category, classify};
    use crate::shared_cache::project::{Action, Inodes, Inventory, Report};
    use std::fs::{self, File};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn current_outputs_survive_clean() {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "terrane-project-outputs-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(directory.join(".trn")).unwrap();
        let project = File::open(&directory).unwrap();
        let storage = directory.join(".trn");
        let root = File::open(&storage).unwrap();
        let cases: &[(Category, &[&str])] = &[
            (
                Category::Rebuildable,
                &[
                    "dependencies/target/rustdoc-57/.rustc_info.json",
                    "dependencies/target/rustdoc-57/CACHEDIR.TAG",
                    "dependencies/target/rustdoc-57/x86_64-unknown-linux-gnu/CACHEDIR.TAG",
                    "dependencies/target/rustdoc-57/wasm32-wasip1/CACHEDIR.TAG",
                    "dependencies/target/rustdoc-57/thumbv8m.main-none-eabi/CACHEDIR.TAG",
                    "build/application/terrane-debug.json",
                    "build/application/terrane-debug-disassembly-v2.json",
                ],
            ),
            (
                Category::Deliverable,
                &[
                    "build/application/artifacts/debug/libterrane_program.rlib",
                    "build/application/artifacts/debug/libterrane_program.rlib.terrane-debug.json",
                    "build/application/artifacts/debug/libterrane_program_application.so.terrane-debug.json",
                ],
            ),
            (
                Category::Unclassified,
                &[
                    "dependencies/target/rustdoc-58/.rustc_info.json",
                    "dependencies/target/rustdoc-57/doc/.rustc_info.json",
                    "dependencies/target/rustdoc-58/CACHEDIR.TAG",
                    "dependencies/target/rustdoc-57/doc/CACHEDIR.TAG",
                    "dependencies/target/rustdoc-57/x86_64-unknown-linux-gnu/doc/CACHEDIR.TAG",
                    "build/application/artifacts/debug/libother.rlib.terrane-debug.json",
                    "build/application/terrane-debug-notes.json",
                ],
            ),
        ];
        for &(category, names) in cases {
            for &name in names {
                let path = storage.join(name);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, b"retain").unwrap();
                assert_eq!(
                    classify(&root, Path::new(name)).unwrap().0,
                    category,
                    "{name}"
                );
            }
        }
        let inventory = |action| {
            let mut report = Report::default();
            Inventory {
                action,
                project: &project,
                root: &root,
                managed: None,
                inodes: &mut Inodes::default(),
                report: &mut report,
            }
            .visit(&root, &mut PathBuf::new(), None, 0)
            .unwrap();
            report
        };
        let info = inventory(Action::Info);
        let report = inventory(Action::Clean);
        assert_eq!(report.selected.files, 0);
        for &(category, names) in cases {
            assert_eq!(info.local[&category].files, names.len() as u64);
            for &name in names {
                assert_eq!(fs::read(storage.join(name)).unwrap(), b"retain", "{name}");
            }
        }
        fs::remove_dir_all(directory).unwrap();
    }
}
