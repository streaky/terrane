use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "../../../tests/support/fixture.rs"]
mod fixture;
#[path = "../../../tests/support/private_cache.rs"]
mod private_cache;

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Package(PathBuf);
impl Package {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "terrane-compilation-cache-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(
            root.join("package.toml"),
            "package = 'cache-test'\nprelude = false\n[namespaces]\napp = 'src'\n",
        )
        .unwrap();
        Self(root.canonicalize().unwrap())
    }
    fn native_fixture(case: &str) -> Self {
        // Run and inspect the same spelling: `../..` and symlink aliases
        // deliberately have their own snapshots. Rustdoc masks host /tmp.
        let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let root = workspace.join("target").join(format!(
            "native-compilation-cache-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fixture::copy_project(&workspace.join("tests/conformance/run").join(case), &root);
        Self(root.canonicalize().unwrap())
    }
    fn build(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_terrane"))
            .arg("build")
            .arg(self.0.join("package.toml"))
            .output()
            .unwrap()
    }
    fn output(&self) -> String {
        let built = self.build();
        assert!(
            built.status.success(),
            "{}",
            String::from_utf8_lossy(&built.stderr)
        );
        let artifact = String::from_utf8(built.stdout).unwrap();
        let run = Command::new(artifact.trim()).output().unwrap();
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        String::from_utf8(run.stdout).unwrap()
    }
    fn source(&self, text: &str) {
        fs::write(self.0.join("src/main.trn"), text).unwrap();
    }
    fn snapshots(&self) -> PathBuf {
        use terrane_compiler::shared_cache::{Kind, directory};
        directory(Kind::Phase, self.0.as_os_str().as_encoded_bytes()).unwrap()
    }
    // Atomic replacement changes the inode. Observe it without backdating
    // files in the user's cache just to distinguish a hit from a rewrite.
    fn cache_stamp(&self, name: &str) -> (u64, std::time::SystemTime) {
        use std::os::unix::fs::MetadataExt as _;
        let meta = fs::metadata(self.snapshots().join(format!("{name}.json"))).unwrap();
        (meta.ino(), meta.modified().unwrap())
    }
}

impl Drop for Package {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn package_build_compiles_with_bodyless_consumer_reuse() {
    let package = Package::new();
    let manifest = package.0.join("package.toml");
    let mut text = fs::read_to_string(&manifest).unwrap();
    text.push_str("\n[consumers.reuse]\ncommand = 'python3'\nargs = ['consumer.py']\ndeclarations = ['/app::main']\n");
    fs::write(manifest, text).unwrap();
    fs::write(
        package.0.join("consumer.py"),
        r#"import json, pathlib, sys

offers = json.load(sys.stdin)["preparation"]["reusable_sources"]
responses = pathlib.Path("consumer-responses.jsonl")
metadata = {"revision": 1}
if responses.exists():
    assert offers == {"answer": metadata}, offers
    entry = {"identity": "answer", "reuse": True}
else:
    assert offers == {}, offers
    entry = {
        "identity": "answer",
        "source": "namespace generated/reuse\npublic function answer int; input int\n  return input * 2\n",
        "cache_metadata": metadata,
    }
with responses.open("a") as log:
    log.write(json.dumps(entry) + "\n")
json.dump({"format": 1, "generated_sources": [entry], "diagnostics": []}, sys.stdout)
"#,
    )
    .unwrap();

    let source = |input| {
        format!(
            "namespace app\nfrom /core/output import print\nfrom /generated/reuse import answer\nfunction main;\n  print; (answer; {input})\n"
        )
    };
    package.source(&source(21));
    assert_eq!(package.output(), "42\n");
    // Force new codegen while keeping the selected declaration and cached body valid.
    package.source(&source(22));
    assert_eq!(package.output(), "44\n");

    let log = fs::read_to_string(package.0.join("consumer-responses.jsonl")).unwrap();
    let mut entries = log.lines();
    let first: serde_json::Value = serde_json::from_str(entries.next().unwrap()).unwrap();
    assert!(first["source"].is_string());
    let second: serde_json::Value = serde_json::from_str(entries.next().unwrap()).unwrap();
    assert_eq!(
        second,
        serde_json::json!({"identity": "answer", "reuse": true})
    );
    assert_eq!(entries.next(), None);
}

#[test]
fn warm_compilation_tracks_content_and_source_membership_and_recovers_corruption() {
    if private_cache::run() {
        return;
    }
    let package = Package::new();
    package
        .source("namespace app\nfrom /core/output import print\nfunction main;\n  print; 'one'\n");
    assert_eq!(package.output(), "one\n");
    assert_eq!(package.output(), "one\n");
    let compilation_stamp = package.cache_stamp("compilation");
    let warm = package.build();
    assert!(
        warm.status.success(),
        "{}",
        String::from_utf8_lossy(&warm.stderr)
    );
    assert_eq!(package.cache_stamp("compilation"), compilation_stamp);
    // Same-size content edits must not depend on timestamps or file sizes.
    package
        .source("namespace app\nfrom /core/output import print\nfunction main;\n  print; 'two'\n");
    assert_eq!(package.output(), "two\n");
    fs::write(
        package.0.join("src/extra.trn"),
        "namespace app\nfunction extra;\n  return missing-binding\n",
    )
    .unwrap();
    let rejected = package.build();
    assert!(!rejected.status.success());
    assert_eq!(rejected.stdout, b"");
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("missing-binding"));
    fs::remove_file(package.0.join("src/extra.trn")).unwrap();
    assert_eq!(package.output(), "two\n");
    let cache = package.snapshots().join("compilation.json");
    assert!(cache.is_file());
    fs::write(&cache, "{ invalid cache").unwrap();
    assert_eq!(package.output(), "two\n");
    let mut entry: serde_json::Value = serde_json::from_slice(&fs::read(&cache).unwrap()).unwrap();
    entry["compiler"] = serde_json::Value::String("different-compiler".to_owned());
    fs::write(&cache, serde_json::to_vec(&entry).unwrap()).unwrap();
    assert_eq!(package.output(), "two\n");
}

#[cfg(unix)]
#[test]
fn alternating_package_aliases_reuse_only_their_own_diagnostics() {
    if private_cache::run() {
        return;
    }
    let package = Package::new();
    let links = Package::new();
    let alias = links.0.join("alias");
    std::os::unix::fs::symlink(&package.0, &alias).unwrap();
    let build = |root: &std::path::Path, hit: bool, expected: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_terrane"))
            .arg("build")
            .arg(root)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stderr}");
        assert_eq!(
            stderr.contains("reusing unchanged compilation"),
            hit,
            "{stderr}"
        );
        let path = format!("{}:", root.join("src/main.trn").display());
        assert!(
            stderr
                .lines()
                .any(|line| line.contains(&path) && line.contains("warning[W4006]")),
            "{stderr}"
        );
        let artifact = String::from_utf8(output.stdout).unwrap();
        let run = Command::new(artifact.trim()).output().unwrap();
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, expected.as_bytes());
    };
    for value in ["one", "two"] {
        package.source(&format!(
            "namespace app\nfrom /core/output import print\nfunction main;\n  _used = '{value}'\n  print; _used\n"
        ));
        let expected = format!("{value}\n");
        for hit in [false, true] {
            build(&package.0, hit, &expected);
            build(&alias, hit, &expected);
        }
    }
}

