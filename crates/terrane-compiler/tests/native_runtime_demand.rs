use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use terrane_compiler::{Package, analyze, compile_package, with_compilation_cache};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .join(format!(
                "native-runtime-demand-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join(".trn/dependencies/.cargo")).unwrap();
        for name in ["witness", "legacy"] {
            fs::create_dir_all(root.join(name).join("src")).unwrap();
        }
        fs::write(root.join("package.toml"), concat!(
            "package = \"runtime-demand\"\n[namespaces]\napp = \"src\"\n",
            "[rust-dependencies.multi-runtime-witness]\nversion = \"=0.1.0\"\neffects = [\"build\"]\n"
        )).unwrap();
        // The legacy crate witnesses a distinct owner; no legacy networking API is used.
        fs::write(
            root.join("legacy/Cargo.toml"),
            "[package]\nname = \"tokio\"\nversion = \"0.2.25\"\nedition = \"2021\"\n",
        )
        .unwrap();
        fs::write(root.join("legacy/src/lib.rs"), "pub struct Legacy;\n").unwrap();
        fs::write(root.join("witness/Cargo.toml"), concat!(
            "[package]\nname = \"multi-runtime-witness\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            "[dependencies]\ntokio = \"=1.47.1\"\nlegacy = { package = \"tokio\", version = \"=0.2.25\" }\n"
        )).unwrap();
        fs::write(
            root.join("witness/src/lib.rs"),
            "pub fn value() -> i64 { 42 }\n",
        )
        .unwrap();
        fs::write(root.join(".trn/dependencies/.cargo/config.toml"), format!(
            "[patch.crates-io]\nmulti-runtime-witness = {{ path = {} }}\ntokio = {{ path = {} }}\n",
            toml::Value::String(root.join("witness").to_string_lossy().into_owned()),
            toml::Value::String(root.join("legacy").to_string_lossy().into_owned())
        )).unwrap();
        Self(root)
    }

    fn package(&self, source: &str) -> Package {
        fs::write(self.0.join("src/main.trn"), source).unwrap();
        Package::load(&self.0).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn networking_allows_tokio_owners_native_transfer_rejects() {
    let fixture = Fixture::new();
    let package = fixture.package(concat!(
        "namespace app\nfrom /core/networking import listen-tcp\n",
        "async function main;\n    listener = await listen-tcp; '127.0.0.1:0'\n    listener.close;\n"
    ));
    let analyzed = analyze(&package).expect("ordinary networking must not demand native ownership");
    assert_eq!(analyzed.projection.bound_dependencies.len(), 0);
    let lock: toml::Value = toml::from_str(
        &fs::read_to_string(fixture.0.join(".trn/dependencies/Cargo.lock")).unwrap(),
    )
    .unwrap();
    let versions = lock["package"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|package| package["name"].as_str() == Some("tokio"))
        .map(|package| package["version"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(versions, ["0.2.25", "1.47.1"]);

    let package = fixture.package(concat!(
        "namespace app\nfrom /core/networking import listen-tcp\n",
        "async function main;\n    listener = await listen-tcp; '127.0.0.1:0'\n    native = listener.into-native;\n"
    ));
    let error = analyze(&package).expect_err("native transfer cannot choose an ambiguous owner");
    assert!(error.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "S2028"
            && diagnostic
                .message
                .contains("requires one resolved Tokio owner")
    }));
}

#[test]
fn late_runtime_owner_reaches_compilation_snapshot() {
    let fixture = Fixture::new();
    // This local Tokio stand-in is only resolved, not linked: it adds a known
    // path dependency exclusively when the native transport needs `net`.
    fs::create_dir_all(fixture.0.join("net-owner/src")).unwrap();
    for (path, content) in [
        (
            "witness/Cargo.toml",
            "[package]\nname = 'multi-runtime-witness'\nversion = '0.1.0'\nedition = '2021'\n\
             [dependencies]\ntokio = '=1.47.1'\n",
        ),
        (
            "legacy/Cargo.toml",
            "[package]\nname = 'tokio'\nversion = '1.47.1'\nedition = '2021'\n\
             [features]\nnet = ['dep:witness-net-owner']\n\
             [dependencies]\nwitness-net-owner = { path = '../net-owner', optional = true }\n",
        ),
        (
            "net-owner/Cargo.toml",
            "[package]\nname = 'witness-net-owner'\nversion = '0.1.0'\nedition = '2021'\n",
        ),
        ("net-owner/src/lib.rs", ""),
    ] {
        fs::write(fixture.0.join(path), content).unwrap();
    }
    let compile = |source| {
        let package = fixture.package(source);
        with_compilation_cache(|| compile_package(&package)).unwrap()
    };
    let has_net_owner = || {
        let lock: toml::Value = fs::read_to_string(fixture.0.join("terrane-dependencies.lock"))
            .unwrap()
            .parse()
            .unwrap();
        lock["package"]
            .as_array()
            .unwrap()
            .iter()
            .any(|package| package["name"].as_str() == Some("witness-net-owner"))
    };

    let base = compile("namespace app\nfunction main;\n    return\n");
    assert!(!has_net_owner());
    let native = concat!(
        "namespace app\nfrom /core/networking/native import native-tcp-stream\n",
        "function main;\n    return\n"
    );
    let widened = compile(native);
    assert_ne!(
        base.native_dependency_identity(),
        widened.native_dependency_identity()
    );
    assert!(
        has_net_owner(),
        "the published lock dropped the late net edge"
    );
    assert_eq!(
        widened.native_dependency_identity(),
        compile(native).native_dependency_identity()
    );

    // The newly resolved owner is not in the base projection. Its source can
    // change without changing any lockfile fields or the projected interface.
    fs::write(
        fixture.0.join("net-owner/src/lib.rs"),
        "pub const EXECUTION_INPUT: u8 = 42;\n",
    )
    .unwrap();
    assert_ne!(
        widened.native_dependency_identity(),
        compile(native).native_dependency_identity()
    );
}
