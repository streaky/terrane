use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use terrane_compiler::{
    ArtifactKind, BuildToolchain, CompilerOptions, IMPLICIT_PACKAGE_ID, Package, PanicProfile,
    RustDependency, analyze, compile_discovered_test_tier, compile_package,
    compile_package_with_options, compile_test_package, dependency_identity_parts,
    discover_test_package,
    native_build::{
        GeneratedCrateOptions, GeneratedCrateRole, UnsafeCodePolicy, prepare_cargo_command,
        write_generated_crate,
    },
    rust_ir::RenderedFile,
    shared_cache::{self, Kind},
    source_tree_hash,
    testing::{TestPackage, TestTier},
    with_tokio_runtime,
};

#[path = "../../../tests/support/private_cache.rs"]
mod private_cache;

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

struct TempPackage(std::path::PathBuf);

impl TempPackage {
    fn new() -> Self {
        let serial = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("terrane-package-{}-{serial}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, text).unwrap();
    }
}

impl Drop for TempPackage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn implicit_source_has_stable_package_contract() {
    let package = Package::implicit("examples/hello.trn", "namespace hello\n".to_owned());

    assert_eq!(package.identity, IMPLICIT_PACKAGE_ID);
    assert!(package.prelude);
    assert_eq!(package.root, Path::new("examples"));
    assert_eq!(package.units.len(), 1);
    assert_eq!(package.units[0].relative_path, Path::new("hello.trn"));
    assert_eq!(package.units[0].source.id(), 0);
}

#[test]
fn bare_implicit_source_uses_current_directory_as_root() {
    let package = Package::implicit("hello.trn", "namespace hello\n".to_owned());

    assert_eq!(package.root, Path::new("."));
    assert_eq!(package.units[0].relative_path, Path::new("hello.trn"));
}

#[test]
fn tokio_runtime_features_merge_by_package_identity() {
    let declared = RustDependency {
        name: "runtime".to_owned(),
        package: "tokio".to_owned(),
        version: "=1.53.0".to_owned(),
        features: vec!["net".to_owned()],
        default_features: false,
        target: None,
        effects: vec!["networking".to_owned()],
    };

    let merged = with_tokio_runtime(&[declared], &["rt", "time"]);

    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].name, "runtime");
    assert_eq!(merged[0].features, ["net", "rt", "time"]);
}

#[test]
fn manifest_discovers_sources_in_deterministic_path_order() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "# discovered source set\npackage = \"example.tools\"\nprelude = false\n[namespaces]\nzed = \"zed\"\nalpha = \"nested\"\n",
    );
    package.write("zed/zed.trn", "namespace zed\n");
    package.write("nested/alpha.trn", "namespace alpha\n");

    let loaded = Package::load(&package.0).unwrap();

    assert_eq!(loaded.identity, "example.tools");
    assert!(!loaded.prelude);
    assert_eq!(
        loaded
            .units
            .iter()
            .map(|unit| unit.relative_path.as_path())
            .collect::<Vec<_>>(),
        [Path::new("nested/alpha.trn"), Path::new("zed/zed.trn")]
    );
    assert_eq!(loaded.units[0].source.id(), 0);
    assert_eq!(loaded.units[1].source.id(), 1);
}

#[test]
fn threaded_task_transfer_uses_the_declaring_source() {
    let fixture = TempPackage::new();
    fixture.write(
        "package.toml",
        "package = \"example.transfer\"\nexecutor = \"threaded\"\n[namespaces]\nexample = \"src\"\n",
    );
    fixture.write(
        "src/worker.trn",
        "namespace example\nasync function produce int;\n  # Padding makes the unrelated borrow overlap this declaration's byte span.\n  return 42\n",
    );
    fixture.write(
        "src/borrow.trn",
        "namespace example\nasync function borrow int; value ref int\n  await produce;\n  return value\n",
    );
    fixture.write(
        "src/main.trn",
        "namespace example\nasync function main;\n  scope = task-scope;\n  child = scope.spawn; (produce;)\n  result = await scope.join; child\n  print; result.completed\n",
    );
    let package = Package::load(&fixture.0).unwrap();
    analyze(&package).expect("an unrelated borrow must not prevent spawning produce");
    fixture.write(
        "src/main.trn",
        "namespace example\nasync function main;\n  value = 42\n  scope = task-scope;\n  child = scope.spawn; (borrow; value)\n  result = await scope.join; child\n  print; result.completed\n",
    );
    let rejected = analyze(&Package::load(&fixture.0).unwrap()).unwrap_err();
    assert!(format!("{rejected:?}").contains("T0104"), "{rejected:?}");
    // A concrete helper can borrow from its caller's owned future, including
    // through a second helper. Spawning that same borrow directly is different.
    fixture.write(
        "src/wrapper.trn",
        "namespace example\nasync function wrapper int;\n  value = 42\n  first = await forward; value\n  return await forward; first + 1\nasync function forward int; value ref int\n  return await borrow; value\n",
    );
    fixture.write(
        "src/main.trn",
        "namespace example\nasync function main;\n  scope = task-scope;\n  child = scope.spawn; (wrapper;)\n  result = await scope.join; child\n  print; result.completed\n",
    );
    analyze(&Package::load(&fixture.0).unwrap()).expect("the wrapper owns the lender");
    fixture.write(
        "src/borrow.trn",
        "namespace example\nasync function read int; value ref int\n  return value\nasync function borrow int; value ref int\n  callback = read\n  return await (callback; value)\n",
    );
    let local = analyze(&Package::load(&fixture.0).unwrap()).unwrap_err();
    assert!(format!("{local:?}").contains("T0104"), "{local:?}");
}

#[test]
fn threaded_channel_await_is_not_a_spawn_proof() {
    let fixture = TempPackage::new();
    fixture.write(
        "package.toml",
        "package = \"example.channels\"\nexecutor = \"threaded\"\n[namespaces]\nexample = \"src\"\n",
    );
    let source = "namespace example
from /core/concurrency import channel, channel-block
async function exchange;
  pair = channel; int, 1, channel-block
  tx = pair.sender
  rx = pair.receiver
  sent = await (tx.send; 42)
  received = await rx.receive;
  print; sent.accepted, received.available
async function main;
  pair = channel; int, 1, channel-block
  tx = pair.sender
  rx = pair.receiver
  scope = task-scope;
";
    for operation in ["exchange;", "tx.send; 42", "rx.receive;"] {
        fixture.write(
            "src/main.trn",
            &format!("{source}  child = scope.spawn; ({operation})\n  await scope.join; child\n"),
        );
        let result = analyze(&Package::load(&fixture.0).unwrap());
        if operation == "exchange;" {
            result.expect("the worker owns both concrete channel futures");
        } else {
            let error = result.unwrap_err();
            assert!(
                format!("{error:?}").contains("T0104"),
                "{operation}: {error:?}"
            );
        }
    }
}

#[test]
fn unchanged_caller_mutability_tracks_an_edited_callee() {
    let fixture = TempPackage::new();
    fixture.write(
        "package.toml",
        "package = \"example.mutation-cache\"\n[namespaces]\nexample = \"src\"\n",
    );
    fixture.write(
        "src/main.trn",
        "namespace example\nfunction main;\n  local = 1\n  print; (update; local)\n",
    );
    let validate = |expected| {
        let package = Package::load(&fixture.0).unwrap();
        let semantic = terrane_compiler::with_compilation_cache(|| analyze(&package)).unwrap();
        let caller = semantic
            .units
            .iter()
            .find(|unit| unit.source_path.ends_with("main.trn"))
            .unwrap();
        let local = caller
            .typed_bindings
            .iter()
            .find(|binding| binding.name == "local")
            .unwrap();
        assert_eq!(local.mutable, expected);
        let cached =
            terrane_compiler::with_compilation_cache(|| compile_package(&package)).unwrap();
        let clean = compile_package(&package).unwrap();
        assert_eq!(cached.rust, clean.rust);
    };

    fixture.write(
        "src/update.trn",
        "namespace example\nfunction update int; value ref int\n  return value\n",
    );
    validate(false);
    // The unchanged caller also gets a different composition-local file ID.
    fixture.write("src/first.trn", "namespace example\n");
    fixture.write(
        "src/update.trn",
        "namespace example\nfunction update int; value mutable ref int\n  value = 2\n  return value\n",
    );
    validate(true);
}

#[test]
fn mutation_cache_rekeys_an_unchanged_file_after_throw_rewrite_changes() {
    use terrane_compiler::shared_cache::{Kind, directory};

    let fixture = TempPackage::new();
    fixture.write(
        "package.toml",
        "package = \"example.mutation-shape\"\n[namespaces]\nexample = \"src\"\n",
    );
    fixture.write(
        "src/main.trn",
        "namespace example\nfunction other throws problem;\n  throw problem\nfunction main;\n  value = 1\n  try\n    throw failure; value\n  catch\n    print; value\n",
    );
    let throwable = "namespace example\nfrom /core/errors import throwable\nclass problem implements throwable\n  message string = 'failure'\n  function render string;\n    return this.message\n";
    fixture.write(
        "src/failure.trn",
        &format!("{throwable}class failure implements throwable\n  message string = 'failure'\n  function construct; value int\n    print; value\n  function render string;\n    return this.message\n"),
    );
    let package = Package::load(&fixture.0).unwrap();
    let caller = package
        .units
        .iter()
        .find(|unit| unit.relative_path.ends_with("main.trn"))
        .unwrap();
    let source_path = caller.source.path().canonicalize().unwrap();
    let slot = directory(Kind::Source, source_path.as_os_str().as_encoded_bytes())
        .unwrap()
        .join("mutation-sites.json");
    let key = || {
        let snapshot: serde_json::Value =
            serde_json::from_slice(&fs::read(&slot).unwrap()).unwrap();
        snapshot["key"].as_str().unwrap().to_owned()
    };
    terrane_compiler::with_compilation_cache(|| compile_package(&package)).unwrap();
    let constructor_key = key();

    fixture.write(
        "src/failure.trn",
        &format!("{throwable}function failure problem; value mutable ref int\n  value = 2\n  return instance problem;\n"),
    );
    let package = Package::load(&fixture.0).unwrap();
    let cached = terrane_compiler::with_compilation_cache(|| compile_package(&package)).unwrap();
    let clean = compile_package(&package).unwrap();
    assert_ne!(key(), constructor_key);
    assert_eq!(cached.rust, clean.rust);
}

#[test]
fn manifest_can_explicitly_use_the_system_rust_toolchain() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"example.system-toolchain\"\nrust-toolchain = \"system\"\n[namespaces]\nexample = \"src\"\n",
    );
    package.write("src/main.trn", "namespace example\nfunction main;\n");

    let loaded = Package::load(&package.0).unwrap();

    assert_eq!(loaded.build_toolchain, BuildToolchain::System);
}