#[test]
fn changed_imported_contract_rechecks_unchanged_caller() {
    let package = Package::new();
    fs::create_dir_all(package.0.join("helper")).unwrap();
    fs::write(
        package.0.join("package.toml"),
        "package = 'cache-test'\nprelude = false\n[namespaces]\napp = 'src'\nhelper = 'helper'\n",
    )
    .unwrap();
    package.source("namespace app\nfrom /core/output import print\nfrom /helper import echo\nfunction main;\n  print; (echo; 'one')\n");
    let helper = package.0.join("helper/echo.trn");
    fs::write(
        &helper,
        "namespace helper\npublic function echo string; value string\n  return value\n",
    )
    .unwrap();
    assert_eq!(package.output(), "one\n");
    assert_eq!(package.output(), "one\n");
    fs::write(
        &helper,
        "namespace helper\npublic function echo string; value int\n  return 'changed'\n",
    )
    .unwrap();
    let rejected = package.build();
    assert!(!rejected.status.success());
    assert_eq!(rejected.stdout, b"");
    let diagnostic = String::from_utf8_lossy(&rejected.stderr);
    assert!(
        diagnostic.contains("string") && diagnostic.contains("int"),
        "{diagnostic}"
    );
    fs::write(
        &helper,
        "namespace helper\npublic function echo string; value string\n  return 'fixed'\n",
    )
    .unwrap();
    assert_eq!(package.output(), "fixed\n");
}

