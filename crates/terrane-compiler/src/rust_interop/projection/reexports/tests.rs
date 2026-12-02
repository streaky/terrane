use std::collections::{BTreeMap, HashMap};

use rustdoc_types::{Crate as RustdocCrate, ExternalCrate, Id, ItemKind, ItemSummary, Target};
use serde_json::json;

use super::super::test_support::dependency;
use super::*;

fn host_target() -> String {
    let version = std::process::Command::new("rustc")
        .arg(format!("+{}", crate::BUILD_TOOLCHAIN))
        .arg("-vV")
        .output()
        .unwrap();
    assert!(version.status.success());
    let verbose = String::from_utf8(version.stdout).unwrap();
    verbose
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .unwrap()
        .to_owned()
}

fn package_id<'a>(metadata: &'a Value, name: &str) -> &'a str {
    metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|package| package["name"].as_str() == Some(name))
        .unwrap()["id"]
        .as_str()
        .unwrap()
}

fn stamp_local_sources(workspace: &Path) {
    fs::write(
        workspace.join("local-source-identity"),
        crate::cache_identity::local_rust_sources(workspace).unwrap(),
    )
    .unwrap();
}

#[test]
fn host_target_rustdoc() {
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let scratch = Scratch(std::env::temp_dir().join(format!(
        "terrane-rustdoc-target-{}-{nonce}",
        std::process::id()
    )));
    let host = host_target();
    for (directory, kind, source, exported) in [
        ("library", "", "pub struct Camera;\n", "Camera"),
        (
            "macro",
            "proc-macro = true\n",
            "#[proc_macro]\npub fn camera(input: proc_macro::TokenStream) -> proc_macro::TokenStream { input }\n",
            "camera",
        ),
    ] {
        let root = scratch.0.join(directory);
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            format!(
                "[package]\nname = \"target-probe\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
                 [workspace]\n[lib]\npath = \"lib.rs\"\n{kind}"
            ),
        )
        .unwrap();
        fs::write(root.join("lib.rs"), source).unwrap();
        run_cargo(
            &root,
            &["generate-lockfile", "--offline"],
            CargoToolchain::Default,
            CargoExecution::Host,
        )
        .unwrap();
        stamp_local_sources(&root);
        let metadata = super::super::cargo_workspace::resolved_dependency_metadata(&root).unwrap();
        let inputs = RustdocInputs::new(&root, &metadata);
        let identity = metadata["resolve"]["root"].as_str().unwrap();
        let document = terrane_rust_analysis::with_cargo_target(&host, || {
            cached_rustdoc(
                &inputs,
                identity,
                "target_probe",
                "target-probe",
                &host,
                Containment::Unavailable,
                true,
            )
        })
        .unwrap();
        assert!(
            document
                .index
                .values()
                .any(|item| item.name.as_deref() == Some(exported))
        );
    }
}

#[test]
fn facade_keeps_unrelated_fragments() {
    let declared = BTreeMap::from([(
        "std::io::error::Error".to_owned(),
        "std::io::Error".to_owned(),
    )]);
    let facade = ReexportProvider {
        dependency_index: 0,
        public_paths: BTreeMap::new(),
        canonical_public_paths: BTreeMap::from([(
            "std::io::error::Error".to_owned(),
            "facade::Error".to_owned(),
        )]),
        rust_path_aliases: BTreeMap::new(),
    };
    let unrelated = ReexportProvider {
        dependency_index: 1,
        public_paths: BTreeMap::new(),
        canonical_public_paths: BTreeMap::new(),
        rust_path_aliases: BTreeMap::new(),
    };

    assert_eq!(
        provider_fragment_public_paths(&declared, &facade)["std::io::error::Error"],
        "facade::Error"
    );
    assert_eq!(
        provider_fragment_public_paths(&declared, &unrelated)["std::io::error::Error"],
        "std::io::Error"
    );
}

