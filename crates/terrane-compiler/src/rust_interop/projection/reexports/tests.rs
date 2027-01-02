use std::collections::{BTreeMap, HashMap};

use rustdoc_types::{Crate as RustdocCrate, ExternalCrate, Id, ItemKind, ItemSummary, Target};

use super::super::future_probes::MissingExports;
use super::super::test_support::{cargo_metadata, dependency};
use super::*;

use super::super::run_cargo;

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

fn package_id<'a>(metadata: &'a Metadata, name: &str) -> &'a str {
    &metadata
        .packages
        .iter()
        .find(|package| package.name == name)
        .unwrap()
        .id
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "terrane-rustdoc-cache-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, contents: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn library(&self, directory: &str, name: &str, manifest: &str, source: &str) {
        self.write(
            &format!("{directory}/Cargo.toml"),
            &format!(
                "[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nedition = \"2024\"\n{manifest}"
            ),
        );
        self.write(&format!("{directory}/src/lib.rs"), source);
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct RustdocFixture {
    scratch: Scratch,
    metadata: Metadata,
    host: String,
}

impl RustdocFixture {
    fn new(scratch: Scratch) -> Self {
        run_cargo(
            &scratch.0,
            &["generate-lockfile", "--offline"],
            CargoToolchain::Default,
            CargoExecution::Host,
        )
        .unwrap();
        let metadata =
            super::super::cargo_workspace::resolved_dependency_metadata(&scratch.0).unwrap();
        Self {
            scratch,
            metadata,
            host: host_target(),
        }
    }

    fn load(&self, package: &str, library: &str, hidden: bool) -> RustdocCrate {
        let workspace = &self.scratch.0;
        let local_inputs = crate::cache_identity::local_rust_inputs(workspace).unwrap();
        cached_rustdoc(
            &RustdocInputs::new(workspace, &self.metadata, &local_inputs),
            package_id(&self.metadata, package),
            library,
            package,
            &self.host,
            Containment::Unavailable,
            hidden,
        )
        .unwrap()
    }

    fn output(&self, library: &str) -> PathBuf {
        rustdoc_output_path(&self.scratch.0, Some(&self.host), library)
    }

    fn mark_output(&self, library: &str) -> PathBuf {
        let output = self.output(library);
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(&output, b"untouched").unwrap();
        output
    }

    fn identity(&self, package: &str, library: &str, hidden: bool) -> String {
        let path = rustdoc_cache_path(
            &self.scratch.0.join("target/terrane-rustdoc-cache"),
            package_id(&self.metadata, package),
            library,
            Some(&self.host),
            hidden,
        );
        let value: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        value["terrane_cache_identity"].as_str().unwrap().to_owned()
    }
}

fn has_item(document: &RustdocCrate, name: &str) -> bool {
    document
        .index
        .values()
        .any(|item| item.name.as_deref() == Some(name))
}