// These tests run under private_cache::run. Evict the actual payload; removing
// its project reference alone would simply repair that reference on an exact hit.
fn evict_projections() {
    let slots = std::env::home_dir()
        .unwrap()
        .join("cache/terrane-v1/projections");
    if slots.exists() {
        for slot in fs::read_dir(slots).unwrap() {
            let path = slot.unwrap().path().join("projection.bin");
            if path.is_file() {
                fs::remove_file(path).unwrap();
            }
        }
    }
}

#[test]
fn overlapping_aliases_preserve_cold_diagnostics_and_history() {
    if private_cache::run() {
        return;
    }
    let home = std::env::home_dir().unwrap();
    let fixture = || Package::native_fixture("projected-static-associated-owner");
    let original = fixture();
    let renamed = fixture();
    let manifest = renamed.0.join("package.toml");
    let text = fs::read_to_string(&manifest).unwrap().replace(
        "[rust-dependencies.bytes]",
        "[rust-dependencies.renamed]\npackage = 'bytes'",
    );
    fs::write(
        manifest,
        format!("{text}\n[rust-dependencies.itoa]\nversion = '=1.0.18'\n"),
    )
    .unwrap();
    let source = fs::read_to_string(original.0.join("src/main.trn")).unwrap();
    let check = |package: &Package, cache: &str| {
        Command::new(env!("CARGO_BIN_EXE_terrane"))
            .env("TERRANE_CACHE_DIR", home.join(cache))
            .env("CARGO_NET_OFFLINE", "true")
            .arg("check")
            .arg(&package.0)
            .output()
            .unwrap()
    };
    let history = || {
        let bytes = fs::read(renamed.0.join(".trn/projection-cache.json")).unwrap();
        let record: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        (
            record["content_hash"].as_str().unwrap().to_owned(),
            record["removed"].clone(),
        )
    };
    // The original spelling is unavailable in the second project, even if
    // the first just produced the document that declares the requested item.
    let rejection = |cache| {
        let failed = check(&renamed, cache);
        let message = String::from_utf8(failed.stderr).unwrap();
        assert!(
            !failed.status.success()
                && message.contains("error[S2027]: Rust dependency `bytes` is not declared"),
            "{message}"
        );
        let errors = message
            .lines()
            .filter(|line| line.contains("error["))
            .map(str::to_owned)
            .collect::<Vec<_>>();
        (errors, history())
    };
    let cold = rejection("cold");
    let warm = check(&original, "shared");
    assert!(
        warm.status.success(),
        "{}",
        String::from_utf8_lossy(&warm.stderr)
    );
    assert_eq!(rejection("shared"), cold);
    renamed.source(&source.replace("/deps/bytes/", "/deps/renamed/"));
    let recovered = check(&renamed, "shared");
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert_eq!(history(), cold.1);
}

#[test]
fn damaged_plans_and_proofs_preserve_cold_diagnostics() {
    if private_cache::run() {
        return;
    }
    let cache = std::env::home_dir().unwrap().join("cache/terrane-v1");
    let reject = || {
        let package = Package::native_fixture("projected-static-associated-owner");
        let source = fs::read_to_string(package.0.join("src/main.trn")).unwrap();
        package.source(&source.replace("/deps/bytes/", "/deps/undeclared/"));
        let result = Command::new(env!("CARGO_BIN_EXE_terrane"))
            // Each checkout is entered from a different shell and measured
            // separately. Recovered plans and bound decisions must still match.
            .current_dir(&package.0)
            .env("PWD", &package.0)
            .env("TERRANE_TEST_TIMING_FILE", package.0.join("timings"))
            .env("CARGO_NET_OFFLINE", "true")
            .arg("check")
            .arg(&package.0)
            .output()
            .unwrap();
        let stderr = String::from_utf8(result.stderr).unwrap();
        assert!(
            !result.status.success() && stderr.contains("error[S2027]"),
            "{stderr}"
        );
        let diagnostics = stderr
            .lines()
            .filter(|line| line.contains("error["))
            // Each invocation must diagnose its own tree. Compare the
            // relative path, location, code and message across checkouts.
            .map(|line| {
                line.strip_prefix(package.0.to_str().unwrap())
                    .unwrap()
                    .to_owned()
            })
            .collect::<Vec<_>>();
        (
            diagnostics,
            fs::read(package.0.join("terrane-dependencies.lock")).unwrap(),
            fs::read(package.0.join(".trn/projection-cache.json")).unwrap(),
        )
    };
    let cold = reject();
    let mut records = Vec::new();
    for category in ["rustdoc", "proofs"] {
        for slot in fs::read_dir(cache.join(category)).unwrap() {
            for file in fs::read_dir(slot.unwrap().path()).unwrap() {
                let path = file.unwrap().path();
                if path.extension().is_some_and(|ext| ext == "plan")
                    || path.ends_with("bounds.json")
                {
                    records.push((path.clone(), fs::read(&path).unwrap()));
                }
            }
        }
    }
    assert!(
        records
            .iter()
            .any(|(path, _)| path.extension().unwrap() == "plan")
    );
    // The projects must resolve from the shared evidence, not the completed
    // projection. An uncontained platform can have plans but no shared bounds.
    for damage in [false, true] {
        evict_projections();
        if damage {
            for (path, _) in &records {
                fs::write(path, "{truncated").unwrap();
            }
        }
        let (diagnostics, lock, history) = reject();
        assert_eq!(diagnostics, cold.0);
        assert_eq!(lock, cold.1);
        assert_eq!(history, cold.2);
        for (path, original) in &records {
            assert_eq!(&fs::read(path).unwrap(), original);
        }
    }
}