#[test]
fn manifest_can_select_a_dynamic_library_artifact() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"example.extension\"\nartifact = \"dynamic-library\"\n[namespaces]\nexample = \"src\"\n",
    );
    package.write("src/main.trn", "namespace example\nfunction main;\n");

    let loaded = Package::load(&package.0).unwrap();

    assert_eq!(loaded.artifact, ArtifactKind::DynamicLibrary);
}

#[test]
fn manifest_rejects_an_unknown_artifact_kind() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"example.extension\"\nartifact = \"shared\"\n[namespaces]\nexample = \"src\"\n",
    );
    package.write("src/main.trn", "namespace example\nfunction main;\n");

    let errors = Package::load(&package.0).unwrap_err();

    assert_eq!(errors.len(), 1);
    assert!(
        errors[0]
            .diagnostic
            .message
            .contains("`executable` or `dynamic-library`")
    );
}

#[test]
fn package_compilation_parses_every_discovered_unit() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"example.multi\"\n[namespaces]\nhello = \"hello\"\n\"hello/helpers\" = \"hello/helpers\"\n",
    );
    package.write(
        "hello/helpers/support.trn",
        "namespace hello/helpers\nconstant value = 1\n",
    );
    package.write(
        "hello/main.trn",
        "namespace hello\nfunction main;\n  print; >package pipeline\n",
    );

    let loaded = Package::load(&package.0).unwrap();
    let compilation = compile_package(&loaded).unwrap();

    assert!(compilation.rust.contains("// Namespace: hello\n"));
    assert!(
        compilation
            .rust
            .contains("String::from(\"package pipeline\")")
    );
}

#[test]
fn canonical_generated_rust_preserves_native_modules() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"native-layout\"\n[namespaces]\napp = \"src\"\n[rust-modules]\nadapter = \"adapter.rs\"\n",
    );
    package.write("src/main.trn", "namespace app\nfunction main;\n");
    let native = "//! Application adapter.\n\n// Preserve these bytes.\npub const TEXT: &str = r\"first\nsecond\";";
    package.write("adapter.rs", native);
    let options = CompilerOptions {
        require_canonical_rust: true,
        ..CompilerOptions::default()
    };
    let loaded = Package::load(&package.0).unwrap();
    let compilation = compile_package_with_options(&loaded, options).unwrap();
    assert!(
        compilation
            .rust
            .contains(&format!("mod adapter {{\n{native}\n}}\n"))
    );
    let files = compilation
        .rust_files_for(Path::new("src/main.rs"))
        .unwrap();
    let copied = files
        .iter()
        .find(|file| file.path.ends_with("adapter.rs"))
        .unwrap();
    assert_eq!(copied.contents, native);
}

#[test]
fn canonical_rust_reports_authored_syntax_at_its_source() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"native-syntax\"\n[namespaces]\napp = \"src\"\n[rust-modules]\nadapter = \"adapter.rs\"\n",
    );
    package.write("src/main.trn", "namespace app\nfunction main;\n");
    let options = CompilerOptions {
        require_canonical_rust: true,
        ..CompilerOptions::default()
    };
    let token_error = "pub const TEXT: &str = \"é🦀\"; let";
    let prefixed_error = "\u{feff}#!/usr/bin/env rustx\npub const TEXT: &str = \"é🦀\"; let";
    let attribute_error = "#! /* outer /* inner */ comment */ [allow(dead_code)]\nlet";
    let eof_error = "// é🦀\npub const VALUE: u8 = 1";
    package.write(
        "adapter.rs",
        "\u{feff}#!/usr/bin/env rustx\nconst VALUE: u8 = 1;",
    );
    let loaded = Package::load(&package.0).unwrap();
    compile_package_with_options(&loaded, options).unwrap();
    for (text, start, end) in [
        (
            token_error,
            token_error.find("let").unwrap(),
            token_error.len(),
        ),
        (
            prefixed_error,
            prefixed_error.find("let").unwrap(),
            prefixed_error.len(),
        ),
        (
            attribute_error,
            attribute_error.find("let").unwrap(),
            attribute_error.len(),
        ),
        (eof_error, eof_error.len(), eof_error.len()),
        ("fn malformed(", "fn malformed".len(), "fn malformed".len()),
        ("`", 0, 0),
    ] {
        package.write("adapter.rs", text);
        let loaded = Package::load(&package.0).unwrap();
        let failure = compile_package_with_options(&loaded, options).unwrap_err();
        let mut diagnostics = failure.located_diagnostics();
        let (source, diagnostic) = diagnostics.next().expect("expected a syntax diagnostic");
        assert!(diagnostics.next().is_none(), "{failure:?}");
        assert_eq!(source.path(), package.0.join("adapter.rs"));
        assert_eq!(diagnostic.code.as_ref(), "S1133");
        assert!(diagnostic.message.contains("cannot be parsed"));
        assert_eq!(
            diagnostic.primary,
            Some(terrane_compiler::Span::new(source.id(), start, end)),
            "{text:?}: {diagnostic:?}",
        );
    }
}

#[test]
fn yaml_only_runtime_omits_json_reader_without_pruning() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/run/yaml-only-runtime-support");
    let package = Package::load(&fixture).unwrap();
    let compilation = compile_package_with_options(
        &package,
        CompilerOptions {
            retain_rust_definitions: true,
            ..CompilerOptions::default()
        },
    )
    .unwrap();
    assert!(compilation.rust.contains("fn terrane_yaml_parse("));
    assert!(compilation.rust.contains("fn terrane_json_stringify("));
    assert!(!compilation.rust.contains("fn terrane_json_parse("));
    assert!(!compilation.rust.contains("fn terrane_json_canonical("));
}

#[test]
fn package_compilation_emits_functions_and_bindings_from_every_unit() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"example.multi\"\n[namespaces]\nhello = \"src\"\n",
    );
    package.write(
        "src/main.trn",
        "namespace hello\nfunction main;\n  print; (helper;)\n",
    );
    package.write(
        "src/support.trn",
        "namespace hello\nconstant value int = 41\nfunction helper int;\n  return value + 1\n",
    );

    let compilation = compile_package(&Package::load(&package.0).unwrap()).unwrap();

    assert!(
        compilation
            .rust
            .contains("static __TERRANE_F1_VALUE: std::sync::LazyLock<terrane_int_support::Int>")
    );
    assert!(
        compilation
            .rust
            .contains("fn helper() -> terrane_int_support::Int")
    );
    assert!(
        compilation
            .rust
            .contains("return &*__TERRANE_F1_VALUE + &terrane_int_support::Int::from(1_i128);")
    );
}

#[test]
fn package_entry_point_comes_from_resolved_function_declarations() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"example.entry\"\n[namespaces]\ndecoy = \"decoy\"\nactual = \"actual\"\n",
    );
    package.write(
        "decoy/decoy.trn",
        "namespace decoy\nconstant text = >>\n  function main;\n",
    );
    package.write(
        "actual/main.trn",
        "namespace actual\nfunction main;\n  print; >real entry\n",
    );

    let compilation = compile_package(&Package::load(&package.0).unwrap()).unwrap();

    assert!(compilation.rust.contains("// Namespace: actual\n"));
    assert!(compilation.rust.contains("String::from(\"real entry\")"));
}

#[test]
fn package_requires_one_unambiguous_main_function() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"example.entry\"\n[namespaces]\nfirst = \"first\"\nsecond = \"second\"\n",
    );
    package.write("first/first.trn", "namespace first\nconstant value = 1\n");
    package.write(
        "second/second.trn",
        "namespace second\nconstant value = 2\n",
    );

    let missing = compile_package(&Package::load(&package.0).unwrap()).unwrap_err();
    assert_eq!(missing[0].code, "S2015");

    package.write("first/first.trn", "namespace first\nfunction main;\n");
    package.write("second/second.trn", "namespace second\nfunction main;\n");
    let ambiguous = compile_package(&Package::load(&package.0).unwrap()).unwrap_err();
    assert_eq!(ambiguous[0].code, "S2016");
}

#[test]
fn syntax_failure_in_non_main_unit_stops_package_compilation() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"example.invalid\"\n[namespaces]\nhello = \"src\"\n",
    );
    package.write(
        "src/main.trn",
        "namespace hello\nfunction main;\n  print; >unreachable\n",
    );
    package.write("src/support.trn", "namespace hello\nvalue =\n");

    let failure = compile_package(&Package::load(&package.0).unwrap()).unwrap_err();

    let (source, diagnostic) = failure.located_diagnostics().next().unwrap();
    assert!(source.path().ends_with("support.trn"));
    assert_eq!(diagnostic.code, "S1019");
}

#[test]
fn malformed_manifests_report_all_manifest_errors() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "prelude = \"perhaps\"\nmystery = \"field\"\n[namespaces]\n\"Bad Root\" = \"../escape\"\nvalid = \"../escape\"\n",
    );

    let errors = Package::load(&package.0).unwrap_err();
    let messages = errors
        .iter()
        .map(|error| error.diagnostic.message.as_str())
        .collect::<Vec<_>>();

    assert!(messages.iter().any(|message| message.contains("prelude")));
    assert!(
        messages
            .iter()
            .any(|message| message.contains("must match `[a-z]"))
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("relative path"))
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("unknown manifest field"))
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("missing `package`"))
    );
}

#[test]
fn manifest_package_drives_complete_namespace_and_scope_resolution() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        concat!(
            "package = \"namespace-contract\"\n",
            "prelude = false\n",
            "[namespaces]\n",
            "shared = \"shared\"\n",
            "\"app/support\" = \"app/support\"\n",
            "\"app/child\" = \"app/child\"\n",
        ),
    );
    package.write(
        "shared/exports.trn",
        "namespace shared\npublic constant item = 1\n",
    );
    package.write(
        "app/support/parent.trn",
        "namespace app/support\npublic constant parent = 1\n",
    );
    package.write(
        "app/child/consumer.trn",
        concat!(
            "namespace app/child\n",
            "from /core/types import int\n",
            "from /shared import item\n",
            "from ../support import parent\n",
            "function run; argument int\n",
            "  from /core/output import print as local-print\n",
            "  value = argument\n",
        ),
    );

    let loaded = Package::load(&package.0).unwrap();
    let analyzed = analyze(&loaded).unwrap();
    let consumer = analyzed
        .units
        .iter()
        .find(|unit| unit.namespace == "/app/child")
        .unwrap();
    let body_offset = consumer.source.text().find("value =").unwrap();

    assert_eq!(analyzed.identity, "namespace-contract");
    assert!(!analyzed.prelude);
    assert!(analyzed.symbol("/app/child", "item").is_some());
    assert!(analyzed.symbol("/app/child", "parent").is_some());
    assert!(
        analyzed
            .resolve_name_at(consumer, body_offset, "argument")
            .is_some()
    );
    assert!(
        analyzed
            .resolve_name_at(consumer, body_offset, "local-print")
            .is_some()
    );
}