#[test]
fn host_target_rustdoc() {
    let scratch = Scratch::new();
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
        let local_inputs = crate::cache_identity::local_rust_inputs(&root).unwrap();
        let metadata = super::super::cargo_workspace::resolved_dependency_metadata(&root).unwrap();
        let inputs = RustdocInputs::new(&root, &metadata, &local_inputs);
        let identity = metadata.resolve.root.as_deref().unwrap();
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
        probe_exports: BTreeMap::new(),
        canonical_public_paths: BTreeMap::from([(
            "std::io::error::Error".to_owned(),
            "facade::Error".to_owned(),
        )]),
        rust_path_aliases: BTreeMap::new(),
    };
    let unrelated = ReexportProvider {
        dependency_index: 1,
        public_paths: BTreeMap::new(),
        probe_exports: BTreeMap::new(),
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
    let metadata = cargo_metadata(
        &[
            ("consumer", "consumer", "1.0.0", "consumer"),
            ("old", "owner", "1.0.0", "shared_owner"),
            ("new", "owner", "2.0.0", "shared_owner"),
        ],
        &[("consumer", "old", "old"), ("consumer", "new", "new")],
    );
    let graph = metadata.graph();
    let artifacts = RefCell::default();
    let packages = super::super::package_identities::Packages::new(&graph, &artifacts);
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
fn artifact_must_be_reachable() {
    let metadata = cargo_metadata(
        &[
            ("root", "app", "1.0.0", "app"),
            ("consumer", "consumer", "1.0.0", "consumer"),
            ("old", "owner", "1.0.0", "shared_owner"),
            ("new", "owner", "2.0.0", "shared_owner"),
        ],
        &[
            ("root", "consumer", "consumer"),
            ("root", "new", "new"),
            ("consumer", "old", "old"),
        ],
    );
    let graph = metadata.graph();
    let external = ExternalCrate {
        name: "shared_owner".to_owned(),
        html_root_url: None,
        path: "/new.rlib".into(),
    };
    let artifacts = RefCell::new(BTreeMap::from([(external.path.clone(), "new".to_owned())]));
    let packages = super::super::package_identities::Packages::new(&graph, &artifacts);
    assert_eq!(packages.external("root", &external), Some("new"));
    assert_eq!(packages.external("consumer", &external), None);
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

        let metadata = Metadata::default();
        let supplemental = external_reexport_rustdocs(
            &RustdocInputs::new(
                &workspace,
                &metadata,
                &crate::cache_identity::LocalRustInputs::default(),
            ),
            &rustdocs,
            &[Vec::new()],
            &[],
            "x86_64-unknown-linux-gnu",
            Containment::Unavailable,
            None,
            &MissingExports::default(),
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

const OWNER_SOURCE: &str =
    "pub struct UsableOwnerType;\npub fn usable_owner_function() -> bool { true }\n";

fn owner_workspace(other_owner: bool) -> Scratch {
    let scratch = Scratch::new();
    let members = if other_owner {
        "\"owner\", \"other\""
    } else {
        "\"owner\""
    };
    scratch.write(
        "Cargo.toml",
        &format!("[workspace]\nmembers = [{members}]\nresolver = \"2\"\n"),
    );
    scratch.library("owner", "owner-fixture", "", OWNER_SOURCE);
    if other_owner {
        scratch.library(
            "other",
            "other-owner",
            "[lib]\nname = \"owner_fixture\"\n",
            "pub struct OtherOwnerType;\n",
        );
    }
    scratch
}

fn load_owner(fixture: &RustdocFixture) -> RustdocCrate {
    fixture.load("owner-fixture", "owner_fixture", true)
}

#[test]
fn stale_owner_cache_rebuilds() {
    let fixture = RustdocFixture::new(owner_workspace(false));
    let cache = rustdoc_cache_path(
        &fixture.scratch.0.join("target/terrane-rustdoc-cache"),
        package_id(&fixture.metadata, "owner-fixture"),
        "owner_fixture",
        Some(&fixture.host),
        true,
    );
    fs::create_dir_all(cache.parent().unwrap()).unwrap();
    fs::write(
        cache,
        br#"{"terrane_cache_identity":"stale","terrane_cache_crate":"owner_fixture"}"#,
    )
    .unwrap();

    let document = load_owner(&fixture);
    assert!(!fixture.output("owner_fixture").exists());
    assert!(has_item(&document, "UsableOwnerType"));
    assert!(has_item(&document, "usable_owner_function"));
}

#[test]
fn same_crate_owners_coexist() {
    let fixture = RustdocFixture::new(owner_workspace(true));
    let _ = load_owner(&fixture);
    let other = fixture.load("other-owner", "owner_fixture", true);
    assert!(has_item(&other, "OtherOwnerType"));

    let output = fixture.mark_output("owner_fixture");
    let cached = load_owner(&fixture);
    assert!(has_item(&cached, "UsableOwnerType"));
    assert!(has_item(&cached, "usable_owner_function"));
    assert!(
        fs::read(&output).unwrap() == b"untouched",
        "owners with the same crate name must not evict each other"
    );
}

#[test]
fn manifest_invalidates_owner() {
    let fixture = RustdocFixture::new(owner_workspace(false));
    let _ = load_owner(&fixture);
    let before = fixture.identity("owner-fixture", "owner_fixture", true);

    let manifest = fixture.scratch.0.join("Cargo.toml");
    let mut changed_manifest = fs::read_to_string(&manifest).unwrap();
    changed_manifest.push_str("\n# changed generated manifest\n");
    fs::write(manifest, changed_manifest).unwrap();

    let _ = load_owner(&fixture);
    assert_ne!(
        before,
        fixture.identity("owner-fixture", "owner_fixture", true)
    );
}

#[test]
fn config_invalidates_owner() {
    let fixture = RustdocFixture::new(owner_workspace(false));
    let _ = load_owner(&fixture);
    let before = fixture.identity("owner-fixture", "owner_fixture", true);

    fixture.scratch.write(
        ".cargo/config.toml",
        "[env]\nTERRANE_RUSTDOC_CACHE_TEST = \"changed\"\n",
    );

    let _ = load_owner(&fixture);
    assert_ne!(
        before,
        fixture.identity("owner-fixture", "owner_fixture", true)
    );
}

#[test]
fn source_invalidates_owner() {
    let fixture = RustdocFixture::new(owner_workspace(false));
    let _ = load_owner(&fixture);
    fixture.scratch.write(
        "owner/src/lib.rs",
        "pub struct ChangedOwnerType;\npub fn usable_owner_function() -> bool { true }\n",
    );

    let edited = load_owner(&fixture);
    assert!(has_item(&edited, "ChangedOwnerType"));
    assert!(!has_item(&edited, "UsableOwnerType"));
}

fn dependency_workspace(members: &str, dependencies: &str, source: &str) -> Scratch {
    let scratch = Scratch::new();
    scratch.write(
        "Cargo.toml",
        &format!("[workspace]\nmembers = [{members}]\nresolver = \"2\"\n"),
    );
    scratch.library("dependency", "dependency-fixture", dependencies, source);
    scratch
}

fn load_dependency(fixture: &RustdocFixture) -> RustdocCrate {
    fixture.load("dependency-fixture", "dependency_fixture", false)
}

#[test]
fn public_dependency_cache_reuses() {
    let fixture = RustdocFixture::new(dependency_workspace(
        "\"dependency\"",
        "",
        "pub struct PublicDependencyType;\n",
    ));
    let document = load_dependency(&fixture);
    let output = fixture.mark_output("dependency_fixture");

    let cached = load_dependency(&fixture);
    assert_eq!(fs::read(output).unwrap(), b"untouched");
    for loaded in [&document, &cached] {
        assert!(has_item(loaded, "PublicDependencyType"));
    }
}

#[test]
fn target_and_host_cache_edges() {
    let scratch = dependency_workspace(
        "\"dependency\", \"leaf\"",
        "[target.'cfg(unix)'.dependencies]\nrenamed = { path = \"../leaf\", package = \"leaf\" }\n",
        "pub struct Api;\n",
    );
    scratch.library("leaf", "leaf", "", "pub struct Leaf;\n");
    let mut fixture = RustdocFixture::new(scratch);
    let workspace = &fixture.scratch.0;
    let local =
        crate::cache_identity::local_rust_inputs_from_metadata(workspace, &fixture.metadata)
            .unwrap();
    let identity = package_id(&fixture.metadata, "dependency-fixture").to_owned();
    let fingerprint = |metadata: &Metadata| {
        rustdoc_fingerprint(
            &RustdocInputs::new(workspace, metadata, &local),
            &identity,
            "dependency_fixture",
            "dependency-fixture",
            Some(&fixture.host),
            Containment::Unavailable,
            false,
        )
        .unwrap()
    };
    let before = fingerprint(&fixture.metadata);
    let node = fixture
        .metadata
        .resolve
        .nodes
        .iter_mut()
        .find(|node| node.id == identity)
        .unwrap();
    let kind = &mut node.deps[0].dep_kinds[0];
    kind.target = Some("cfg(windows)".to_owned());
    let changed_target = fingerprint(&fixture.metadata);
    assert_ne!(before, changed_target);
    let node = fixture
        .metadata
        .resolve
        .nodes
        .iter_mut()
        .find(|node| node.id == identity)
        .unwrap();
    node.deps[0].dep_kinds[0].kind = Some("build".to_owned());
    assert_ne!(changed_target, fingerprint(&fixture.metadata));
}

#[test]
fn transitive_source_invalidates() {
    let scratch = dependency_workspace(
        "\"dependency\", \"leaf\"",
        "[dependencies]\nleaf = { path = \"../leaf\" }\n",
        "pub use leaf::EXPORT;\n",
    );
    scratch.library(
        "leaf",
        "leaf",
        "",
        "pub const EXPORT: &str = include_str!(\"schema.txt\");\n",
    );
    scratch.write("leaf/src/schema.txt", "original");
    let fixture = RustdocFixture::new(scratch);
    let _ = load_dependency(&fixture);
    let before = fixture.identity("dependency-fixture", "dependency_fixture", false);

    fixture.scratch.write("leaf/src/schema.txt", "edited");
    let _ = load_dependency(&fixture);
    assert_ne!(
        before,
        fixture.identity("dependency-fixture", "dependency_fixture", false)
    );
}

#[test]
fn external_include_invalidates() {
    let scratch = dependency_workspace(
        "\"dependency\", \"owner\"",
        "",
        "include!(\"../../owner/src/lib.rs\");\n",
    );
    scratch.library("owner", "owner", "", "pub struct Export;\n");
    let fixture = RustdocFixture::new(scratch);
    assert!(has_item(&load_dependency(&fixture), "Export"));

    fixture
        .scratch
        .write("owner/src/lib.rs", "pub struct EditedExternalInput;\n");
    assert!(
        has_item(&load_dependency(&fixture), "EditedExternalInput"),
        "a tracked local include outside the Cargo dependency closure must invalidate"
    );
}

fn registry_fixture() -> RustdocFixture {
    // Use the registry version already fetched to build serde_json for these tests.
    let lock: toml::Value = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../Cargo.lock"
    )))
    .unwrap();
    let version = lock["package"]
        .as_array()
        .unwrap()
        .iter()
        .find(|package| {
            package["name"].as_str() == Some("itoa")
                && package.get("source").and_then(toml::Value::as_str)
                    == Some("registry+https://github.com/rust-lang/crates.io-index")
        })
        .expect(
            "offline Rustdoc fixture needs a crates.io itoa version in the workspace Cargo.lock",
        )["version"]
        .as_str()
        .unwrap();
    RustdocFixture::new(dependency_workspace(
        "\"dependency\"",
        &format!("[dependencies]\nitoa = \"={version}\"\n"),
        "pub struct LocalType;\n",
    ))
}