#[test]
fn ambiguous_library_owners_decline() {
    let metadata = json!({
        "packages": [
            {"id": "consumer", "name": "consumer", "version": "1.0.0", "targets": [{"name": "consumer", "kind": ["lib"]}]},
            {"id": "old", "name": "owner", "version": "1.0.0", "targets": [{"name": "shared_owner", "kind": ["lib"]}]},
            {"id": "new", "name": "owner", "version": "2.0.0", "targets": [{"name": "shared_owner", "kind": ["lib"]}]}
        ],
        "resolve": {"nodes": [
            {"id": "consumer", "deps": [{"name": "old", "pkg": "old"}, {"name": "new", "pkg": "new"}]},
            {"id": "old", "deps": []}, {"id": "new", "deps": []}
        ]}
    });
    let packages = super::super::package_identities::Packages::new(&metadata, BTreeMap::new());
    assert!(
        packages
            .external(
                "consumer",
                &ExternalCrate {
                    name: "shared_owner".to_owned(),
                    html_root_url: None,
                    path: "/unknown.rlib".into()
                }
            )
            .is_none()
    );
}
#[test]
fn io_error_reexport_ignores_owner() {
    for (owner, path, admitted) in [
        ("std", vec!["std", "io", "Error"], true),
        ("core", vec!["core", "io", "error", "Error"], true),
        ("std", vec!["std", "io", "OtherError"], false),
        ("std", vec!["std", "fs", "File"], false),
    ] {
        let root = Id(0);
        let external_error = Id(1);
        let dependency = dependency("facade", "facade", &[]);
        let document = RustdocCrate {
            root,
            crate_version: Some("1.0.0".to_owned()),
            includes_private: false,
            index: HashMap::new(),
            paths: HashMap::from([
                (
                    root,
                    ItemSummary {
                        crate_id: 0,
                        path: vec!["facade".to_owned()],
                        kind: ItemKind::Module,
                    },
                ),
                (
                    external_error,
                    ItemSummary {
                        crate_id: 1,
                        path: path.iter().map(|segment| (*segment).to_owned()).collect(),
                        kind: ItemKind::Struct,
                    },
                ),
            ]),
            external_crates: HashMap::from([(
                1,
                ExternalCrate {
                    name: owner.to_owned(),
                    html_root_url: None,
                    path: std::path::PathBuf::from("/std.rlib"),
                },
            )]),
            target: Target {
                triple: "x86_64-unknown-linux-gnu".to_owned(),
                target_features: Vec::new(),
            },
            format_version: rustdoc_types::FORMAT_VERSION,
        };
        let rustdocs = vec![(
            &dependency,
            document,
            BTreeMap::from([(external_error, "facade::Error".to_owned())]),
        )];
        let mut declines = vec![Vec::new()];
        let workspace = std::env::temp_dir().join(format!(
            "terrane-builtin-owner-{}-{owner}-{}",
            std::process::id(),
            path.last().unwrap()
        ));

        let metadata = json!({"packages": []});
        let supplemental = external_reexport_rustdocs(
            &RustdocInputs::new(&workspace, &metadata),
            &rustdocs,
            &[],
            "x86_64-unknown-linux-gnu",
            Containment::Unavailable,
            None,
            &mut declines,
            &mut BTreeMap::new(),
        )
        .unwrap();

        if admitted {
            let provider = &supplemental[0].providers[0];
            assert_eq!(
                provider.rust_path_aliases["facade::Error"],
                "std::io::Error"
            );
            assert!(
                provider
                    .public_paths
                    .values()
                    .any(|path| path == "facade::Error")
            );
            fs::remove_dir_all(&workspace).unwrap();
        } else {
            assert!(supplemental.is_empty());
            assert!(!workspace.exists());
        }
        assert_eq!(declines[0], Vec::new());
    }
}
#[test]
fn owner_mismatch_rebuilds_cache() {
    let workspace = std::env::temp_dir().join(format!(
        "terrane-owner-rustdoc-cache-{}",
        std::process::id()
    ));
    let package = workspace.join("owner");
    fs::create_dir_all(package.join("src")).unwrap();
    fs::write(
        workspace.join("Cargo.toml"),
        "[workspace]\nmembers = [\"owner\", \"other\"]\nresolver = \"2\"\n",
    )
    .unwrap();
    fs::write(
        package.join("Cargo.toml"),
        "[package]\nname = \"owner-fixture\"\nversion = \"1.0.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(
        package.join("src/lib.rs"),
        "pub struct UsableOwnerType;\npub fn usable_owner_function() -> bool { true }\n",
    )
    .unwrap();
    let other = workspace.join("other");
    fs::create_dir_all(other.join("src")).unwrap();
    fs::write(
        other.join("Cargo.toml"),
        "[package]\nname = \"other-owner\"\nversion = \"1.0.0\"\nedition = \"2024\"\n\
         [lib]\nname = \"owner_fixture\"\n",
    )
    .unwrap();
    fs::write(other.join("src/lib.rs"), "pub struct OtherOwnerType;\n").unwrap();
    run_cargo(
        &workspace,
        &["generate-lockfile", "--offline"],
        CargoToolchain::Default,
        CargoExecution::Host,
    )
    .unwrap();
    stamp_local_sources(&workspace);
    // This is a host-only cache test, not a cross-target Rustdoc prerequisite.
    let host = host_target();
    let metadata = super::super::cargo_workspace::resolved_dependency_metadata(&workspace).unwrap();
    let identity = package_id(&metadata, "owner-fixture");
    let cache = rustdoc_cache_path(
        &workspace.join("target/terrane-rustdoc-cache"),
        identity,
        "owner_fixture",
        Some(&host),
        true,
    );
    fs::create_dir_all(cache.parent().unwrap()).unwrap();
    fs::write(
        cache,
        br#"{"terrane_cache_identity":"stale","terrane_cache_crate":"owner_fixture"}"#,
    )
    .unwrap();

    let load = || {
        cached_rustdoc(
            &RustdocInputs::new(&workspace, &metadata),
            identity,
            "owner_fixture",
            "owner-fixture",
            &host,
            Containment::Unavailable,
            true,
        )
        .unwrap()
    };
    let document = load();
    let output = rustdoc_output_path(&workspace, Some(&host), "owner_fixture");
    let other = cached_rustdoc(
        &RustdocInputs::new(&workspace, &metadata),
        package_id(&metadata, "other-owner"),
        "owner_fixture",
        "other-owner",
        &host,
        Containment::Unavailable,
        true,
    )
    .unwrap();
    assert!(
        other
            .index
            .values()
            .any(|item| item.name.as_deref() == Some("OtherOwnerType"))
    );
    fs::remove_file(&output).unwrap();
    let cached = load();
    assert!(
        !output.exists(),
        "owners with the same crate name must not evict each other"
    );
    for loaded in [&document, &cached] {
        assert!(
            loaded
                .index
                .values()
                .any(|item| item.name.as_deref() == Some("UsableOwnerType"))
        );
        assert!(
            loaded
                .index
                .values()
                .any(|item| item.name.as_deref() == Some("usable_owner_function"))
        );
    }
    let manifest = workspace.join("Cargo.toml");
    let mut changed_manifest = fs::read_to_string(&manifest).unwrap();
    changed_manifest.push_str("\n# changed generated manifest\n");
    fs::write(manifest, changed_manifest).unwrap();
    let _ = load();
    assert!(output.is_file(), "manifest changes must invalidate Rustdoc");

    let config = workspace.join(".cargo");
    fs::create_dir(&config).unwrap();
    fs::write(
        config.join("config.toml"),
        "[env]\nTERRANE_RUSTDOC_CACHE_TEST = \"changed\"\n",
    )
    .unwrap();
    fs::remove_file(&output).unwrap();
    let _ = load();
    assert!(
        output.is_file(),
        "effective Cargo config must invalidate Rustdoc"
    );
    fs::write(
        package.join("src/lib.rs"),
        "pub struct ChangedOwnerType;\npub fn usable_owner_function() -> bool { true }\n",
    )
    .unwrap();
    let edited = load();
    let has_type = |name| {
        edited
            .index
            .values()
            .any(|item| item.name.as_deref() == Some(name))
    };
    assert!(has_type("ChangedOwnerType"));
    assert!(!has_type("UsableOwnerType"));
    fs::remove_dir_all(workspace).unwrap();
}