#[test]
fn native_generic_contracts_survive_projection_cache_reloads() {
    if private_cache::run() {
        return;
    }
    let package = Package::native_fixture("native-generic-executor");
    let accepted = fs::read_to_string(package.0.join("src/main.trn")).unwrap();
    let expected_output = fs::read_to_string(package.0.join("stdout.txt")).unwrap();
    let implicit_reference = r"namespace app
from /deps/witness import Connection, query
function implicit int64; connection mutable ref Connection
    bound = query; 'implicit'
    return bound.fetch; connection
function main;
    connection = Connection::new;
    print; (implicit; connection)
";
    let missing_interface = r"namespace app
from /deps/witness import advance
class unrelated
    value int = 0
function main;
    value = instance unrelated;
    print; (advance; value)
";
    let wrong_owner_executor = r"namespace app
from /deps/witness import owner_query
function main;
    invalid = 'not an executor'
    print; ((owner_query; 'wrong-owner').fetch; invalid)
";
    for (source, expected_error, expected_output) in [
        (accepted.as_str(), None, expected_output.as_str()),
        (implicit_reference, None, "1\n"),
        (missing_interface, Some("T0121"), ""),
        (wrong_owner_executor, Some("T0119"), ""),
    ] {
        package.source(source);
        evict_projections();
        let workspace = package.0.join(".trn/dependencies");
        let mut cold_diagnostics = None;
        for _ in 0..2 {
            // Force semantic reanalysis while retaining the projection on the second pass.
            let snapshots = package.snapshots();
            if snapshots.exists() {
                fs::remove_dir_all(snapshots).unwrap();
            }
            let checked = Command::new(env!("CARGO_BIN_EXE_terrane"))
                .arg("check")
                .arg(&package.0)
                .output()
                .unwrap();
            let stderr = String::from_utf8(checked.stderr).unwrap();
            let diagnostics = stderr
                .lines()
                .filter(|line| line.contains("error["))
                .map(str::to_owned)
                .collect::<Vec<_>>();
            if let Some(code) = expected_error {
                assert!(!checked.status.success(), "{stderr}");
                assert!(stderr.contains(&format!("error[{code}]")), "{stderr}");
                if code == "T0119" {
                    assert!(stderr.contains("does not satisfy"), "{stderr}");
                }
                assert!(!stderr.contains("S9003"), "{stderr}");
            } else {
                assert!(checked.status.success(), "{stderr}");
            }
            assert!(workspace.join("projection.ref").is_file());
            assert!(!workspace.join("projection.json").exists());
            if let Some(cold) = &cold_diagnostics {
                assert_eq!(&diagnostics, cold, "{stderr}");
            } else {
                cold_diagnostics = Some(diagnostics);
            }
        }
        if expected_error.is_none() {
            assert_eq!(package.output(), expected_output);
        }
    }
}