#[test]
fn missing_namespace_directories_are_package_errors() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"missing-source\"\n[namespaces]\nabsent = \"absent\"\n",
    );

    let errors = Package::load(package.0.join("package.toml")).unwrap_err();

    assert!(
        errors[0]
            .diagnostic
            .message
            .contains("cannot read namespace directory")
    );
}

#[test]
fn empty_namespace_roots_are_package_errors() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"empty-root\"\n[namespaces]\napp = \"app\"\ntools = \"tools\"\n",
    );
    package.write("app/main.trn", "namespace app\n");
    fs::create_dir_all(package.0.join("tools")).unwrap();

    let errors = Package::load(package.0.join("package.toml")).unwrap_err();

    assert_eq!(errors.len(), 1);
    assert!(
        errors[0]
            .diagnostic
            .message
            .contains("namespace root `/tools` contains no `.trn` source files")
    );
}

#[test]
fn namespace_mappings_discover_sources_in_sorted_order() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"mapped\"\nprelude = false\n[namespaces]\napp = \"src\"\n\"app/private\" = \"src/http/private\"\n",
    );
    package.write("src/zeta.trn", "namespace app\n");
    package.write("src/http/beta.trn", "namespace app/http\n");
    package.write("src/http/alpha.trn", "namespace app/http\n");
    package.write("src/http/private/internal.trn", "namespace app/private\n");
    package.write("outside.trn", "namespace ignored\n");

    let loaded = Package::load(&package.0).unwrap();
    assert_eq!(
        loaded
            .units
            .iter()
            .map(|unit| unit.relative_path.as_path())
            .collect::<Vec<_>>(),
        [
            Path::new("src/http/alpha.trn"),
            Path::new("src/http/beta.trn"),
            Path::new("src/http/private/internal.trn"),
            Path::new("src/zeta.trn"),
        ]
    );
    assert_eq!(
        loaded
            .units
            .iter()
            .map(|unit| unit.expected_namespace.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["/app/http", "/app/http", "/app/private", "/app"]
    );
}

#[test]
fn namespace_mappings_reject_duplicate_directories() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"mapped\"\n[namespaces]\napp = \"src\"\ntools = \"src\"\n",
    );

    let errors = Package::load(&package.0).unwrap_err();
    assert!(
        errors[0]
            .diagnostic
            .message
            .contains("map to the same directory")
    );
}

#[test]
fn semantic_analysis_checks_mapped_directory_correspondence() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"mapped\"\n[namespaces]\napp = \"src\"\n",
    );
    package.write("src/http/main.trn", "namespace app/wrong\n");

    let failure = analyze(&Package::load(&package.0).unwrap()).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "S2020");
    assert!(
        failure.diagnostics[0]
            .message
            .contains("does not match `/app/http`")
    );
}

#[test]
fn namespace_mapping_directories_are_normalized_before_discovery_and_deduplication() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"mapped\"\n[namespaces]\napp = \"./src\"\ntools = \"src\"\n",
    );
    package.write("src/http/main.trn", "namespace app/http\n");

    let errors = Package::load(&package.0).unwrap_err();
    assert!(
        errors[0]
            .diagnostic
            .message
            .contains("map to the same directory")
    );

    package.write(
        "package.toml",
        "package = \"mapped\"\n[namespaces]\napp = \"./src\"\n",
    );
    let loaded = Package::load(&package.0).unwrap();
    assert_eq!(
        loaded.units[0].expected_namespace.as_deref(),
        Some("/app/http")
    );
}

#[test]
fn namespace_mapping_rejects_invalid_roots_and_directory_segments() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"mapped\"\n[namespaces]\n\"/\" = \"root\"\n\"app/con\" = \"reserved\"\n\"app/bad-\" = \"bad\"\nvalid = \"src\"\n",
    );
    package.write("src/Http/main.trn", "namespace valid/http\n");

    let errors = Package::load(&package.0).unwrap_err();
    let messages = errors
        .iter()
        .map(|error| error.diagnostic.message.as_str())
        .collect::<Vec<_>>();
    assert!(
        messages
            .iter()
            .any(|message| message.contains("cannot be declared"))
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("`con` is reserved"))
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("`bad-` must match"))
    );
    package.write(
        "package.toml",
        "package = \"mapped\"\n[namespaces]\nvalid = \"src\"\n",
    );
    let errors = Package::load(&package.0).unwrap_err();
    assert!(
        errors[0]
            .diagnostic
            .message
            .contains("directory segment `Http` must match")
    );
}

#[cfg(unix)]
#[test]
fn namespace_discovery_follows_symlinked_source_files() {
    use std::os::unix::fs::symlink;

    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"mapped\"\n[namespaces]\napp = \"src\"\n",
    );
    package.write("elsewhere/helper.trn", "namespace app\n");
    fs::create_dir_all(package.0.join("src")).unwrap();
    symlink("../elsewhere/helper.trn", package.0.join("src/helper.trn")).unwrap();

    let loaded = Package::load(&package.0).unwrap();
    assert_eq!(loaded.units.len(), 1);
    assert_eq!(loaded.units[0].relative_path, Path::new("src/helper.trn"));
}

#[test]
fn parse_callbacks_resolve_through_import_aliases() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"callback-alias\"\n[namespaces]\ncallbacks = \"callbacks\"\napp = \"app\"\n",
    );
    package.write(
        "callbacks/parse.trn",
        "namespace callbacks\npublic function decode int; text string\n  return text.radix; 10\n",
    );
    package.write(
        "app/main.trn",
        "namespace app\nfrom /callbacks import decode as parse-decimal\nfunction main;\n  text string = >42\n  value int = text.parse; parse-decimal\n",
    );

    let compilation = compile_package(&Package::load(&package.0).unwrap()).unwrap();

    assert!(compilation.rust.contains("parse_radix"));
    assert!(compilation.rust.contains("decode"));
}

#[test]
fn rust_dependency_manifest_preserves_resolution_inputs() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"dependencies\"\n[namespaces]\napp = \"src\"\n[rust-dependencies.http]\npackage = \"reqwest\"\nversion = \"=0.12.23\"\nfeatures = [\"blocking\", \"rustls-tls-webpki-roots\"]\ndefault-features = false\ntarget = \"x86_64-unknown-linux-gnu\"\n",
    );
    package.write("src/main.trn", "namespace app\nfunction main;\n");

    let loaded = Package::load(&package.0).unwrap();

    assert_eq!(loaded.rust_dependencies.len(), 1);
    let dependency = &loaded.rust_dependencies[0];
    assert_eq!(dependency.name, "http");
    assert_eq!(dependency.package, "reqwest");
    assert_eq!(dependency.version, "=0.12.23");
    assert_eq!(dependency.features, ["blocking", "rustls-tls-webpki-roots"]);
    assert!(!dependency.default_features);
    assert_eq!(
        dependency.target.as_deref(),
        Some("x86_64-unknown-linux-gnu")
    );
}

#[test]
fn capability_profile_and_dependency_effects_are_loaded() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"profiled\"\n[profile]\nname = \"service\"\ncapabilities = [\"build\", \"networking\", \"tls\"]\npanic = \"abort\"\n[namespaces]\napp = \"src\"\n[rust-dependencies.http]\npackage = \"httpdate\"\nversion = \"=1.0.3\"\neffects = [\"networking\"]\n",
    );
    package.write("src/main.trn", "namespace app\nfunction main;\n");

    let loaded = Package::load(&package.0).unwrap();

    assert_eq!(loaded.profile.name, "service");
    assert_eq!(loaded.profile.panic, PanicProfile::Abort);
    assert!(loaded.profile.allows("networking"));
    assert!(!loaded.profile.allows("filesystem"));
    assert_eq!(loaded.rust_dependencies[0].effects, ["networking"]);
}

#[test]
fn dependency_effect_outside_selected_profile_is_rejected() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"profiled\"\n[profile]\nname = \"restricted\"\ncapabilities = [\"build\", \"filesystem\"]\n[namespaces]\napp = \"src\"\n[rust-dependencies.http]\npackage = \"httpdate\"\nversion = \"=1.0.3\"\neffects = [\"networking\"]\n",
    );
    package.write("src/main.trn", "namespace app\nfunction main;\n");

    let errors = Package::load(&package.0).unwrap_err();

    assert!(errors.iter().any(|error| {
        error
            .diagnostic
            .message
            .contains("forbids effect `networking`")
    }));
}

#[test]
fn unknown_capability_and_effect_names_are_rejected() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"profiled\"\n[profile]\ncapabilities = [\"networking\", \"telepathy\"]\n[namespaces]\napp = \"src\"\n[rust-dependencies.http]\npackage = \"httpdate\"\nversion = \"=1.0.3\"\neffects = [\"networking\", \"prophecy\"]\n",
    );
    package.write("src/main.trn", "namespace app\nfunction main;\n");

    let errors = Package::load(&package.0).unwrap_err();
    let messages = errors
        .iter()
        .map(|error| error.diagnostic.message.as_str())
        .collect::<Vec<_>>();

    assert!(messages.contains(&"unknown profile capability `telepathy`"));
    assert!(messages.contains(&"Rust dependency `http` declares unknown effect `prophecy`"));
}

#[test]
fn test_packages_discover_and_lower_tiered_ordinary_functions() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"native-tests\"\nprelude = false\n[namespaces]\napp = \"src\"\n",
    );
    package.write(
        "src/library.trn",
        "namespace app\npublic constant value = 1\n",
    );
    package.write(
        "tests/unit/z-last.trn",
        "namespace app\nasync function test-later;\n",
    );
    package.write(
        "tests/unit/a-first.trn",
        "namespace app\nfunction test-first;\n",
    );
    package.write(
        "tests/integration/public.trn",
        "namespace app-tests\nfrom /app import value\nfunction test-public;\n  value\n",
    );

    let test_package = TestPackage::load(&package.0).unwrap();
    let compiled = compile_test_package(
        &test_package,
        CompilerOptions {
            require_canonical_rust: true,
            ..CompilerOptions::default()
        },
    )
    .unwrap();
    let cases = compiled
        .iter()
        .flat_map(|tier| tier.cases.iter())
        .collect::<Vec<_>>();

    assert_eq!(
        cases
            .iter()
            .map(|case| (case.tier, case.identity.as_str()))
            .collect::<Vec<_>>(),
        [
            (TestTier::Unit, "/app::test-first"),
            (TestTier::Unit, "/app::test-later"),
            (TestTier::Integration, "/app-tests::test-public"),
        ]
    );
    assert_eq!(compiled.len(), 2);
    assert!(
        compiled
            .iter()
            .all(|tier| tier.compilation.rust.contains("match selected.as_str()"))
    );
    assert!(
        compiled
            .iter()
            .all(|tier| tier.compilation.rust.contains("\"0\" =>"))
    );
    assert!(
        compiled
            .iter()
            .find(|tier| tier.tier == TestTier::Unit)
            .unwrap()
            .compilation
            .rust
            .contains("__terrane_run(async move")
    );
}