#[test]
fn registry_ignores_local_edits() {
    let fixture = registry_fixture();
    for hidden in [false, true] {
        let _ = fixture.load("itoa", "itoa", hidden);
    }
    let output = fixture.mark_output("itoa");

    fixture
        .scratch
        .write("dependency/src/lib.rs", "pub struct EditedLocalType;\n");
    for hidden in [false, true] {
        let _ = fixture.load("itoa", "itoa", hidden);
        assert!(
            fs::read(&output).unwrap() == b"untouched",
            "local source edits must not rebuild registry-only Rustdoc"
        );
    }
}

#[test]
fn lock_invalidates_registry() {
    let fixture = registry_fixture();
    let _ = fixture.load("itoa", "itoa", false);
    let before = fixture.identity("itoa", "itoa", false);

    let lock = fixture.scratch.0.join("Cargo.lock");
    let mut changed_lock = fs::read_to_string(&lock).unwrap();
    changed_lock.push_str("\n# changed lock snapshot\n");
    fs::write(lock, changed_lock).unwrap();

    let _ = fixture.load("itoa", "itoa", false);
    assert_ne!(before, fixture.identity("itoa", "itoa", false));
}

#[test]
fn warm_restores_package_provenance() {
    if crate::private_cache::run() {
        return;
    }
    let scratch = dependency_workspace(
        "\"dependency\", \"old\", \"new\"",
        "[dependencies]\nold = { package = \"old-owner\", path = \"../old\" }\nnew = { package = \"new-owner\", path = \"../new\" }\n",
        "pub use old::Old;\npub use new::New;\n",
    );
    scratch.library(
        "old",
        "old-owner",
        "[lib]\nname = \"shared_owner\"\n",
        "pub struct Old;\n",
    );
    scratch.library(
        "new",
        "new-owner",
        "[lib]\nname = \"shared_owner\"\n",
        "pub struct New;\n",
    );
    let consumer = || {
        let root = Scratch::new();
        root.write("Cargo.toml", &format!(
            "[workspace]\n[package]\nname = 'caller'\nversion = '0.1.0'\nedition = '2024'\n[dependencies]\ndependency-fixture = {{ path = {:?} }}\n",
            scratch.0.join("dependency"),
        ));
        root.write("src/lib.rs", "");
        RustdocFixture::new(root)
    };
    let first = consumer();
    let second = consumer();
    let owners = |fixture: &RustdocFixture| {
        let root = package_id(&fixture.metadata, "dependency-fixture");
        let local = crate::cache_identity::local_rust_inputs(&fixture.scratch.0).unwrap();
        let inputs = RustdocInputs::new(&fixture.scratch.0, &fixture.metadata, &local);
        assert!(inputs.portable);
        let packages = inputs.packages();
        let document = cached_rustdoc(
            &inputs,
            root,
            "dependency_fixture",
            "dependency-fixture",
            &fixture.host,
            Containment::Unavailable,
            false,
        )
        .unwrap();
        document
            .external_crates
            .values()
            .filter(|external| external.name == "shared_owner")
            .map(|external| {
                (
                    external.path.clone(),
                    packages.external(root, external).unwrap().to_owned(),
                )
            })
            .collect::<BTreeMap<_, _>>()
    };
    crate::with_compilation_cache(|| {
        let fresh = owners(&first);
        assert_eq!(
            fresh.values().map(String::as_str).collect::<BTreeSet<_>>(),
            BTreeSet::from([
                package_id(&first.metadata, "old-owner"),
                package_id(&first.metadata, "new-owner")
            ])
        );
        assert!(!first.output("dependency_fixture").exists());
        for fixture in [&first, &second] {
            let marker = fixture.mark_output("dependency_fixture");
            assert_eq!(owners(fixture), fresh);
            assert_eq!(fs::read(marker).unwrap(), b"untouched");
        }
    });
}