#[test]
fn native_receiver_predicates_survive_projection_cache_reloads() {
    if private_cache::run() {
        return;
    }
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let package = Package::native_fixture("projected-concrete-trait-operations");
    let accepted = fs::read_to_string(package.0.join("src/main.trn")).unwrap();
    let expected_output = fs::read_to_string(package.0.join("stdout.txt")).unwrap();
    let rejected =
        fs::read_to_string(workspace.join(
            "tests/conformance/reject/projected-receiver-predicate-owned-argument/src/main.trn",
        ))
        .unwrap();
    for (source, rejects) in [(accepted.as_str(), false), (rejected.as_str(), true)] {
        package.source(source);
        evict_projections();
        let workspace = package.0.join(".trn/dependencies");
        let answers = || {
            let mut key = workspace
                .canonicalize()
                .unwrap()
                .as_os_str()
                .as_encoded_bytes()
                .to_vec();
            key.push(0);
            key.extend_from_slice(b"program-oracle.json");
            terrane_compiler::shared_cache::directory(
                terrane_compiler::shared_cache::Kind::Proof,
                &key,
            )
            .unwrap()
            .join("program-oracle.json")
        };
        for pass in 0..2 {
            if rejects && pass == 1 {
                // Recover a rejected call from rustc, not the preceding accepted
                // call's reused target name or a partially written answer map.
                assert!(answers().is_file());
                fs::write(answers(), b"{").unwrap();
            }
            let snapshots = package.snapshots();
            if snapshots.exists() {
                fs::remove_dir_all(snapshots).unwrap();
            }
            let checked = Command::new(env!("CARGO_BIN_EXE_terrane"))
                .arg("check")
                .arg(&package.0)
                .output()
                .unwrap();
            let stderr = String::from_utf8(checked.stderr).unwrap();
            assert!(!workspace.join("src/bin").exists(), "{stderr}");
            assert!(workspace.join("projection.ref").is_file(), "{stderr}");
            assert!(!workspace.join("projection.json").exists());
            if rejects {
                assert!(!checked.status.success(), "{stderr}");
                assert!(stderr.contains("error[T0119]"), "{stderr}");
                assert!(stderr.contains("borrowed = ref value"), "{stderr}");
                let recovered: serde_json::Value =
                    serde_json::from_slice(&fs::read(answers()).unwrap()).unwrap();
                assert!(
                    recovered["calls"]
                        .as_object()
                        .unwrap()
                        .values()
                        .any(|call| call["answer"] == "No")
                );
            } else {
                assert!(checked.status.success(), "{stderr}");
            }
        }
        if !rejects {
            assert_eq!(package.output(), expected_output);
        }
    }
}

#[test]
fn native_borrowed_literals_survive_projection_cache_reloads() {
    if private_cache::run() {
        return;
    }
    let package = Package::native_fixture("native-borrowed-future");
    let expected = fs::read_to_string(package.0.join("stdout.txt")).unwrap();
    for _ in 0..2 {
        let snapshots = package.snapshots();
        if snapshots.exists() {
            fs::remove_dir_all(snapshots).unwrap();
        }
        assert_eq!(package.output(), expected);
    }
}

fn native_alias_package() -> Package {
    Package::native_fixture("projected-native-alias-identity")
}

fn native_alias_owner(package: &Package) -> PathBuf {
    package
        .0
        .join("fixture-registry/terrane-native-alias-owner-0.1.0/src/lib.rs")
}

