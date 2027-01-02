use super::{LANES, MAX_GRAPHS, MAX_PACKAGES, Packages, select};
use crate::shared_cache::{Maintenance, maintain};
use std::fs;

#[test]
fn lease_isolation_and_recovery() {
    if crate::private_cache::run() {
        return;
    }
    let small = Packages::from([("common".into(), "std".into())]);
    let mut large = small.clone();
    large.insert("extra".into(), "first".into());
    let lease = |packages: &Packages| select("test", packages).unwrap().unwrap();
    let first = lease(&small);
    let directory = first.build_directory().unwrap();
    let original = first.path().to_owned();
    drop(first);
    // Admission of a superset must not make an incompatible third graph
    // eligible just because it agrees on one of the two packages.
    assert_eq!(lease(&large).path(), original);
    let mut changed = large.clone();
    changed.insert("extra".into(), "second".into());
    assert_ne!(lease(&changed).path(), original);
    let unrelated = Packages::from([("different".into(), "std".into())]);
    assert_ne!(lease(&unrelated).path(), original);
    let warm = lease(&small);
    assert_eq!(warm.path(), original);
    let busy = lease(&large);
    assert_ne!(warm.path(), busy.path());
    drop(busy);
    let report = maintain(Maintenance::Clean).unwrap();
    assert_eq!(report.busy, 1);
    assert!(directory.exists());
    drop(warm);
    let inputs = original.join("inputs.json");
    fs::write(&inputs, b"{truncated").unwrap();
    let replacement = lease(&small);
    assert_ne!(replacement.path(), original);
    fs::remove_file(inputs).unwrap();
    assert_ne!(lease(&large).path(), original);
    drop(replacement);
    maintain(Maintenance::Clean).unwrap();
    assert!(!directory.exists());
    assert_eq!(lease(&large).path(), original);
}

#[test]
fn bounded_working_set() {
    if crate::private_cache::run() {
        return;
    }
    let common = Packages::from([("common".into(), "std".into())]);
    let mut full = common.clone();
    full.extend((1..MAX_PACKAGES).map(|i| (format!("dep-{i}"), "a".into())));
    let path = |scope: &str, packages: &Packages| {
        select(scope, packages).unwrap().unwrap().path().to_owned()
    };
    let large = path("packages", &full);
    assert_eq!(large, path("packages", &common));
    let variant = |id| {
        let mut other = common.clone();
        other.insert(format!("new-{id}"), "a".into());
        other
    };
    assert_ne!(large, path("packages", &variant(0)));
    let original = path("variants", &common);
    for id in 1..MAX_GRAPHS {
        assert_eq!(path("variants", &variant(id)), original);
    }
    assert_ne!(path("variants", &variant(0)), original);
    assert_eq!(path("variants", &common), original);
    let held = (0..LANES)
        .map(|_| select("busy", &common).unwrap().unwrap())
        .collect::<Vec<_>>();
    assert!(select("busy", &variant(0)).unwrap().is_none());
    let first = held[0].path().to_owned();
    drop(held);
    assert_eq!(path("busy", &variant(0)), first);
}

#[test]
fn oversized_registry_graph_shares_exact_directory() {
    use super::{Mixed, Placement};
    use crate::cache_io::HashWriter;
    use std::fmt::Write as _;
    use terrane_rust_analysis::cargo_graph::{Metadata, MetadataNode, MetadataPackage};

    if crate::private_cache::run() {
        return;
    }
    let home = std::env::home_dir().unwrap();
    let package = |id: &str, source: Option<&str>| MetadataPackage {
        id: id.into(),
        name: id.into(),
        version: "1.0.0".into(),
        source: source.map(str::to_owned),
        manifest_path: home.join(id).join("Cargo.toml"),
        targets: Vec::new(),
        metadata: serde_json::Value::Null,
    };
    let mut metadata = Metadata::default();
    let mut lock = String::new();
    let mut root = MetadataNode::default();
    let source = "registry+https://registry.invalid";
    for index in 0..=MAX_PACKAGES {
        let id = format!("lib{index}");
        let archive = package(&id, Some(source));
        let path = archive.manifest_path.parent().unwrap();
        fs::create_dir(path).unwrap();
        fs::write(path.join(".cargo-ok"), "").unwrap();
        writeln!(
            lock,
            "[[package]]\nname='{id}'\nversion='1.0.0'\nsource='{source}'\nchecksum='{index:064x}'"
        )
        .unwrap();
        metadata.packages.push(archive);
        root.dependencies.push(id.clone());
        metadata.resolve.nodes.push(MetadataNode {
            id,
            ..Default::default()
        });
    }
    metadata.resolve.nodes.push(root);
    metadata
        .packages
        .push(package("terrane_dependency_projection", None));
    let mut directory = |checkout: &str| {
        metadata.resolve.root = Some(checkout.into());
        metadata.resolve.nodes.last_mut().unwrap().id = checkout.into();
        metadata.workspace_root = home.join(checkout);
        let workspace = metadata.packages.last_mut().unwrap();
        workspace.id = checkout.into();
        workspace.manifest_path = metadata.workspace_root.join("Cargo.toml");
        assert!(Placement::registry(&metadata, &lock, b"{}", "host", "rustc").is_none());
        let plan = Mixed::new(&metadata, &lock, b"{}", "host", "rustc", "same", true).unwrap();
        plan.build(&HashWriter::new(), "debug", "same".into(), None)
            .unwrap()
            .directory
    };
    let exact = crate::shared_cache::native_build("same".into())
        .unwrap()
        .directory;
    assert_eq!(directory("first"), exact);
    assert_eq!(directory("second"), exact);
}