#[test]
fn interrupted_publication_keeps_raw() {
    let scratch = Scratch::new();
    let output = scratch.0.join("target/rustdoc-57/doc/fixture.json");
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    fs::write(&output, b"raw metadata").unwrap();
    let cache = scratch.0.join("occupied");
    fs::create_dir(&cache).unwrap();
    let header = CacheHeader {
        identity: "fixture".into(),
        package: "fixture".into(),
        library: "fixture".into(),
        artifacts: BTreeMap::new(),
    };
    let error = publish_rustdoc(&cache, &header, b"{}", &scratch.0, &output).unwrap_err();
    assert!(
        error.message.contains("replace dependency cache"),
        "{error:?}"
    );
    assert_eq!(fs::read(output).unwrap(), b"raw metadata");
}

#[cfg(unix)]
#[test]
fn retirement_skips_symlinks() {
    use std::os::unix::fs::symlink;
    let scratch = Scratch::new();
    let external = Scratch::new();
    fs::write(external.0.join("fixture.json"), b"keep").unwrap();
    fs::create_dir_all(scratch.0.join("target/rustdoc-57")).unwrap();
    symlink(&external.0, scratch.0.join("target/rustdoc-57/doc")).unwrap();
    retire_rustdoc_output(
        &scratch.0,
        &scratch.0.join("target/rustdoc-57/doc/fixture.json"),
    )
    .unwrap();
    assert_eq!(fs::read(external.0.join("fixture.json")).unwrap(), b"keep");
}