#[test]
fn local_native_dependency_edits_invalidate_cached_projection_and_compilation() {
    let package = native_alias_package();
    let manifest = package.0.join("package.toml");
    let mut text = fs::read_to_string(&manifest).unwrap();
    text.push_str("\n[consumers.warm]\ncommand = 'python3'\nargs = ['consumer.py']\ndeclarations = ['/app::main']\n");
    fs::write(&manifest, text).unwrap();
    fs::write(
        package.0.join("consumer.py"),
        r#"import json, pathlib, sys
json.load(sys.stdin)
with pathlib.Path("consumer-executions").open("a") as log:
    log.write("executed\n")
source = "namespace generated/warm\npublic function value int;\n  return 42\n"
json.dump({"format": 1, "generated_sources": [{"identity": "value", "source": source}], "diagnostics": []}, sys.stdout)
"#,
    )
    .unwrap();
    let expected = fs::read_to_string(package.0.join("stdout.txt")).unwrap();
    assert_eq!(package.output(), expected);
    assert_eq!(package.output(), expected);
    let declarations_stamp = package.cache_stamp("declarations");
    let compilation_stamp = package.cache_stamp("compilation");
    let warm = Command::new(env!("CARGO_BIN_EXE_terrane"))
        .current_dir(&package.0)
        .env("PWD", &package.0)
        .env("OLDPWD", package.0.parent().unwrap())
        .env("SHLVL", "9")
        .env("_", env!("CARGO_BIN_EXE_terrane"))
        .env("TERRANE_TEST_TIMING_FILE", package.0.join("timings"))
        .arg("build")
        .arg(package.0.join("package.toml"))
        .output()
        .unwrap();
    assert!(
        warm.status.success(),
        "{}",
        String::from_utf8_lossy(&warm.stderr)
    );
    assert_eq!(package.cache_stamp("compilation"), compilation_stamp);
    assert_eq!(package.cache_stamp("declarations"), declarations_stamp);
    assert_eq!(
        fs::read_to_string(package.0.join("consumer-executions")).unwrap(),
        "executed\nexecuted\nexecuted\n"
    );
    let main = package.0.join("src/main.trn");
    let authored = fs::read_to_string(&main).unwrap();
    fs::write(
        &main,
        format!("{authored}\n// source-only cache regression\n"),
    )
    .unwrap();
    let edited = package.build();
    assert!(
        edited.status.success(),
        "{}",
        String::from_utf8_lossy(&edited.stderr)
    );
    assert!(String::from_utf8_lossy(&edited.stderr).contains("reused native semantic queries"));
    assert_eq!(package.output(), expected);
    let owner = native_alias_owner(&package);
    let source = fs::read_to_string(&owner).unwrap();
    let old_declarations = package.cache_stamp("declarations");
    let old_compilation = package.cache_stamp("compilation");
    fs::write(&owner, source.replace("Holder::new(19)", "Holder::new(39)")).unwrap();
    assert_eq!(package.output(), expected.replace("19\n", "39\n"));
    assert_ne!(package.cache_stamp("declarations"), old_declarations);
    assert_ne!(package.cache_stamp("compilation"), old_compilation);
    // The build that observed the Rust edit must publish both fresh snapshots.
    // Its very first unchanged successor must reuse them and still run the generator.
    let declarations_stamp = package.cache_stamp("declarations");
    let compilation_stamp = package.cache_stamp("compilation");
    let executions = fs::read_to_string(package.0.join("consumer-executions")).unwrap();
    let first_unchanged = package.build();
    assert!(
        first_unchanged.status.success(),
        "{}",
        String::from_utf8_lossy(&first_unchanged.stderr)
    );
    assert_eq!(package.cache_stamp("declarations"), declarations_stamp);
    assert_eq!(package.cache_stamp("compilation"), compilation_stamp);
    assert_eq!(
        fs::read_to_string(package.0.join("consumer-executions")).unwrap(),
        format!("{executions}executed\n")
    );
    fs::write(
        &owner,
        source.replace(
            "pub fn owner_byte(value: Holder<u8>) -> u8 {\n    value.into_value()\n}",
            "pub fn owner_byte(value: u16) -> u8 {\n    value as u8\n}",
        ),
    )
    .unwrap();
    // `rust` only emits compiler output: this must reject the obsolete caller before
    // generated Cargo compilation, not rely on rustc to discover stale type contracts.
    let emitted = Command::new(env!("CARGO_BIN_EXE_terrane"))
        .arg("rust")
        .arg(package.0.join("package.toml"))
        .output()
        .unwrap();
    assert!(!emitted.status.success());
    assert_eq!(emitted.stdout, b"");
}

#[test]
fn native_edit_rebases_compilation_without_consumers() {
    let package = native_alias_package();
    let expected = fs::read_to_string(package.0.join("stdout.txt")).unwrap();
    assert_eq!(package.output(), expected);
    let old = package.cache_stamp("compilation");
    let owner = native_alias_owner(&package);
    let source = fs::read_to_string(&owner).unwrap();
    fs::write(&owner, source.replace("Holder::new(19)", "Holder::new(39)")).unwrap();
    let expected = expected.replace("19\n", "39\n");
    assert_eq!(package.output(), expected);
    assert_ne!(package.cache_stamp("compilation"), old);
    let rebased = package.cache_stamp("compilation");
    assert_eq!(package.output(), expected);
    assert_eq!(package.cache_stamp("compilation"), rebased);
}