#[test]
fn standalone_test_tier_preserves_authored_rust_at_runtime() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"native-test-layout\"\nprelude = false\n[namespaces]\napp = \"src\"\n[rust-modules]\nadapter = \"adapter.rs\"\n",
    );
    package.write("src/main.trn", "namespace app\nfunction main;\n");
    package.write(
        "adapter.rs",
        "//! Test adapter.\npub const TEXT: &str = r\"first\nsecond\";",
    );
    package.write(
        "tests/unit/layout.trn",
        "namespace app\nfunction test-native-layout;\n  rust\n    println!(\"{}\", crate::adapter::TEXT);\n",
    );

    let test_package = TestPackage::load(&package.0).unwrap();
    let mut tiers = compile_test_package(
        &test_package,
        CompilerOptions {
            require_canonical_rust: true,
            ..CompilerOptions::default()
        },
    )
    .unwrap();
    let tier = tiers.pop().unwrap();
    assert_eq!(tier.tier, TestTier::Unit);
    let mut compilation = tier.compilation;
    let crate_dir = package.0.join(".trn/native-test");
    let role = GeneratedCrateRole::UnitTest;
    write_generated_crate(
        &crate_dir,
        &[RenderedFile {
            path: "src/main.rs".to_owned(),
            contents: std::mem::take(&mut compilation.rust),
            associations: Vec::new(),
        }],
        &tier.package.units,
        &compilation.rust_dependencies,
        GeneratedCrateOptions {
            role,
            panic: tier.package.profile.panic,
            uses_child_process: compilation.requires_child_process,
            uses_process_signals: compilation.requires_process_signals,
            uses_platform_support: compilation.requires_platform_support,
            uses_regex_support: compilation.requires_regex_support,
            uses_async_runtime: compilation.requires_async_runtime,
            uses_tokio_blocking: compilation.requires_blocking_runtime,
            uses_tokio_sync: compilation.requires_runtime_sync,
            build_toolchain: tier.package.build_toolchain,
            unsafe_code: UnsafeCodePolicy::Forbid,
            artifact: ArtifactKind::Executable,
        },
    )
    .unwrap();
    let target = crate_dir.join("target");
    let (mut cargo, _lease) =
        prepare_cargo_command(&crate_dir, &target, &compilation, role).unwrap();
    let built = cargo
        .args(["build", "--offline", "--quiet"])
        .output()
        .unwrap();
    assert!(built.status.success(), "{built:?}");
    let output = Command::new(target.join("debug").join(role.cargo_name()))
        .arg(tier.cases[0].selector.to_string())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"first\nsecond\n");
}

#[test]
fn discovered_test_tiers_lower_without_rediscovery_warnings() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"discovered-native-tests\"\nprelude = false\n[namespaces]\napp = \"src\"\n",
    );
    package.write(
        "src/library.trn",
        "namespace app\npublic constant value = 1\n",
    );
    package.write(
        "tests/unit/case.trn",
        "namespace app\nfunction test-discovered;\n  value\n",
    );
    let test_package = TestPackage::load(&package.0).unwrap();
    let mut discovered = discover_test_package(&test_package, CompilerOptions::default()).unwrap();

    assert_eq!(discovered.len(), 1);
    assert!(
        discovered[0]
            .warnings
            .iter()
            .all(|warning| warning.code != "W4005")
    );
    let compiled =
        compile_discovered_test_tier(discovered.pop().unwrap(), CompilerOptions::default())
            .unwrap();
    assert_eq!(compiled.cases[0].identity, "/app::test-discovered");
    assert!(
        compiled
            .compilation
            .rust
            .contains("match selected.as_str()")
    );
}

#[test]
fn test_discovery_ignores_nested_compiler_inventory() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"nested-test-inventory\"\nprelude = false\n[namespaces]\napp = \"src\"\n",
    );
    package.write(
        "src/library.trn",
        "namespace app\npublic constant value = 1\n",
    );
    package.write(
        "tests/unit/fixture/.trn/terrane-projection.generated.trn",
        "this generated inventory is intentionally malformed",
    );
    package.write(
        "tests/unit/fixture/real.trn",
        "namespace app\nfunction test-authored;\n",
    );
    package.write(
        "tests/integration/api.trn",
        "namespace app-tests\nfunction test-integration;\n",
    );

    let test_package = TestPackage::load(&package.0).unwrap();
    let mut discovered = discover_test_package(&test_package, CompilerOptions::default()).unwrap();
    discovered.sort_by_key(|tier| tier.tier);
    assert_eq!(
        discovered.iter().map(|tier| tier.tier).collect::<Vec<_>>(),
        [TestTier::Unit, TestTier::Integration],
    );
    let cases = discovered
        .into_iter()
        .flat_map(|tier| tier.cases)
        .map(|case| (case.tier, case.identity))
        .collect::<Vec<_>>();
    assert_eq!(
        cases,
        [
            (TestTier::Unit, "/app::test-authored".to_owned()),
            (
                TestTier::Integration,
                "/app-tests::test-integration".to_owned()
            ),
        ],
    );
}

#[test]
fn discovered_tests_keep_production_index_expression_source_provenance() {
    let workspace = TempPackage::new();
    workspace.write(
        "library/package.toml",
        "package = \"acme/lib\"\nartifact = \"library\"\nprelude = false\n[namespaces]\n\"acme/lib\" = \"src\"\n",
    );
    workspace.write(
        "library/src/library.trn",
        "namespace acme/lib\nfrom /core/collections import list\npublic function digit int; values list of int\n    return values[0]\n",
    );
    workspace.write(
        "app/package.toml",
        "package = \"indexed-discovery\"\nprelude = false\n[namespaces]\napp = \"src\"\n[rust-modules]\nadapter = \"rust/adapter.rs\"\n[terrane-dependencies.acme.lib]\npath = \"../library\"\n",
    );
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfrom /acme/lib import digit\n",
    );
    workspace.write("app/rust/adapter.rs", "pub fn adapter() {}\n");
    workspace.write(
        "app/tests/unit/case.trn",
        "namespace app\nfrom /acme/lib import digit\nfrom /core/collections import list\nfunction test-digit;\n    digit; (list; 7)\n",
    );

    let test_package = TestPackage::load(workspace.0.join("app")).unwrap();
    let tier = &test_package.tier_packages[&TestTier::Unit];
    let mut source_ids = BTreeSet::new();
    for unit in &tier.units {
        assert!(source_ids.insert(unit.source.id()), "duplicate source ID");
    }
    for module in &tier.authored_rust_modules {
        assert!(source_ids.insert(module.source.id()), "duplicate source ID");
    }

    let mut discovered = discover_test_package(&test_package, CompilerOptions::default()).unwrap();
    assert_eq!(discovered.len(), 1);
    assert_eq!(discovered[0].cases.len(), 1);
    assert_eq!(discovered[0].cases[0].identity, "/app::test-digit");
    let compiled =
        compile_discovered_test_tier(discovered.pop().unwrap(), CompilerOptions::default())
            .unwrap();
    assert_eq!(compiled.cases.len(), 1);
    assert_eq!(compiled.cases[0].identity, "/app::test-digit");
}

#[test]
fn invalid_test_signatures_are_source_diagnostics() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"invalid-native-tests\"\nprelude = false\n[namespaces]\napp = \"src\"\n",
    );
    package.write("src/library.trn", "namespace app\nconstant value = 1\n");
    package.write(
        "tests/unit/case.trn",
        "namespace app\nfunction test-invalid int; supplied int\n  return supplied\n",
    );

    let failure = compile_test_package(
        &TestPackage::load(&package.0).unwrap(),
        CompilerOptions::default(),
    )
    .unwrap_err();
    let (source, diagnostic) = failure.located_diagnostics().next().unwrap();
    assert_eq!(diagnostic.code, "S2051");
    assert!(source.path().ends_with("tests/unit/case.trn"));
}

#[test]
fn test_manifest_roots_are_bounded_and_profiled() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        concat!(
            "package = \"configured-native-tests\"\n",
            "prelude = false\n",
            "[namespaces]\napp = \"src\"\n",
            "[testing]\nunit = \"spec/unit\"\n",
            "[testing.profile]\nname = \"test\"\ncapabilities = []\npanic = \"abort\"\n",
        ),
    );
    package.write("src/library.trn", "namespace app\nconstant value = 1\n");
    package.write(
        "spec/unit/case.trn",
        "namespace app\nfunction test-configured;\n",
    );

    let loaded = TestPackage::load(&package.0).unwrap();
    assert_eq!(loaded.configuration.profile.name, "test");
    assert!(
        loaded
            .configuration
            .profile
            .capabilities
            .as_ref()
            .unwrap()
            .is_empty()
    );
    assert_eq!(loaded.configuration.profile.panic, PanicProfile::Abort);
    assert_eq!(
        loaded.tier_packages.keys().copied().collect::<Vec<_>>(),
        [TestTier::Unit]
    );
}

#[test]
fn invalid_test_manifest_settings_are_rejected() {
    let package = TempPackage::new();
    let prefix = "package = \"outer\"\n[namespaces]\nouter = \"src\"\n[testing]\n";
    for (setting, message) in [
        ("suite = \"../x/package.toml\"", "bounded relative path"),
        ("suite = \"package.toml\"", "bounded relative path"),
        (
            "suite = \"suite/package.toml\"\nunit = \"spec\"",
            "cannot be combined",
        ),
        ("timeout-ms = 0", "positive integer"),
        ("timeout-ms = -5", "positive integer"),
        ("compiler = \"yes\"", "must be a boolean"),
        ("compiler = 1", "must be a boolean"),
    ] {
        package.write("package.toml", &format!("{prefix}{setting}\n"));
        let errors = Package::load(&package.0).unwrap_err();
        assert_eq!(errors[0].diagnostic.code, "S2050", "{setting}");
        assert!(errors[0].diagnostic.message.contains(message), "{errors:?}");
    }
}