#[test]
fn managed_keys_isolate_workspaces() {
    let a = Scratch::new();
    let b = Scratch::new();
    let shared = managed_rustdoc_key(&a.0, "fingerprint", true).unwrap();
    assert_eq!(
        shared,
        managed_rustdoc_key(&b.0, "fingerprint", true).unwrap()
    );
    let private = managed_rustdoc_key(&a.0, "fingerprint", false).unwrap();
    assert_ne!(private, shared);
    assert_ne!(
        private,
        managed_rustdoc_key(&b.0, "fingerprint", false).unwrap()
    );
}

#[test]
fn private_managed_rustdoc_reuses() {
    if crate::private_cache::run() {
        return;
    }
    let scratch = owner_workspace(false);
    scratch.write("owner/build.rs", "fn main() {}\n");
    let fixture = RustdocFixture::new(scratch);
    crate::cache_scope::with_compilation_cache(|| {
        let local = crate::cache_identity::local_rust_inputs(&fixture.scratch.0).unwrap();
        let inputs = RustdocInputs::new(&fixture.scratch.0, &fixture.metadata, &local);
        assert!(!inputs.portable);
        let identity = package_id(&fixture.metadata, "owner-fixture");
        let (fingerprint, portable) = rustdoc_fingerprint(
            &inputs,
            identity,
            "owner_fixture",
            "owner-fixture",
            Some(&fixture.host),
            Containment::Unavailable,
            true,
        )
        .unwrap();
        assert!(!portable);
        let key = managed_rustdoc_key(&fixture.scratch.0, &fingerprint, portable).unwrap();
        let root =
            crate::shared_cache::directory(crate::shared_cache::Kind::Rustdoc, key.as_bytes())
                .unwrap();
        assert!(has_item(&load_owner(&fixture), "UsableOwnerType"));
        assert!(
            rustdoc_cache_path(&root, identity, "owner_fixture", Some(&fixture.host), true)
                .is_file()
        );
        assert!(!fixture.output("owner_fixture").exists());
        let marker = fixture.mark_output("owner_fixture");
        assert!(has_item(&load_owner(&fixture), "UsableOwnerType"));
        assert_eq!(fs::read(marker).unwrap(), b"untouched");
    });
}