#[test]
fn native_edit_rebases_test_snapshots_without_consumers() {
    let package = native_alias_package();
    let unit = package.0.join("tests/unit");
    fs::create_dir_all(&unit).unwrap();
    fs::write(
        unit.join("native.trn"),
        concat!(
            "namespace app\n",
            "from /deps/owner import make_owner\n",
            "function test-native;\n",
            "    value = make_owner;\n",
            "    print; (value.into_value;)\n",
        ),
    )
    .unwrap();
    let run_test = |expected: &[u8]| {
        let report = package.0.join("report.json");
        let output = Command::new(env!("CARGO_BIN_EXE_terrane"))
            .args(["test", "--tier", "unit", "--report"])
            .arg(&report)
            .arg(&package.0)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let report: serde_json::Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
        assert_eq!(report["cases"][0]["stdout"], serde_json::json!(expected));
    };
    let snapshots = ["test-unit-discovery", "test-unit-runner"];
    run_test(b"19\n");
    let old = snapshots.map(|name| package.cache_stamp(name));
    let owner = native_alias_owner(&package);
    let source = fs::read_to_string(&owner).unwrap();
    fs::write(&owner, source.replace("Holder::new(19)", "Holder::new(39)")).unwrap();
    run_test(b"39\n");
    for (name, stamp) in snapshots.into_iter().zip(old) {
        assert_ne!(package.cache_stamp(name), stamp, "{name}");
    }
    let rebased = snapshots.map(|name| package.cache_stamp(name));
    run_test(b"39\n");
    for (name, stamp) in snapshots.into_iter().zip(rebased) {
        assert_eq!(package.cache_stamp(name), stamp, "{name}");
    }
}

