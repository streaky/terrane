//! Conservative recognition of file-level artifacts from older local caches.
//!
//! Cargo candidates additionally require the caller to establish that the
//! target belongs to a Terrane-generated workspace and to lock that target.
use std::fs::File;
use std::io::{self, BufReader, Read as _};
use std::path::{Component, Path};

use serde::Deserialize;
use sha2::{Digest, Sha256};

//# SECURITY-BEGIN [cache.project-clean]
// Keep exact cache envelopes and Cargo layouts separate from user exports.
const SNAPSHOT: &str = "obsolete compiler snapshot";
const CARGO: &str = "obsolete Cargo intermediate";

pub(super) fn hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

fn base36(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|c| c.is_ascii_digit() || c.is_ascii_lowercase())
}

pub(super) fn crate_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    format: u32,
    compiler: String,
    key: String,
    checksum: String,
    value: Box<serde_json::value::RawValue>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reconciliation {
    format: u32,
    compiler: String,
    context: String,
    checksum: String,
    entries: Box<serde_json::value::RawValue>,
}

fn snapshot_name(name: &str) -> bool {
    matches!(name, "compilation.json" | "declarations.json")
        || name.strip_prefix("test-").is_some_and(|tail| {
            tail.strip_suffix("-runner.json")
                .or_else(|| tail.strip_suffix("-discovery.json"))
                .is_some_and(|tier| matches!(tier, "unit" | "integration" | "end-to-end"))
        })
}

pub(super) fn build_script(name: &str) -> bool {
    matches!(name, "build_script_build" | "build_script_main")
}

fn staged_file(package: &str, hash: &str, name: &str) -> bool {
    if !crate_name(package) || !hex(hash, 16) {
        return false;
    }
    if build_script(name) {
        // Unlike a library, the script name has no unit hash. Require its
        // separate rustc dep-info record during locked confirmation.
        return true;
    }
    let Some((stem, extension)) = name.rsplit_once('.') else {
        return false;
    };
    let Some((artifact, actual_hash)) = stem.rsplit_once('-') else {
        return false;
    };
    if actual_hash != hash {
        return false;
    }
    let target = artifact
        .strip_prefix("lib")
        .filter(|_| extension != "d")
        .unwrap_or(artifact);
    let probe = package == "terrane_dependency_projection"
        && [
            "terrane_probe_",
            "terrane_call_probe_",
            "terrane_type_probe_",
        ]
        .iter()
        .any(|prefix| {
            target
                .strip_prefix(prefix)
                .is_some_and(|id| id.parse::<u32>().is_ok())
        });
    if !probe && target != package.replace('-', "_") {
        return false;
    }
    match extension {
        "d" => true,
        "rlib" | "rmeta" | "so" => artifact.starts_with("lib"),
        _ => false,
    }
}

fn fingerprint_file(file: &str) -> bool {
    file == "invoked.timestamp"
        || [
            "bin-",
            "lib-",
            "doc-lib-",
            "dep-bin-",
            "dep-lib-",
            "output-bin-",
            "output-lib-",
            "build-script-build",
            "run-build-script-build",
        ]
        .iter()
        .any(|prefix| {
            file.strip_prefix(prefix).is_some_and(|name| {
                let stem = name.strip_suffix(".json").unwrap_or(name);
                (prefix.ends_with("build") && stem.is_empty()) || crate_name(stem)
            })
        })
}

pub(super) fn read_json<T: serde::de::DeserializeOwned>(file: File) -> io::Result<Option<T>> {
    if file.metadata()?.len() > 256 << 20 {
        return Ok(None);
    }
    match serde_json::from_reader(BufReader::new(file)) {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.is_io() => Err(io::Error::new(
            error.io_error_kind().unwrap_or(io::ErrorKind::Other),
            error,
        )),
        Err(_) => Ok(None),
    }
}