#[test]
fn public_dependency_cache_reuses() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let workspace = std::env::temp_dir().join(format!(
        "terrane-dependency-rustdoc-cache-{}-{nonce}",
        std::process::id()
    ));
    let package = workspace.join("dependency");
    fs::create_dir_all(package.join("src")).unwrap();
    fs::write(
        workspace.join("Cargo.toml"),
        "[workspace]\nmembers = [\"dependency\", \"leaf\", \"owner\"]\nresolver = \"2\"\n",
    )
    .unwrap();
    fs::write(
        package.join("Cargo.toml"),
        "[package]\nname = \"dependency-fixture\"\nversion = \"1.0.0\"\nedition = \"2024\"\n\
         [dependencies]\nleaf = { path = \"../leaf\" }\nitoa = \"=1.0.18\"\n",
    )
    .unwrap();
    fs::write(
        package.join("src/lib.rs"),
        "pub struct PublicDependencyType;\ninclude!(\"../../owner/src/lib.rs\");\n",
    )
    .unwrap();
    for member in ["leaf", "owner"] {
        let root = workspace.join(member);
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            format!("[package]\nname = \"{member}\"\nversion = \"1.0.0\"\nedition = \"2024\"\n"),
        )
        .unwrap();
        fs::write(root.join("src/lib.rs"), "pub struct Export;\n").unwrap();
    }
    fs::write(
        workspace.join("leaf/src/lib.rs"),
        "pub const EXPORT: &str = include_str!(\"schema.txt\");\n",
    )
    .unwrap();
    fs::write(workspace.join("leaf/src/schema.txt"), "original").unwrap();
    run_cargo(
        &workspace,
        &["generate-lockfile", "--offline"],
        CargoToolchain::Default,
        CargoExecution::Host,
    )
    .unwrap();
    stamp_local_sources(&workspace);
    let metadata = super::super::cargo_workspace::resolved_dependency_metadata(&workspace).unwrap();
    let host = host_target();
    let load = |package: &str, library: &str, hidden: bool| {
        cached_rustdoc(
            &RustdocInputs::new(&workspace, &metadata),
            package_id(&metadata, package),
            library,
            package,
            &host,
            Containment::Unavailable,
            hidden,
        )
        .unwrap()
    };
    let load_dependency = || load("dependency-fixture", "dependency_fixture", false);
    // Use a tiny registry crate already fetched to build serde_json for these tests.
    let load_registry = |hidden| load("itoa", "itoa", hidden);
    let document = load_dependency();
    let output = super::rustdoc_output_path(&workspace, Some(&host), "dependency_fixture");
    fs::remove_file(&output).unwrap();
    let cached = load_dependency();
    assert!(!output.exists(), "expected public dependency cache reuse");
    let _ = load_registry(false);
    let _ = load_registry(true);
    let registry_output = rustdoc_output_path(&workspace, Some(&host), "itoa");
    fs::remove_file(&registry_output).unwrap();
    fs::write(workspace.join("leaf/src/schema.txt"), "edited").unwrap();
    stamp_local_sources(&workspace);
    for hidden in [false, true] {
        let _ = load_registry(hidden);
        assert!(
            !registry_output.exists(),
            "local source edits must not rebuild registry-only Rustdoc"
        );
    }
    let _ = load_dependency();
    assert!(
        output.is_file(),
        "an edited transitive source must rebuild the dependency"
    );
    fs::remove_file(&output).unwrap();
    fs::write(
        workspace.join("owner/src/lib.rs"),
        "pub struct EditedExternalInput;\n",
    )
    .unwrap();
    stamp_local_sources(&workspace);
    let edited = load_dependency();
    assert!(
        edited
            .index
            .values()
            .any(|item| item.name.as_deref() == Some("EditedExternalInput")),
        "a tracked local include outside the Cargo dependency closure must invalidate"
    );
    for loaded in [&document, &cached] {
        assert!(
            loaded
                .index
                .values()
                .any(|item| item.name.as_deref() == Some("PublicDependencyType"))
        );
    }
    let lock = workspace.join("Cargo.lock");
    let mut changed_lock = fs::read_to_string(&lock).unwrap();
    changed_lock.push_str("\n# changed lock snapshot\n");
    fs::write(lock, changed_lock).unwrap();
    let _ = load_registry(false);
    assert!(
        registry_output.is_file(),
        "lock changes must invalidate Rustdoc"
    );
    fs::remove_dir_all(workspace).unwrap();
}
