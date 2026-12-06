use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use terrane_compiler::debugging::ProvenanceRole;
use terrane_compiler::with_compilation_cache;
use terrane_compiler::{CompilerOptions, DebugBuild, Package, compile_package_with_options};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Cleanup(PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn reload_debug_options_preserve_breakpoints() {
    let root = std::env::temp_dir().join(format!(
        "terrane-debug-cache-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _cleanup = Cleanup(root.clone());
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("package.toml"),
        "package = 'debug-cache'\nprelude = false\n[namespaces]\n'cache/app' = 'src'\n",
    )
    .unwrap();
    fs::write(
        root.join("src/main.trn"),
        "namespace cache/app\nfrom /core/output import print\nfunction main;\n    print; '🙂'\n",
    )
    .unwrap();
    let package = Package::load(&root).unwrap();
    compile_package_with_options(&package, CompilerOptions::default()).unwrap();
    assert!(
        !root.join(".trn/cache").exists(),
        "library compilation must not persist snapshots"
    );
    with_compilation_cache(|| {
        let plain = compile_package_with_options(
            &package,
            CompilerOptions {
                debug_build: DebugBuild::Disabled,
                ..CompilerOptions::default()
            },
        )
        .unwrap();
        assert!(
            plain
                .debug_information(Path::new("src/main.rs"))
                .unwrap()
                .is_none()
        );
        let options = CompilerOptions {
            debug_build: DebugBuild::EmbeddedSources,
            ..CompilerOptions::default()
        };
        compile_package_with_options(&package, options).unwrap();
        let warm = compile_package_with_options(&package, options).unwrap();
        let info = warm
            .debug_information(Path::new("src/main.rs"))
            .unwrap()
            .expect("debug options must not reuse non-debug output");
        let authored = info
            .sources
            .iter()
            .find(|source| source.uri.ends_with("main.trn"))
            .unwrap()
            .id;
        assert!(
            info.generated_files
                .iter()
                .flat_map(|file| &file.associations)
                .filter(|association| association.role == ProvenanceRole::User)
                .flat_map(|association| &association.causes)
                .any(|cause| cause.source_id == authored && cause.line == 4 && cause.column == 5)
        );
    });
}

#[test]
fn batch_timing_reports_outer_scope() {
    use terrane_compiler::{compile, with_check_batch};

    const PROBE: &str = "TERRANE_TEST_BATCH_TIMING_PROBE";
    const SOURCE: &str = "namespace example\nfunction main;\n";
    if std::env::var_os(PROBE).is_some() {
        with_check_batch(|| {
            for _ in 0..2 {
                with_check_batch(|| compile("example.trn", SOURCE.to_owned())).unwrap();
            }
        });
        assert!(std::panic::catch_unwind(|| with_check_batch(|| panic!("probe"))).is_err());
        return;
    }

    // Capture the real stderr protocol without changing other tests' environment.
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "batch_timing_reports_outer_scope", "--nocapture"])
        .env(PROBE, "1")
        .env("TERRANE_COMPILER_TIMINGS", "1")
        .output()
        .unwrap();
    let stderr = String::from_utf8(child.stderr).unwrap();
    assert!(child.status.success(), "{stderr}");
    let records: Vec<serde_json::Value> = stderr
        .lines()
        .filter_map(|line| line.strip_prefix("terrane-timing "))
        .map(|json| serde_json::from_str::<serde_json::Value>(json).unwrap())
        .filter(|record| record["phase"] == "check_batch")
        .collect();
    let [complete, unwind] = records.as_slice() else {
        panic!("expected one summary per outer scope: {stderr}");
    };
    assert_eq!(complete["outcome"], "complete");
    assert_eq!(unwind["outcome"], "unwind");
    for record in &records {
        assert_eq!(record["package"], "");
        assert!(record.get("consumer").is_none());
        assert!(record["elapsed_ns"].is_u64());
        for key in ["projection_hits", "projection_misses"] {
            assert!(record[key].is_u64(), "{key}: {record}");
        }
    }
    for (key, minimum) in [
        ("source_hits", 1),
        ("source_misses", 1),
        ("source_hit_bytes", SOURCE.len() as u64),
    ] {
        assert!(
            complete[key].as_u64().unwrap() >= minimum,
            "{key}: {complete}"
        );
        assert_eq!(unwind[key], 0, "{key}: {unwind}");
    }
}