#[test]
fn portable_rustdoc_crosses_workspaces() {
    if crate::private_cache::run() {
        return;
    }
    let a = registry_fixture();
    let b = registry_fixture();
    crate::cache_scope::with_compilation_cache(|| {
        let local = crate::cache_identity::local_rust_inputs(&a.scratch.0).unwrap();
        assert!(RustdocInputs::new(&a.scratch.0, &a.metadata, &local).portable);
        let fresh = a.load("itoa", "itoa", false);
        assert!(!a.output("itoa").exists());
        let marker = b.mark_output("itoa");
        let warm = b.load("itoa", "itoa", false);
        assert_eq!(fs::read(marker).unwrap(), b"untouched");
        assert_eq!(fresh.root, warm.root);
        assert_eq!(fresh.index.len(), warm.index.len());
    });
}

#[test]
fn reuse_with_host_code() {
    if crate::private_cache::run() {
        return;
    }
    let a = registry_fixture();
    let RustdocFixture { scratch, .. } = registry_fixture();
    scratch.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"dependency\", \"host-code\"]\nresolver = \"2\"\n",
    );
    scratch.library("host-code", "host-code", "", "pub struct HostCode;\n");
    scratch.write("host-code/build.rs", "fn main() {}\n");
    let b = RustdocFixture::new(scratch);
    crate::cache_scope::with_compilation_cache(|| {
        let first = a.load("itoa", "itoa", false);
        let marker = b.mark_output("itoa");
        let second = b.load("itoa", "itoa", false);
        assert_eq!(fs::read(marker).unwrap(), b"untouched");
        assert_eq!(first.root, second.root);
        assert_eq!(first.index.len(), second.index.len());
    });
}

// `bytes` has no build script. Its optional serde dependency does. The
// selected Rustdoc plan, not the name of the top-level crate, decides.
#[test]
fn selected_units() {
    if crate::private_cache::run() {
        return;
    }
    let fixture = |dependency: &str| {
        RustdocFixture::new(dependency_workspace(
            "\"dependency\"",
            &format!("[dependencies]\n{dependency}\n"),
            "",
        ))
    };
    let key = |fixture: &RustdocFixture, name: &str, target: &str| {
        let local = crate::cache_identity::local_rust_inputs(&fixture.scratch.0).unwrap();
        let inputs = RustdocInputs::new(&fixture.scratch.0, &fixture.metadata, &local);
        portable::fingerprint(
            &inputs,
            package_id(&fixture.metadata, name),
            name,
            Some(target),
            Containment::Unavailable,
            false,
        )
    };
    crate::cache_scope::with_compilation_cache(|| {
        let ordinary = fixture("bytes = '=1.12.1'");
        let host = &ordinary.host;
        let original = key(&ordinary, "bytes", host).expect("ordinary archive");
        assert_ne!(
            original,
            key(&ordinary, "bytes", "wasm32-unknown-unknown").unwrap()
        );
        let no_std = fixture("bytes = {version = '=1.12.1', default-features = false}");
        assert_ne!(original, key(&no_std, "bytes", host).unwrap());
        let script = fixture("bytes = {version = '=1.12.1', features = ['serde']}");
        assert!(key(&script, "bytes", host).is_none());
        let plain = fixture("zerofrom = '=0.1.8'");
        assert!(key(&plain, "zerofrom", host).is_some());
        let derive = fixture("zerofrom = {version = '=0.1.8', features = ['derive']}");
        assert!(key(&derive, "zerofrom", host).is_none());
    });
}