#[test]
fn test_suite_resolution_is_contained_and_test_only() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        concat!(
            "package = \"outer\"\n[namespaces]\nouter = \"src\"\n",
            "[testing]\nsuite = \"suite/package.toml\"\n",
        ),
    );
    package.write("src/main.trn", "namespace outer\nfunction main;\n");
    let rejected = |message: &str| {
        let errors = TestPackage::load(&package.0).unwrap_err();
        assert_eq!(errors[0].diagnostic.code, "S2050");
        assert!(errors[0].diagnostic.message.contains(message), "{errors:?}");
    };
    Package::load(&package.0).unwrap();
    rejected("cannot resolve testing suite manifest");

    #[cfg(unix)]
    {
        let external = TempPackage::new();
        external.write(
            "package.toml",
            "package = \"external\"\n[namespaces]\nexternal = \"src\"\n",
        );
        std::os::unix::fs::symlink(&external.0, package.0.join("suite")).unwrap();
        rejected("must be a manifest in a subdirectory");
        fs::remove_file(package.0.join("suite")).unwrap();
    }

    package.write(
        "suite/package.toml",
        concat!(
            "package = \"suite\"\n[namespaces]\nsuite = \"src\"\n",
            "[testing]\nsuite = \"another/package.toml\"\n",
        ),
    );
    rejected("cannot select another suite");
}

#[test]
fn outer_suite_manifest_validation_precedes_source_and_dependency_loading() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"suite-outer\"\n[namespaces]\napp = \"missing-source\"\n[terrane-dependencies.acme.missing]\npath = \"missing-dependency\"\n[testing]\nsuite = \"suite/package.toml\"\n",
    );
    package.write(
        "suite/package.toml",
        "package = \"suite-inner\"\n[namespaces]\napp = \"src\"\n",
    );
    package.write("suite/src/main.trn", "namespace app\nfunction main;\n");
    let loaded = TestPackage::load(&package.0).unwrap();
    assert_eq!(loaded.package.identity, "suite-inner");
}

#[test]
fn integration_tests_cannot_import_private_package_bindings() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"private-integration-tests\"\nprelude = false\n[namespaces]\napp = \"src\"\n",
    );
    package.write(
        "src/library.trn",
        "namespace app\nprivate constant secret int = 42\n",
    );
    package.write(
        "tests/integration/private.trn",
        "namespace app-tests\nfrom /app import secret\nfunction test-private;\n    secret\n",
    );

    let failure = compile_test_package(
        &TestPackage::load(&package.0).unwrap(),
        CompilerOptions::default(),
    )
    .unwrap_err();
    let (source, diagnostic) = failure.located_diagnostics().next().unwrap();
    assert_eq!(diagnostic.code, "S2010");
    assert!(source.path().ends_with("tests/integration/private.trn"));
}

#[test]
fn duplicate_test_identities_use_a_test_specific_diagnostic() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"duplicate-native-tests\"\nprelude = false\n[namespaces]\napp = \"src\"\n",
    );
    package.write("src/library.trn", "namespace app\nconstant value int = 1\n");
    package.write(
        "tests/unit/first.trn",
        "namespace app\nfunction test-same;\n",
    );
    package.write(
        "tests/unit/second.trn",
        "namespace app\nfunction test-same;\n",
    );

    let failure = compile_test_package(
        &TestPackage::load(&package.0).unwrap(),
        CompilerOptions::default(),
    )
    .unwrap_err();
    let (source, diagnostic) = failure.located_diagnostics().next().unwrap();
    assert_eq!(diagnostic.code, "S2052");
    assert!(diagnostic.message.contains("duplicate test identity"));
    assert!(source.path().ends_with("tests/unit/second.trn"));
}

#[test]
fn duplicate_test_identity_reports_previous_location_across_tiers() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"duplicate-test-tiers\"\nprelude = false\n[namespaces]\napp = \"src\"\n",
    );
    package.write("src/library.trn", "namespace app\nconstant value int = 1\n");
    let first_path = "tests/unit/first.trn";
    let duplicate_path = "tests/integration/duplicate.trn";
    package.write(
        first_path,
        "namespace app-tests\n\nfunction test-other;\nfunction test-same;\n",
    );
    package.write(duplicate_path, "namespace app-tests\nfunction test-same;\n");

    let test_package = TestPackage::load(&package.0).unwrap();
    let expected = format!(
        "{}:2:1: error[S2052]: duplicate test identity `/app-tests::test-same`\n  help: the first test with this identity starts at {}:4:1\n",
        test_package.package.root.join(duplicate_path).display(),
        test_package.package.root.join(first_path).display(),
    );
    let options = CompilerOptions::default();
    for failure in [
        discover_test_package(&test_package, options).unwrap_err(),
        compile_test_package(&test_package, options).unwrap_err(),
    ] {
        let (source, diagnostic) = failure.located_diagnostics().next().unwrap();
        assert_eq!(diagnostic.render(source), expected);
    }
}

#[test]
fn production_sources_cannot_import_test_only_namespaces() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"test-boundary\"\nprelude = false\n[namespaces]\napp = \"src\"\n",
    );
    package.write(
        "src/main.trn",
        "namespace app\nfrom /test-helpers import helper\nfunction main;\n  helper\n",
    );
    package.write(
        "tests/unit/helper.trn",
        "namespace test-helpers\nconstant helper = 1\nfunction test-helper;\n",
    );

    let failure = compile_test_package(
        &TestPackage::load(&package.0).unwrap(),
        CompilerOptions::default(),
    )
    .unwrap_err();
    assert_eq!(failure[0].code, "S2055");
    assert!(
        failure[0]
            .message
            .contains("production source cannot import test-only namespace")
    );
}

#[test]
fn integration_tests_cannot_join_production_namespaces() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"integration-boundary\"\nprelude = false\n[namespaces]\napp = \"src\"\n",
    );
    package.write(
        "src/library.trn",
        "namespace app\npublic constant value = 1\n",
    );
    package.write(
        "tests/integration/private.trn",
        "namespace app\nfunction test-private;\n  value\n",
    );

    let failure = compile_test_package(
        &TestPackage::load(&package.0).unwrap(),
        CompilerOptions::default(),
    )
    .unwrap_err();
    assert_eq!(failure[0].code, "S2054");
}

#[test]
fn testing_process_fixtures_require_process_capability() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"testing-capabilities\"\nprelude = false\n[profile]\nname = \"confined\"\ncapabilities = []\n[namespaces]\napp = \"src\"\n",
    );
    package.write(
        "src/library.trn",
        "namespace app\npublic constant value = 1\n",
    );
    package.write(
        "tests/unit/case.trn",
        "namespace app\nfrom /core/testing/process import process-fixture\nfunction test-process;\n  fixture = instance process-fixture; ''\n",
    );

    let failure = compile_test_package(
        &TestPackage::load(&package.0).unwrap(),
        CompilerOptions::default(),
    )
    .unwrap_err();
    assert_eq!(failure[0].code, "S2032");
    assert!(failure[0].message.contains("process"));
}

#[test]
fn production_compilation_rejects_test_only_namespaces() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"production-testing-import\"\nprelude = false\n[namespaces]\napp = \"src\"\n",
    );
    package.write(
        "src/main.trn",
        "namespace app\nfrom /core/testing import assert\nfunction main;\n  assert; true\n",
    );

    let failure = compile_package(&Package::load(&package.0).unwrap()).unwrap_err();
    assert_eq!(failure[0].code, "S2053");
}

#[test]
fn authored_and_generated_sources_have_distinct_ids() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"source-identities\"\n[namespaces]\napp = \"src\"\n[rust-modules]\nadapters = \"rust/adapters.rs\"\n",
    );
    package.write(
        "src/main.trn",
        "namespace app\nfunction main;\n  answer int = rust\n    crate::adapters::answer()\n  print; answer\n",
    );
    package.write(
        "rust/adapters.rs",
        "pub fn answer() -> terrane_int_support::Int {\n    terrane_int_support::Int::from(42)\n}\n",
    );

    let compilation = compile_package(&Package::load(&package.0).unwrap()).unwrap();
    let source_ids = compilation
        .sources
        .iter()
        .map(terrane_compiler::SourceFile::id)
        .collect::<std::collections::BTreeSet<_>>();

    assert_eq!(source_ids.len(), compilation.sources.len());
}

#[test]
fn local_terrane_library_lowers_with_the_application() {
    let workspace = TempPackage::new();
    workspace.write(
        "library/package.toml",
        "package = \"acme/lib\"\nartifact = \"library\"\nprelude = false\n[namespaces]\n\"acme/lib\" = \"src\"\n",
    );
    workspace.write(
        "library/src/library.trn",
        "namespace acme/lib\nconstant answer = 42\n",
    );
    workspace.write(
        "app/package.toml",
        "package = \"example.app\"\nprelude = false\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.lib]\npath = \"../library\"\n",
    );
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfrom /acme/lib import answer\nfunction main;\n  answer\n",
    );

    let package = Package::load(workspace.0.join("app")).unwrap();
    assert_eq!(package.units.len(), 2);
    assert_eq!(package.library_source_ids.len(), 1);
    let compilation = compile_package(&package).unwrap();
    assert!(compilation.rust.contains("// Namespace: acme/lib"));
}

#[test]
fn library_packages_allow_no_main_and_reject_main() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"acme/lib\"\nartifact = \"library\"\nprelude = false\n[namespaces]\n\"acme/lib\" = \"src\"\n",
    );
    package.write(
        "src/library.trn",
        "namespace acme/lib\nconstant answer = 42\n",
    );
    compile_package(&Package::load(&package.0).unwrap()).unwrap();

    package.write(
        "src/library.trn",
        "namespace acme/lib\nfunction main;\n  none\n",
    );
    let failure = compile_package(&Package::load(&package.0).unwrap()).unwrap_err();
    assert_eq!(failure[0].code, "S2017");
}

#[test]
fn library_rust_dependencies_and_modules_merge_into_the_application() {
    let workspace = TempPackage::new();
    workspace.write(
        "library/package.toml",
        "package = \"acme/lib\"\nartifact = \"library\"\n[namespaces]\n\"acme/lib\" = \"src\"\n[rust-dependencies.codec]\npackage = \"base64\"\nversion = \"=0.22.1\"\n[rust-modules]\ncodec_adapter = \"rust/codec.rs\"\n",
    );
    workspace.write(
        "library/src/library.trn",
        "namespace acme/lib\nconstant answer = 42\n",
    );
    workspace.write("library/rust/codec.rs", "pub fn marker() {}\n");
    workspace.write(
        "app/package.toml",
        "package = \"example.app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.lib]\npath = \"../library\"\n",
    );
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfunction main;\n  none\n",
    );

    let package = Package::load(workspace.0.join("app")).unwrap();
    assert_eq!(package.rust_dependencies[0].name, "codec");
    assert_eq!(package.authored_rust_modules[0].name, "codec_adapter");
    assert!(
        package.authored_rust_modules[0]
            .relative_path
            .starts_with("dependencies/acme/lib")
    );
}