fn cargo_signature(mut file: File, name: &str) -> io::Result<bool> {
    let mut buf = [0; 1024];
    let len = file.read(&mut buf)?;
    let bytes = &buf[..len];
    Ok(
        match Path::new(name).extension().and_then(|ext| ext.to_str()) {
            Some("bin") => bytes.starts_with(b"RSIC"),
            Some("rlib") => bytes.starts_with(b"!<arch>\n"),
            Some("rmeta") => bytes.starts_with(b"rust\0") || bytes.is_empty(),
            Some("so" | "o") => bytes.starts_with(b"\x7fELF"),
            None if build_script(name) => bytes.starts_with(b"\x7fELF"),
            Some("d") => std::str::from_utf8(bytes).is_ok_and(|s| {
                s.split_once(": ")
                    .is_some_and(|(out, _)| Path::new(out).ends_with(name))
            }),
            _ if name == "invoked.timestamp" => {
                bytes == b"This file has an mtime of when this was started."
            }
            _ if name.starts_with("dep-") => bytes.starts_with(b"\x01\0\0\0\xff"),
            _ if name.starts_with("output-") => bytes.starts_with(br#"{"$message_type":"#),
            Some("json") => bytes.starts_with(br#"{"rustc":"#),
            _ => std::str::from_utf8(bytes).is_ok_and(|s| hex(s, 16)),
        },
    )
}

fn cargo_file(parts: &[&str]) -> bool {
    let [profile, tail @ ..] = parts else {
        return false;
    };
    if !super::profile(profile) {
        return false;
    }
    match tail {
        ["incremental", unit, session, file] => {
            let Some((name, id)) = unit.rsplit_once('-') else {
                return false;
            };
            let Some(rest) = session.strip_prefix("s-") else {
                return false;
            };
            let mut pieces = rest.split('-');
            let session_ok =
                (0..3).all(|_| pieces.next().is_some_and(base36)) && pieces.next().is_none();
            let file_ok = matches!(
                *file,
                "dep-graph.bin" | "dep-graph.part.bin" | "query-cache.bin" | "work-products.bin"
            ) || file.strip_suffix(".o").is_some_and(base36);
            crate_name(name) && base36(id) && session_ok && file_ok
        }
        ["build", package, hash, "out", file] => staged_file(package, hash, file),
        ["build", package, hash, "fingerprint", file] if crate_name(package) && hex(hash, 16) => {
            fingerprint_file(file)
        }
        [".fingerprint", slot, file] => {
            slot.rsplit_once('-')
                .is_some_and(|(name, hash)| crate_name(name) && hex(hash, 16))
                && fingerprint_file(file)
        }
        _ => false,
    }
}

// Rustdoc used both host and target-specific Cargo layouts inside its
// versioned scratch directory. Only strip those prefixes in that workspace.
fn cargo_target(parts: &[&str]) -> bool {
    match parts {
        ["dependencies", "target", directory, tail @ ..]
            if directory.strip_prefix("rustdoc-").is_some_and(|version| {
                !version.is_empty() && version.bytes().all(|c| c.is_ascii_digit())
            }) =>
        {
            match tail {
                [target, rest @ ..] if crate_name(target) && target.matches('-').count() >= 2 => {
                    cargo_file(rest)
                }
                _ => cargo_file(tail),
            }
        }
        ["dependencies" | "cache", "target", tail @ ..] => cargo_file(tail),
        _ => false,
    }
}

/// Classify one file relative to `.trn`; the caller provides safe access.
pub(super) fn recognize(
    relative: &Path,
    open: impl FnOnce() -> io::Result<File>,
) -> io::Result<Option<&'static str>> {
    let parts: Option<Vec<_>> = relative
        .components()
        .map(|part| match part {
            Component::Normal(value) => value.to_str(),
            _ => None,
        })
        .collect();
    let Some(parts) = parts else { return Ok(None) };
    match parts.as_slice() {
        ["cache", name] if snapshot_name(name) => snapshot(open()?, false),
        ["cache", "mutation-sites", name] if hex(name, 64) => snapshot(open()?, true),
        ["cache", "native-reconciliation.json"] => {
            let file = open()?;
            let Some(cache) = read_json::<Reconciliation>(file)? else {
                return Ok(None);
            };
            let entries: Result<std::collections::BTreeMap<&str, &serde_json::value::RawValue>, _> =
                serde_json::from_str(cache.entries.get());
            let valid = cache.format == 1
                && hex(&cache.compiler, 64)
                && hex(&cache.context, 64)
                && hex(&cache.checksum, 64)
                && format!("{:x}", Sha256::digest(cache.entries.get().as_bytes()))
                    == cache.checksum
                && entries.is_ok_and(|entries| entries.keys().all(|key| hex(key, 64)));
            Ok(valid.then_some(SNAPSHOT))
        }
        [.., name] if cargo_target(&parts) => Ok(cargo_signature(open()?, name)?.then_some(CARGO)),
        _ => Ok(None),
    }
}

fn snapshot(file: File, mutation: bool) -> io::Result<Option<&'static str>> {
    let Some(snapshot) = read_json::<Snapshot>(file)? else {
        return Ok(None);
    };
    let valid = (1..=5).contains(&snapshot.format)
        && hex(&snapshot.compiler, 64)
        && hex(&snapshot.key, 64)
        && (!mutation || snapshot.value.get().starts_with('['))
        && format!("{:x}", Sha256::digest(snapshot.value.get().as_bytes())) == snapshot.checksum;
    Ok(valid.then_some(SNAPSHOT))
}
//# SECURITY-END [cache.project-clean]

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn recognize_content(path: &str, content: &str) -> Option<&'static str> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let file = std::env::temp_dir().join(format!(
            "terrane-legacy-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&file, content).unwrap();
        let result = recognize(Path::new(path), || File::open(&file)).unwrap();
        std::fs::remove_file(file).unwrap();
        result
    }

    #[test]
    fn snapshots() {
        let h = "a".repeat(64);
        let checksum = format!("{:x}", Sha256::digest(b"[]"));
        let content = format!(
            r#"{{"format":5,"compiler":"{h}","key":"{h}","checksum":"{checksum}","value":[]}}"#
        );
        assert_eq!(
            recognize_content("cache/test-unit-runner.json", &content),
            Some(SNAPSHOT)
        );
        assert_eq!(
            recognize_content(&format!("cache/mutation-sites/{h}"), &content),
            Some(SNAPSHOT)
        );
        assert_eq!(
            recognize_content("cache/compilation.json", &content.replace("[]", "[1]")),
            None
        );
        assert_eq!(recognize_content("cache/user.json", &content), None);
        assert_eq!(
            recognize_content("build/test-unit/compilation.json", &content),
            None
        );
        let entries = format!(r#"{{"{h}":null}}"#);
        let digest = format!("{:x}", Sha256::digest(entries.as_bytes()));
        let native = format!(
            r#"{{"format":1,"compiler":"{h}","context":"{h}","checksum":"{digest}","entries":{entries}}}"#
        );
        assert_eq!(
            recognize_content("cache/native-reconciliation.json", &native),
            Some(SNAPSHOT)
        );
        assert_eq!(
            recognize_content(
                "cache/native-reconciliation.json",
                &native.replace("null", "true")
            ),
            None
        );
        assert_eq!(
            recognize_content("cache/native-reconciliation.json", "{}"),
            None
        );
    }

    #[test]
    fn cargo_boundaries() {
        let recognized = [
            (
                "dependencies/target/debug/incremental/terrane_probe_13-0blm5ppweheq4/s-hpl1wcyf5j-128mw5k-4j98sods6h43fpppszvgvksug/dep-graph.bin",
                "RSIC\0\0",
            ),
            (
                "cache/target/debug/build/autocfg/bdf2691c963bd7eb/out/libautocfg-bdf2691c963bd7eb.rlib",
                "!<arch>\n",
            ),
            (
                "dependencies/target/debug/build/terrane_dependency_projection/34aadcaf29d3531c/fingerprint/bin-terrane_probe_3203.json",
                r#"{"rustc":18}"#,
            ),
            (
                "dependencies/target/rustdoc-57/debug/build/autocfg/bdf2691c963bd7eb/out/libautocfg-bdf2691c963bd7eb.rlib",
                "!<arch>\n",
            ),
            (
                "dependencies/target/rustdoc-57/x86_64-unknown-linux-gnu/debug/build/http-range-header/e7d6aa98a24336a8/out/libhttp_range_header-e7d6aa98a24336a8.rmeta",
                "rust\0",
            ),
        ];
        for (path, content) in recognized {
            assert_eq!(recognize_content(path, content), Some(CARGO));
            assert_eq!(recognize_content(path, "personal notes"), None);
        }
        for path in [
            "cache/target/debug/terrane_program_test_unit",
            "dependencies/target/debug/.cargo-lock",
            "dependencies/target/debug/build/autocfg/bdf2691c963bd7eb/out/notes.txt",
            "dependencies/target/debug/build/autocfg/bdf2691c963bd7eb/out/libautocfg-0123456789abcdef.rlib",
            "build/test-unit/target/debug/build/autocfg/bdf2691c963bd7eb/out/libautocfg-bdf2691c963bd7eb.rlib",
            "dependencies/target/debug/incremental/notes/session/dep-graph.bin",
            "dependencies/target/rustdoc-local/debug/build/multer/6a79454071f4fa59/out/build_script_build",
            "dependencies/target/rustdoc-57/exports/debug/build/multer/6a79454071f4fa59/out/build_script_build",
            "cache/target/rustdoc-57/debug/build/multer/6a79454071f4fa59/out/build_script_build",
        ] {
            assert_eq!(
                recognize(Path::new(path), || panic!("unexpected read")).unwrap(),
                None
            );
        }
    }
}