#[test]
fn consumers_execute_with_cached_declarations_and_changed_output_rebuilds() {
    let package = Package::new();
    let consumer = package.0.join("consumer.py");
    fs::write(&consumer, r#"import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
request = json.load(sys.stdin)
assert request["format"] == 1
count = root / "executions"
count.write_text(str(int(count.read_text()) + 1 if count.exists() else 1))
value = int((root / "value").read_text())
source = f"namespace generated/cache\npublic function value int;\n  return {value}\n"
json.dump({"format": 1, "generated_sources": [{"identity": "value", "source": source}], "diagnostics": []}, sys.stdout)
"#).unwrap();
    fs::write(package.0.join("value"), "7").unwrap();
    fs::write(package.0.join("package.toml"), format!(
        "package = 'cache-test'\nprelude = false\n[namespaces]\napp = 'src'\n[consumers.cache]\ncommand = 'python3'\nargs = [{consumer:?}, {:?}]\ndeclarations = ['/app::seed']\n", package.0
    )).unwrap();
    package.source("namespace app\nfrom /core/output import print\nfrom /generated/cache import value\npublic function seed int;\n  return 1\nfunction main;\n  print; (value;)\n");
    assert_eq!(package.output(), "7\n");
    let declaration_stamp = package.cache_stamp("declarations");
    let compilation_stamp = package.cache_stamp("compilation");
    let warm = package.build();
    assert!(
        warm.status.success(),
        "{}",
        String::from_utf8_lossy(&warm.stderr)
    );
    assert_eq!(package.cache_stamp("declarations"), declaration_stamp);
    assert_eq!(package.cache_stamp("compilation"), compilation_stamp);
    assert_eq!(
        fs::read_to_string(package.0.join("executions")).unwrap(),
        "2"
    );
    fs::write(package.0.join("value"), "9").unwrap();
    assert_eq!(package.output(), "9\n");
    assert_eq!(package.cache_stamp("declarations"), declaration_stamp);
    assert_eq!(
        fs::read_to_string(package.0.join("executions")).unwrap(),
        "3"
    );
    // Consumer execution failure must not be hidden by either warm snapshot.
    fs::write(package.0.join("value"), "not an integer").unwrap();
    let failed = package.build();
    assert!(!failed.status.success());
    assert_eq!(failed.stdout, b"");
}

#[test]
fn consumer_rejections_keep_each_origin_in_stderr_and_report() {
    let package = Package::new();
    let main = "namespace app\nfunction main;\n";
    let other = "namespace app\n\n\npublic function helper;\n";
    package.source(main);
    fs::write(package.0.join("src/other.trn"), other).unwrap();
    fs::create_dir_all(package.0.join("tests/unit")).unwrap();
    fs::write(
        package.0.join("tests/unit/example.trn"),
        "namespace app\nfunction test-example;\n",
    )
    .unwrap();
    let manifest = package.0.join("package.toml");
    let mut text = fs::read_to_string(&manifest).unwrap();
    text.push_str("\n[consumers.reject]\ncommand = 'python3'\nargs = ['reject.py']\ndeclarations = ['/app::main', '/app::helper']\n");
    fs::write(manifest, text).unwrap();
    fs::write(package.0.join("reject.py"), r#"import json, sys
origins = {d["identity"]: d["origin"] for d in json.load(sys.stdin)["declarations"]}
diagnostics = [{"message": name, "declaration": origins["/app::" + name]} for name in ("helper", "main")]
json.dump({"format": 1, "generated_sources": [], "diagnostics": diagnostics}, sys.stdout)
"#).unwrap();

    let report_path = package.0.join("report.json");
    let output = Command::new(env!("CARGO_BIN_EXE_terrane"))
        .args(["test", "--tier", "unit", "--report"])
        .arg(&report_path)
        .arg(&package.0)
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(3), "{stderr}");
    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(report_path).unwrap()).unwrap();
    let rows = report["discovery"]["diagnostics"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{report}");
    let mut lines = stderr.lines().filter(|line| line.contains("error[S2061]"));
    for (row, (file, position, name, text)) in rows.iter().zip([
        ("other.trn", "4:17", "helper", other),
        ("main.trn", "2:10", "main", main),
    ]) {
        let path = package.0.join("src").join(file);
        let expected = format!("{}:{position}: error[S2061]: {name}", path.display());
        assert_eq!(lines.next(), Some(expected.as_str()), "{stderr}");
        assert_eq!(row["message"], name);
        let start = text.find(name).unwrap();
        assert_eq!(
            row["source"],
            serde_json::json!({"path": path, "start": start, "end": start + name.len()})
        );
    }
    assert!(lines.next().is_none(), "{stderr}");
}

#[cfg(unix)]
fn rejecting_consumer(package: &Package, mutate_inputs: bool) {
    let manifest = package.0.join("package.toml");
    let mut text = fs::read_to_string(&manifest).unwrap();
    text.push_str("\n[consumers.generate]\ncommand = '/bin/sh'\nargs = ['consumer.sh']\ndeclarations = ['/app::main']\n");
    fs::write(manifest, text).unwrap();
    let mutation = if mutate_inputs {
        "printf 'changed compiler input' > .trn/projection-cache.json\n"
    } else {
        ""
    };
    fs::write(
        package.0.join("consumer.sh"),
        format!("cat > /dev/null\n{mutation}cat response.json\n"),
    )
    .unwrap();
    fs::write(
        package.0.join("response.json"),
        serde_json::json!({
            "format": 1, "generated_sources": [],
            "diagnostics": [{"declaration": null, "message": "input rejected"}]
        })
        .to_string(),
    )
    .unwrap();
}

#[cfg(unix)]
#[test]
fn rejected_consumers_reuse_metadata_but_still_refresh_output() {
    let package = Package::new();
    package.source("namespace app\nfrom /core/output import print\nfrom /generated/answer import answer\nfunction main;\n    print; (answer;)\n");
    rejecting_consumer(&package, false);
    let rejected = package.build();
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("error[S2061]: input rejected"));
    let cache = package.snapshots().join("declarations.json");
    assert!(
        cache.is_file(),
        "successful declaration analysis survives consumer rejection"
    );
    let cache_stamp = package.cache_stamp("declarations");
    // A second rejection must consult the consumer but retain the loaded metadata
    // file, rather than deterministically recomputing and replacing its envelope.
    fs::write(
        package.0.join("response.json"),
        serde_json::json!({
            "format": 1, "generated_sources": [],
            "diagnostics": [{"declaration": null, "message": "second rejection"}]
        })
        .to_string(),
    )
    .unwrap();
    let rejected_again = package.build();
    assert!(!rejected_again.status.success());
    let diagnostic = String::from_utf8_lossy(&rejected_again.stderr);
    assert!(diagnostic.contains("S2061") && diagnostic.contains("second rejection"));
    assert_eq!(package.cache_stamp("declarations"), cache_stamp);
    for value in [42, 43] {
        fs::write(
            package.0.join("response.json"),
            serde_json::json!({
                "format": 1,
                "generated_sources": [{"identity": "answer", "source": format!(
                    "namespace generated/answer\npublic function answer int;\n    return {value}\n"
                )}],
                "diagnostics": [],
            })
            .to_string(),
        )
        .unwrap();
        assert_eq!(package.output(), format!("{value}\n"));
        assert_eq!(package.cache_stamp("declarations"), cache_stamp);
    }
}

#[cfg(unix)]
#[test]
fn rejected_consumer_input_mutations_do_not_publish_metadata() {
    let package = Package::new();
    package.source("namespace app\nfunction main int;\n    return 0\n");
    rejecting_consumer(&package, true);
    let rejected = package.build();
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("error[S2061]: input rejected"));
    assert_eq!(
        fs::read_to_string(package.0.join(".trn/projection-cache.json")).unwrap(),
        "changed compiler input"
    );
    assert!(
        !package.snapshots().join("declarations.json").exists(),
        "consumer mutation invalidates the bracketed compiler inputs"
    );
}