#[test]
fn local_library_hash_is_verified() {
    let workspace = TempPackage::new();
    workspace.write(
        "library/package.toml",
        "package = \"acme/lib\"\nartifact = \"library\"\n[namespaces]\n\"acme/lib\" = \"src\"\n",
    );
    workspace.write(
        "library/src/library.trn",
        "namespace acme/lib\nconstant answer = 42\n",
    );
    workspace.write(
        "app/package.toml",
        "package = \"example.app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.lib]\npath = \"../library\"\nhash = \"sha256:0000000000000000000000000000000000000000000000000000000000000000\"\n",
    );
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfunction main;\n  none\n",
    );

    let errors = Package::load(workspace.0.join("app")).unwrap_err();
    assert!(
        errors[0]
            .diagnostic
            .message
            .contains("source hash mismatch")
    );
}

fn package_cache_source(hash: &str) -> std::path::PathBuf {
    shared_cache::directory(
        Kind::Packages,
        hash.strip_prefix("sha256:").unwrap().as_bytes(),
    )
    .unwrap()
    .join("source")
}

#[test]
fn tagged_git_library_is_cached_and_loaded_by_hash() {
    if private_cache::run() {
        return;
    }
    let workspace = TempPackage::new();
    workspace.write(
        "repository/package.toml",
        "package = \"acme/lib\"\nartifact = \"library\"\n[namespaces]\n\"acme/lib\" = \"src\"\n",
    );
    workspace.write(
        "repository/src/library.trn",
        "namespace acme/lib\nconstant answer = 42\n",
    );
    workspace.write("repository/src/.trn/generated.trn", "unverified metadata");
    let repository = workspace.0.join("repository");
    for args in [
        vec!["init"],
        vec!["config", "user.email", "terrane@example.invalid"],
        vec!["config", "user.name", "Terrane Test"],
        vec!["add", "--force", "."],
        vec!["commit", "-m", "library"],
        vec!["tag", "v1.0.0"],
    ] {
        let status = std::process::Command::new("git")
            .args(args)
            .current_dir(&repository)
            .status()
            .unwrap();
        assert!(status.success());
    }
    let hash = source_tree_hash(&repository).unwrap();
    let manifest = |hash: &str| {
        format!(
            "package = \"example.app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.lib]\ngit = {:?}\ntag = \"v1.0.0\"\nhash = \"{hash}\"\n",
            repository.to_string_lossy()
        )
    };
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfunction main;\n  none\n",
    );
    let bogus = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    workspace.write("app/package.toml", &manifest(bogus));
    assert!(Package::load(workspace.0.join("app")).is_err());
    assert!(!package_cache_source(bogus).exists());
    workspace.write("app/package.toml", &manifest(&hash));

    let package = Package::load(workspace.0.join("app")).unwrap();
    assert_eq!(package.units.len(), 2);
    let cached = package_cache_source(&hash);
    assert_eq!(package.dependency_roots["acme/lib"], cached);
    assert!(!cached.join(".git").exists());
    assert!(!cached.join("src/.trn").exists());
    assert!(!workspace.0.join("app/.trn/packages").exists());

    // The failed digest has an idle slot. A live graph for another digest
    // must not pin it, and the current tree must remain usable offline.
    let idle = package_cache_source(bogus);
    assert!(idle.parent().unwrap().is_dir());
    let report = shared_cache::maintain(shared_cache::Maintenance::Clean).unwrap();
    assert_eq!(report.busy, 1);
    assert!(!idle.parent().unwrap().exists());
    assert!(cached.is_dir());

    fs::remove_dir_all(&repository).unwrap();
    workspace.write("other/package.toml", &manifest(&hash));
    workspace.write(
        "other/src/main.trn",
        "namespace app\nfunction main;\n  none\n",
    );
    let other = Package::load(workspace.0.join("other")).unwrap();
    assert_eq!(other.dependency_roots["acme/lib"], cached);
    drop(package);
    assert_eq!(
        shared_cache::maintain(shared_cache::Maintenance::Clean)
            .unwrap()
            .busy,
        1
    );
    drop(other);
    shared_cache::maintain(shared_cache::Maintenance::Clean).unwrap();
    assert!(!cached.exists());
}

#[test]
fn composed_library_keeps_its_own_prelude_setting() {
    let workspace = TempPackage::new();
    workspace.write(
        "library/package.toml",
        "package = \"acme/lib\"\nartifact = \"library\"\nprelude = true\n[namespaces]\n\"acme/lib\" = \"src\"\n",
    );
    workspace.write(
        "library/src/library.trn",
        "namespace acme/lib\nfunction announce;\n  print; >hello\n",
    );
    workspace.write(
        "app/package.toml",
        "package = \"example.app\"\nprelude = false\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.lib]\npath = \"../library\"\n",
    );
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfunction main;\n  none\n",
    );

    let package = Package::load(workspace.0.join("app")).unwrap();
    assert!(
        package
            .units
            .iter()
            .any(|unit| { package.library_source_ids.contains(&unit.source.id()) && unit.prelude })
    );
    compile_package(&package).unwrap();
}

#[test]
fn application_and_library_preludes_are_independent() {
    for (application_prelude, library_prelude) in
        [(false, false), (false, true), (true, false), (true, true)]
    {
        let workspace = TempPackage::new();
        workspace.write(
            "library/package.toml",
            &format!(
                "package = \"acme/lib\"\nartifact = \"library\"\nprelude = {library_prelude}\n[namespaces]\n\"acme/lib\" = \"src\"\n"
            ),
        );
        workspace.write(
            "library/src/library.trn",
            "namespace acme/lib\nfunction announce;\n  print; >library\n",
        );
        workspace.write(
            "app/package.toml",
            &format!(
                "package = \"example.app\"\nprelude = {application_prelude}\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.lib]\npath = \"../library\"\n"
            ),
        );
        workspace.write(
            "app/src/main.trn",
            "namespace app\nfunction main;\n  print; >application\n",
        );

        let package = Package::load(workspace.0.join("app")).unwrap();
        assert_eq!(
            compile_package(&package).is_ok(),
            application_prelude && library_prelude,
            "application prelude {application_prelude}, library prelude {library_prelude}"
        );
    }
}

#[test]
fn global_store_warnings_follow_exits_and_calls_before_replacement() {
    let workspace = TempPackage::new();
    workspace.write(
        "src/writes.trn",
        concat!(
            "namespace acme/lib\n",
            "global early int = 0\n",
            "global stopped int = 0\n",
            "global during int = 0\n",
            "global rhs int = 0\n",
            "global counted int = 0\n",
            "global overwritten int = 0\n",
            "global after-loop int = 0\n",
            "public function early-return; flag bool\n",
            "  global early = 1\n",
            "  if flag\n",
            "    return\n",
            "  global early = 2\n",
            "public function early-break; flag bool\n",
            "  while true\n",
            "    global stopped = 1\n",
            "    if flag\n",
            "      break\n",
            "    global stopped = 2\n",
            "    break\n",
            "public function observe int; callback function to int\n",
            "  global during = 1\n",
            "  seen = callback;\n",
            "  global during = 2\n",
            "  return seen\n",
            "public function replace-from; callback function to int\n",
            "  global rhs = 1\n",
            "  global rhs = callback;\n",
            "public function increment; flag bool\n",
            "  global counted = 1\n",
            "  counted++\n",
            "  if flag\n",
            "    return\n",
            "  global counted = 3\n",
            "public function replace;\n",
            "  global overwritten = 1\n",
            "  global overwritten = 2\n",
            "  while true\n",
            "    global after-loop = 1\n",
            "    break\n",
            "  global after-loop = 2\n",
        ),
    );
    for artifact in ["library", "executable"] {
        workspace.write(
            "package.toml",
            &format!(
                "package = \"acme/lib\"\nartifact = \"{artifact}\"\nprelude = false\n[namespaces]\n\"acme/lib\" = \"src\"\n"
            ),
        );
        if artifact == "executable" {
            // The library has no internal reader. In the application a different
            // function (in an earlier file) can observe the same stores.
            workspace.write(
                "src/main.trn",
                concat!(
                    "namespace acme/lib\n",
                    "function current int;\n",
                    "  return early + stopped + during + rhs + counted + overwritten + after-loop\n",
                    "function main;\n",
                    "  early-return; true\n",
                    "  early-break; true\n",
                    "  observe; current\n",
                    "  replace-from; current\n",
                    "  increment; true\n",
                    "  replace;\n",
                    "  current;\n",
                ),
            );
        }
        let compilation = compile_package(&Package::load(&workspace.0).unwrap()).unwrap();
        let diagnostics: Vec<_> = compilation
            .warnings
            .iter()
            .map(|warning| (warning.code.as_ref(), warning.message.as_str()))
            .collect();
        assert_eq!(
            diagnostics,
            [
                (
                    "W4002",
                    "initial value assigned to `overwritten` is never read"
                ),
                (
                    "W4002",
                    "initial value assigned to `after-loop` is never read"
                ),
            ],
            "{artifact}"
        );
    }
}

#[test]
fn library_warnings_do_not_leak_into_consumers_or_flag_exports() {
    fn diagnostics(warnings: &[terrane_compiler::Diagnostic]) -> Vec<(&str, &str)> {
        warnings
            .iter()
            .map(|warning| (warning.code.as_ref(), warning.message.as_str()))
            .collect()
    }

    let workspace = TempPackage::new();
    workspace.write(
        "library/package.toml",
        "package = \"acme/lib\"\nartifact = \"library\"\nprelude = false\n[namespaces]\n\"acme/lib\" = \"src\"\n",
    );
    workspace.write(
        "library/src/library.trn",
        concat!(
            "namespace acme/lib\n",
            "public constant version = 'v1'\n",
            "global generation int = 1\n",
            "global ticks int = 1\n",
            "global overwritten int = 0\n",
            "private global internal int\n",
            "private global private-ticks int = 1\n",
            "private constant secret = 7\n",
            "public function bump;\n",
            "  global generation = 2\n",
            "  global internal = 2\n",
            "  ticks++\n",
            "  private-ticks++\n",
            "  early-ticks++\n",
            "global early-ticks int = 1\n",
            "public function reset; enabled bool\n",
            "  if enabled\n",
            "    global generation = 0\n",
            "  global overwritten = 4\n",
            "  global overwritten = 5\n",
            "  local-count int = 1\n",
            "  local-count++\n",
        ),
    );
    let library = Package::load(workspace.0.join("library")).unwrap();
    let standalone = compile_package_with_options(
        &library,
        CompilerOptions {
            lint_unused_functions: true,
            ..CompilerOptions::default()
        },
    )
    .unwrap();
    let production = [
        ("W4001", "binding `secret` is never read"),
        ("W4001", "binding `internal` is never read"),
        ("W4002", "value assigned to `private-ticks` is never read"),
        (
            "W4002",
            "initial value assigned to `overwritten` is never read",
        ),
        ("W4002", "value assigned to `local-count` is never read"),
    ];
    assert_eq!(diagnostics(&standalone.warnings), production);

    workspace.write(
        "library/tests/unit/case.trn",
        concat!(
            "namespace acme/lib\n",
            "constant test-only = 1\n",
            "global test-count int = 1\n",
            "function test-library;\n",
            "  global generation = 3\n",
            "  test-count++\n",
            "  unused-local = 2\n",
        ),
    );
    let tests = TestPackage::load(workspace.0.join("library")).unwrap();
    let mut discovered = discover_test_package(&tests, CompilerOptions::default()).unwrap();
    let tier = discovered.pop().unwrap();
    let mut expected = production.to_vec();
    expected.extend([
        ("W4001", "binding `test-only` is never read"),
        ("W4002", "value assigned to `test-count` is never read"),
        ("W4001", "binding `unused-local` is never read"),
    ]);
    assert_eq!(diagnostics(&tier.warnings), expected);
    let compiled = compile_discovered_test_tier(tier, CompilerOptions::default()).unwrap();
    assert_eq!(diagnostics(&compiled.compilation.warnings), expected);

    workspace.write(
        "app/package.toml",
        "package = \"example.app\"\nprelude = false\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.lib]\npath = \"../library\"\n",
    );
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfrom /acme/lib import bump\nfunction main;\n  bump;\n  generation\n  ticks\n",
    );
    let consumer = Package::load(workspace.0.join("app")).unwrap();
    let compilation = compile_package(&consumer).unwrap();
    assert!(compilation.warnings.iter().all(|warning| {
        warning
            .primary
            .is_none_or(|span| !consumer.library_source_ids.contains(&span.file))
    }));
}

#[test]
fn dependency_path_reuse_still_checks_the_requested_identity() {
    let workspace = TempPackage::new();
    workspace.write(
        "library/package.toml",
        "package = \"acme/lib\"\nartifact = \"library\"\nprelude = false\n[namespaces]\n\"acme/lib\" = \"src\"\n",
    );
    workspace.write(
        "library/src/library.trn",
        "namespace acme/lib\nconstant answer = 42\n",
    );
    workspace.write(
        "app/package.toml",
        "package = \"example/app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.lib]\npath = \"../library\"\n[terrane-dependencies.acme.other]\npath = \"../library\"\n",
    );
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfunction main;\n  none\n",
    );

    let error = Package::load(workspace.0.join("app"))
        .unwrap_err()
        .remove(0);
    let span = error.diagnostic.primary.unwrap();
    assert_eq!(
        &error.source.text()[span.start..span.end],
        "[terrane-dependencies.acme.other]"
    );
}

#[test]
fn transitive_diamond_rejects_distinct_roots_with_same_identity() {
    let workspace = TempPackage::new();
    let library = |name: &str, dependency: &str| {
        format!(
            "package = \"{name}\"\nartifact = \"library\"\nprelude = false\n[namespaces]\n\"{name}\" = \"src\"\n{dependency}"
        )
    };
    workspace.write(
        "app/package.toml",
        "package = \"example/app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.left]\npath = \"../left\"\n[terrane-dependencies.acme.right]\npath = \"../right\"\n",
    );
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfunction main;\n  none\n",
    );
    workspace.write(
        "left/package.toml",
        &library(
            "acme/left",
            "[terrane-dependencies.acme.lib]\npath = \"../left-lib\"\n",
        ),
    );
    workspace.write(
        "left/src/lib.trn",
        "namespace acme/left\nconstant left = 1\n",
    );
    workspace.write(
        "right/package.toml",
        &library(
            "acme/right",
            "[terrane-dependencies.acme.lib]\npath = \"../right-lib\"\n",
        ),
    );
    workspace.write(
        "right/src/lib.trn",
        "namespace acme/right\nconstant right = 1\n",
    );
    for (root, marker) in [("left-lib", "left"), ("right-lib", "right")] {
        workspace.write(&format!("{root}/package.toml"), &library("acme/lib", ""));
        workspace.write(
            &format!("{root}/src/lib.trn"),
            &format!("namespace acme/lib\nconstant source-{marker} = 1\n"),
        );
    }
    let error = Package::load(workspace.0.join("app"))
        .unwrap_err()
        .remove(0);
    assert!(
        error
            .diagnostic
            .message
            .contains("library identity `acme/lib`"),
        "{}",
        error.diagnostic.message
    );
    assert!(
        error.diagnostic.message.contains("already loaded from"),
        "{}",
        error.diagnostic.message
    );
}

#[test]
fn empty_dependency_owner_tables_are_rejected() {
    for manifest_header in [
        "[terrane-dependencies.acme]\n",
        "[terrane-dependencies.\"acme\"]\n",
    ] {
        let package = TempPackage::new();
        package.write(
            "package.toml",
            &format!("package = \"example/app\"\n[namespaces]\napp = \"src\"\n{manifest_header}"),
        );
        package.write("src/main.trn", "namespace app\nfunction main;\n  none\n");
        let error = Package::load(&package.0).unwrap_err().remove(0);
        let span = error.diagnostic.primary.unwrap();
        assert!(
            error.source.text()[span.start..span.end].contains("acme"),
            "span should identify the empty owner table"
        );
    }
}

#[test]
fn canonical_dependency_identity_parts_validate_components() {
    let identity = String::from("streaky/http-server");
    let (owner, package) = dependency_identity_parts(&identity).unwrap();
    assert_eq!((owner, package), ("streaky", "http-server"));
    for invalid in [
        "",
        "flat",
        "/package",
        "owner/",
        "owner/a/b",
        "Owner/package",
        "owner/bad_name",
    ] {
        assert!(
            dependency_identity_parts(invalid).is_none(),
            "accepted {invalid:?}"
        );
    }
}

#[test]
fn dotted_and_quoted_dependency_keys_normalize_to_verified_identity() {
    let workspace = TempPackage::new();
    workspace.write(
        "library/package.toml",
        "package = \"streaky/http-server\"\nartifact = \"library\"\n[namespaces]\n\"streaky/http-server\" = \"src\"\n",
    );
    workspace.write(
        "library/src/library.trn",
        "namespace streaky/http-server\nconstant answer = 42\n",
    );
    workspace.write(
        "app/package.toml",
        "package = \"example/app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.streaky.http-server]\npath = \"../library\"\n",
    );
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfunction main;\n  none\n",
    );
    let package = Package::load(workspace.0.join("app")).unwrap();
    assert_eq!(package.terrane_dependencies[0].name, "streaky/http-server");

    workspace.write(
        "app/package.toml",
        "package = \"example/app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.\"streaky/http-server\"]\npath = \"../library\"\n",
    );
    let package = Package::load(workspace.0.join("app")).unwrap();
    assert_eq!(package.terrane_dependencies[0].name, "streaky/http-server");
}

#[test]
fn ownerless_and_invalid_dependency_nesting_are_manifest_errors() {
    for dependency_table in [
        "[terrane-dependencies.http-server]\npath = \"../library\"\n",
        "[terrane-dependencies.streaky]\npath = \"../library\"\n",
        "[terrane-dependencies.\"streaky/http-server.extra\"]\npath = \"../library\"\n",
        "[terrane-dependencies.streaky.http-server.extra]\npath = \"../library\"\n",
    ] {
        let manifest =
            format!("package = \"example/app\"\n[namespaces]\napp = \"src\"\n{dependency_table}");
        let temp = TempPackage::new();
        temp.write("package.toml", &manifest);
        temp.write("src/main.trn", "namespace app\nfunction main;\n  none\n");
        assert!(
            Package::load(&temp.0).is_err(),
            "accepted {dependency_table}"
        );
    }
}

#[test]
fn normalized_duplicate_dependency_identity_is_rejected() {
    let workspace = TempPackage::new();
    workspace.write(
        "package.toml",
        "package = \"example/app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.streaky.http-server]\npath = \"one\"\n[terrane-dependencies.\"streaky/http-server\"]\npath = \"two\"\n",
    );
    workspace.write("src/main.trn", "namespace app\nfunction main;\n  none\n");
    let error = Package::load(&workspace.0).unwrap_err().remove(0);
    let span = error.diagnostic.primary.unwrap();
    assert_eq!(
        &error.source.text()[span.start..span.end],
        "streaky/http-server"
    );
}

#[test]
fn canonical_dependency_components_can_match_locator_field_names() {
    let workspace = TempPackage::new();
    workspace.write(
        "library/package.toml",
        "package = \"path/git\"\nartifact = \"library\"\n[namespaces]\n\"path/git\" = \"src\"\n",
    );
    workspace.write(
        "library/src/library.trn",
        "namespace path/git\nconstant answer int = 42\n",
    );
    workspace.write(
        "app/package.toml",
        "package = \"example/app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.path.git]\npath = \"../library\"\n",
    );
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfunction main;\n  none\n",
    );
    let package = Package::load(workspace.0.join("app")).unwrap();
    assert_eq!(package.terrane_dependencies[0].name, "path/git");
}

#[test]
fn dependency_errors_highlight_the_dependency_header() {
    let workspace = TempPackage::new();
    workspace.write(
        "package.toml",
        "package = \"acme/app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.lib]\npath = \"missing\"\n",
    );
    workspace.write("src/main.trn", "namespace app\nfunction main;\n  none\n");

    let error = Package::load(&workspace.0).unwrap_err().remove(0);
    let span = error.diagnostic.primary.unwrap();
    assert_eq!(
        &error.source.text()[span.start..span.end],
        "[terrane-dependencies.acme.lib]"
    );
}

#[test]
fn source_tree_hash_includes_non_package_files() {
    let package = TempPackage::new();
    package.write(
        "package.toml",
        "package = \"hash-test\"\n[namespaces]\napp = \"src\"\n",
    );
    package.write("src/main.trn", "namespace app\nfunction main;\n  none\n");
    let before = source_tree_hash(&package.0).unwrap();
    package.write("README.md", "local notes\n");
    let after = source_tree_hash(&package.0).unwrap();
    assert_ne!(before, after);
}

#[test]
fn dependency_cycles_report_the_complete_identity_chain() {
    let workspace = TempPackage::new();
    workspace.write(
        "app/package.toml",
        "package = \"example/app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.example.b]\npath = \"../b\"\n",
    );
    workspace.write(
        "app/src/main.trn",
        "namespace app\nfunction main;\n  none\n",
    );
    workspace.write(
        "b/package.toml",
        "package = \"example/b\"\nartifact = \"library\"\n[namespaces]\n\"example/b\" = \"src\"\n[terrane-dependencies.example.c]\npath = \"../c\"\n",
    );
    workspace.write("b/src/library.trn", "namespace example/b\nconstant b = 1\n");
    workspace.write(
        "c/package.toml",
        "package = \"example/c\"\nartifact = \"library\"\n[namespaces]\n\"example/c\" = \"src\"\n[terrane-dependencies.example.app]\npath = \"../app\"\n",
    );
    workspace.write("c/src/library.trn", "namespace example/c\nconstant c = 1\n");

    let errors = Package::load(workspace.0.join("app")).unwrap_err();
    assert!(
        errors[0]
            .diagnostic
            .message
            .contains("example/app -> example/b -> example/c -> example/app")
    );
}
#[test]
fn archive_dependency_requires_hash_and_rejects_tag_or_ambiguous_sources() {
    let directory = TempPackage::new();
    directory.write(
        "package.toml",
        "package = \"example/app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.lib]\narchive = \"http://127.0.0.1:1/lib.zip\"\n",
    );
    directory.write("src/main.trn", "namespace app\nfunction main;\n  none\n");
    assert!(Package::load(&directory.0).is_err());

    for declaration in [
        "archive = \"http://127.0.0.1:1/lib.zip\"\nhash = \"sha256:0000000000000000000000000000000000000000000000000000000000000000\"\ntag = \"v1\"",
        "archive = \"http://127.0.0.1:1/lib.zip\"\npath = \"../library\"\nhash = \"sha256:0000000000000000000000000000000000000000000000000000000000000000\"",
    ] {
        directory.write(
            "package.toml",
            &format!(
                "package = \"example/app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.acme.lib]\n{declaration}\n"
            ),
        );
        assert!(
            Package::load(&directory.0).is_err(),
            "accepted {declaration}"
        );
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "Exercises ZIP/tar cache fetch, mismatches, corruption, and offline reuse in one isolated server."
)]
#[test]
fn zip_and_tar_gz_archive_dependencies_verify_hash_identity_and_cache_offline() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    if private_cache::run() {
        return;
    }
    let workspace = TempPackage::new();
    let library_root = workspace.0.join("library");
    fs::create_dir_all(library_root.join("src")).unwrap();
    fs::write(
        library_root.join("package.toml"),
        "package = \"acme/lib\"\nartifact = \"library\"\nprelude = false\n[namespaces]\n\"acme/lib\" = \"src\"\n",
    )
    .unwrap();
    fs::write(
        library_root.join("src/library.trn"),
        "namespace acme/lib\nconstant answer = 42\n",
    )
    .unwrap();
    let expected_hash = source_tree_hash(&library_root).unwrap();

    let zip = {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        writer.start_file("release/package.toml", options).unwrap();
        writer
            .write_all(&fs::read(library_root.join("package.toml")).unwrap())
            .unwrap();
        writer
            .start_file("release/src/library.trn", options)
            .unwrap();
        writer
            .write_all(&fs::read(library_root.join("src/library.trn")).unwrap())
            .unwrap();
        writer.finish().unwrap().into_inner()
    };
    let tar_gz = {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        {
            let mut builder = tar::Builder::new(&mut encoder);
            builder
                .append_path_with_name(library_root.join("package.toml"), "package.toml")
                .unwrap();
            builder
                .append_path_with_name(library_root.join("src/library.trn"), "src/library.trn")
                .unwrap();
            builder.finish().unwrap();
        }
        encoder.finish().unwrap()
    };

    let requests = Arc::new(AtomicUsize::new(0));
    let stopped = Arc::new(AtomicBool::new(false));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let request_count = requests.clone();
    let stop_server = stopped.clone();
    let zip_response = zip.clone();
    let tar_response = tar_gz.clone();
    let server = std::thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        while !stop_server.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    request_count.fetch_add(1, Ordering::Relaxed);
                    let mut request = [0_u8; 2048];
                    let count = stream.read(&mut request).unwrap();
                    let request = String::from_utf8_lossy(&request[..count]);
                    let body = if request.starts_with("GET /lib.zip ") {
                        &zip_response
                    } else {
                        &tar_response
                    };
                    write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .unwrap();
                    stream.write_all(body).unwrap();
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Err(error) => panic!("HTTP test server failed: {error}"),
            }
        }
    });

    let base = format!("http://{address}");
    let archive_hash =
        terrane_compiler::archive_source_tree_hash(&format!("{base}/lib.tar.gz")).unwrap();
    assert_eq!(archive_hash, expected_hash);
    let archive_identity =
        terrane_compiler::archive_library_metadata(&format!("{base}/lib.zip")).unwrap();
    assert_eq!(
        archive_identity,
        ("acme/lib".to_owned(), expected_hash.clone())
    );

    let app = workspace.0.join("app");
    fs::create_dir_all(app.join("src")).unwrap();
    fs::write(
        app.join("src/main.trn"),
        "namespace app\nfunction main;\n  none\n",
    )
    .unwrap();
    let app_manifest = |url: &str, identity: &str, hash: &str| {
        format!(
            "package = \"example/app\"\n[namespaces]\napp = \"src\"\n[terrane-dependencies.{identity}]\narchive = \"{url}\"\nhash = \"{hash}\"\n"
        )
    };
    let zip_url = format!("{base}/lib.zip");
    let tar_url = format!("{base}/lib.tar.gz");
    fs::write(
        app.join("package.toml"),
        app_manifest(&zip_url, "acme.lib", &expected_hash),
    )
    .unwrap();
    let cache = package_cache_source(&expected_hash);
    {
        let slot = shared_cache::lock(
            Kind::Packages,
            expected_hash.strip_prefix("sha256:").unwrap().as_bytes(),
        )
        .unwrap();
        fs::write(slot.path().join("source"), "invalid cache destination").unwrap();
    }
    assert_eq!(Package::load(&app).unwrap().units.len(), 2);
    fs::remove_dir_all(&cache).unwrap();
    let requests_before_race = requests.load(Ordering::Relaxed);
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(3));
    let workers = (0..2)
        .map(|_| {
            let barrier = barrier.clone();
            let app = app.clone();
            std::thread::spawn(move || {
                barrier.wait();
                Package::load(app).unwrap()
            })
        })
        .collect::<Vec<_>>();
    barrier.wait();
    for worker in workers {
        assert_eq!(worker.join().unwrap().units.len(), 2);
    }
    assert_eq!(requests.load(Ordering::Relaxed), requests_before_race + 1);
    let composed = Package::load(&app).unwrap();
    assert!(composed.library_source_ids.iter().any(|id| {
        composed
            .units
            .iter()
            .any(|unit| unit.source.id() == *id && unit.source.text().contains("answer = 42"))
    }));
    assert_eq!(composed.dependency_roots["acme/lib"], cache);
    assert_eq!(source_tree_hash(&cache).unwrap(), expected_hash);

    fs::write(
        app.join("package.toml"),
        app_manifest(&zip_url, "acme.other", &expected_hash),
    )
    .unwrap();
    assert!(Package::load(&app).is_err());

    let invalid_hash = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    fs::write(
        app.join("package.toml"),
        app_manifest(&tar_url, "acme.lib", invalid_hash),
    )
    .unwrap();
    assert!(Package::load(&app).is_err());
    let failed_source = package_cache_source(invalid_hash);
    assert!(!failed_source.exists());
    assert!(
        !failed_source.parent().unwrap().join("stage").exists(),
        "hash mismatch must clean archive staging"
    );

    let tar_app = workspace.0.join("tar-app");
    fs::create_dir_all(tar_app.join("src")).unwrap();
    fs::write(
        tar_app.join("src/main.trn"),
        "namespace app\nfunction main;\n  none\n",
    )
    .unwrap();
    fs::write(
        tar_app.join("package.toml"),
        app_manifest(&tar_url, "acme.lib", &expected_hash),
    )
    .unwrap();
    let before_second_app = requests.load(Ordering::Relaxed);
    let second = Package::load(&tar_app).unwrap();
    assert_eq!(second.dependency_roots["acme/lib"], cache);
    assert_eq!(requests.load(Ordering::Relaxed), before_second_app);
    // A publisher must not remove a path in use by either graph, or wait
    // forever for the caller to release its own snapshot.
    fs::create_dir_all(cache.join("src/.trn")).unwrap();
    let error = Package::load(&tar_app).unwrap_err().remove(0);
    assert!(error.diagnostic.message.contains("still in use"));
    assert!(cache.join("src/.trn").exists());
    drop(second);
    drop(composed);

    // Even an otherwise correctly hashed tree cannot contain unchecked paths.
    fs::create_dir_all(cache.join("src/.trn")).unwrap();
    fs::write(cache.join("src/.trn/extra.trn"), "not authenticated").unwrap();
    Package::load(&tar_app).unwrap();
    assert!(!cache.join("src/.trn").exists());
    std::os::unix::fs::symlink(&library_root, cache.join("external")).unwrap();
    Package::load(&tar_app).unwrap();
    assert!(!cache.join("external").exists());
    assert_eq!(source_tree_hash(&library_root).unwrap(), expected_hash);

    fs::write(cache.join("src/library.trn"), "corrupted\n").unwrap();
    let requests_before_revalidation = requests.load(Ordering::Relaxed);
    assert!(
        Package::load(&tar_app).is_ok(),
        "corrupt cached archive must be re-fetched"
    );
    assert_eq!(source_tree_hash(&cache).unwrap(), expected_hash);
    assert!(requests.load(Ordering::Relaxed) > requests_before_revalidation);

    stopped.store(true, Ordering::Relaxed);
    server.join().unwrap();
    let request_count_after_shutdown = requests.load(Ordering::Relaxed);
    assert!(request_count_after_shutdown > 0);
    workspace.write(
        "offline/src/main.trn",
        "namespace app\nfunction main;\n  none\n",
    );
    workspace.write(
        "offline/package.toml",
        &app_manifest(&zip_url, "\"acme/lib\"", &expected_hash),
    );
    let offline = Package::load(workspace.0.join("offline")).unwrap();
    assert_eq!(offline.dependency_roots["acme/lib"], cache);
    assert_eq!(
        requests.load(Ordering::Relaxed),
        request_count_after_shutdown
    );
}
