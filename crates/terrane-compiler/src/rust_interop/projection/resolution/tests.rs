use std::fs;
use std::path::Path;

use serde_json::json;

use crate::rust_interop::projection::*;

use super::super::cargo_workspace::DEPENDENCY_LOCK_FILE;
use super::super::test_support::dependency;
use super::*;

#[test]
fn unproven_bounds_decline_functions() {
    let mut dependencies = vec![ProjectedDependency {
        name: "witness".to_owned(),
        native_alias_identities: BTreeMap::new(),
        package: "witness".to_owned(),
        version: "1.0.0".to_owned(),
        items: vec![
            ProjectedItem {
                namespace: "/deps/witness".to_owned(),
                name: "Rejected".to_owned(),
                rust_path: "witness::Rejected".to_owned(),
                docs: None,
                kind: ProjectedKind::Interface(ProjectedInterface {
                    is_unsafe: false,
                    methods: Vec::new(),
                    associated_type: None,
                    supertraits: Vec::new(),
                    send: false,
                    sync: false,
                    requires_drop: false,
                    declined_methods: Vec::new(),
                }),
            },
            ProjectedItem {
                namespace: "/deps/witness".to_owned(),
                name: "Proven".to_owned(),
                rust_path: "witness::Proven".to_owned(),
                docs: None,
                kind: ProjectedKind::Interface(ProjectedInterface {
                    is_unsafe: false,
                    methods: Vec::new(),
                    associated_type: None,
                    supertraits: Vec::new(),
                    send: false,
                    sync: false,
                    requires_drop: false,
                    declined_methods: Vec::new(),
                }),
            },
            ProjectedItem {
                namespace: "/deps/witness".to_owned(),
                name: "rejected_total".to_owned(),
                rust_path: "witness::rejected_total".to_owned(),
                docs: None,
                kind: ProjectedKind::Function(ProjectedFunction {
                    checked_native: false,
                    conditional_factory: None,
                    scoped_await: None,
                    receiver_bounds: Vec::new(),
                    native_owner: None,
                    native_path: None,
                    name: "rejected_total".to_owned(),
                    generic_parameters: Vec::new(),
                    operation_owner_generics: Vec::new(),
                    rust_generic_arguments: Vec::new(),
                    parameters: vec![ProjectedParameter {
                        name: "value".to_owned(),
                        ty: ProjectedType::Generic("T".to_owned()),
                        borrowed: false,
                        borrowed_str: false,
                        borrow_lifetime: None,
                        mutable_borrow: false,
                        generic_parameter: Some("T".to_owned()),
                        generic_bounds: vec!["witness::Rejected".to_owned()],
                        generic_interface: Some("witness::Rejected".to_owned()),
                        associated_type: None,
                    }],
                    result: ProjectedType::Int,
                    destination_result: None,
                    error: None,
                    is_async: false,
                    is_unsafe: false,
                    into_future: false,
                    execution_requirements: None,
                    enum_operation: None,
                    error_optional_depth: 0,
                    chain_role: None,
                    receiver_lifetime: None,
                    receiver: None,
                }),
            },
        ],
        declined: Vec::new(),
        associated_implementations: Vec::new(),
        partial_declines: Vec::new(),
    }];
    let evidence = vec![crate::rust_interop::ImplProbeEvidence {
        question: crate::rust_interop::ImplQuestion {
            label: "witness::Rejected".to_owned(),
            source: "compile_error!(\"witness failure\");".to_owned(),
        },
        answer: crate::rust_interop::ProbeAnswer::No,
    }];

    decline_unproven_projected_interfaces(&mut dependencies, &evidence);
    decline_functions_with_missing_generic_interfaces(&mut dependencies);

    assert_eq!(dependencies[0].items[0].rust_path, "witness::Proven");
    assert_eq!(dependencies[0].declined[0].rust_path, "witness::Rejected");
    assert_eq!(
        dependencies[0].declined[1].rust_path,
        "witness::rejected_total"
    );
}
#[test]
fn dependency_free_outcome_is_recorded() {
    let projection = resolve(std::path::Path::new("."), &[], None).unwrap();
    assert_eq!(
        projection.resolution.outcome,
        ResolutionOutcome::NoDependencies
    );
    assert_eq!(projection.resolution.events, Vec::new());
    assert_eq!(
        projection.content_hash,
        projection_content_hash(&projection).unwrap()
    );
}
#[test]
fn identity_mismatch_rebuilds() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/projection-identity-regression")
        .join(std::process::id().to_string());
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/run/projected-macro-reexport");
    fs::create_dir_all(root.join(".cargo")).unwrap();
    fs::write(
        root.join(".cargo/config.toml"),
        "[patch.crates-io]\nterrane-reexport-facade-witness = { path = \"fixture-registry/terrane-reexport-facade-witness-0.1.0\" }\nterrane-reexport-owner-witness = { path = \"fixture-registry/terrane-reexport-owner-witness-0.1.0\" }\nterrane-generate-api-witness = { path = \"fixture-registry/terrane-generate-api-witness-0.1.0\" }\n",
    )
    .unwrap();
    for package in [
        "terrane-reexport-facade-witness",
        "terrane-reexport-owner-witness",
        "terrane-generate-api-witness",
    ] {
        let source = fixture
            .join("fixture-registry")
            .join(format!("{package}-0.1.0"));
        let destination = root
            .join("fixture-registry")
            .join(format!("{package}-0.1.0"));
        fs::create_dir_all(destination.join("src")).unwrap();
        fs::copy(source.join("Cargo.toml"), destination.join("Cargo.toml")).unwrap();
        fs::copy(source.join("src/lib.rs"), destination.join("src/lib.rs")).unwrap();
    }
    fs::write(
        root.join(DEPENDENCY_LOCK_FILE),
        "version = 4\n\n[[package]]\nname = \"terrane-generate-api-witness\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"terrane-reexport-facade-witness\"\nversion = \"0.1.0\"\ndependencies = [\n \"terrane-reexport-owner-witness\",\n]\n\n[[package]]\nname = \"terrane-reexport-owner-witness\"\nversion = \"0.1.0\"\ndependencies = [\n \"terrane-generate-api-witness\",\n]\n",
    )
    .unwrap();
    let dependencies = [
        "terrane-reexport-facade-witness",
        "terrane-reexport-owner-witness",
    ]
    .map(|name| {
        let mut dependency = dependency(name, name, &[]);
        dependency.version = "=0.1.0".to_owned();
        dependency
    });

    let ready = std::sync::Barrier::new(2);
    let (first, concurrent) = std::thread::scope(|scope| {
        let resolve_cold = || {
            ready.wait();
            resolve(&root, &dependencies, None).unwrap()
        };
        let other = scope.spawn(resolve_cold);
        (resolve_cold(), other.join().unwrap())
    });
    let outcomes = (&first.resolution.outcome, &concurrent.resolution.outcome);
    assert!(
        matches!(
            outcomes,
            (
                ResolutionOutcome::LocalRustdoc,
                ResolutionOutcome::ExactCache
            ) | (
                ResolutionOutcome::ExactCache,
                ResolutionOutcome::LocalRustdoc
            )
        ),
        "{outcomes:?}"
    );
    assert_eq!(first.content_hash, concurrent.content_hash);
    assert!(first.dependencies.iter().any(|dependency| {
        dependency
            .items
            .iter()
            .any(|item| item.name == "GeneratedValue")
    }));
    let cache_path = root.join(".trn/dependencies/projection.json");
    let mut cache: serde_json::Value =
        serde_json::from_slice(&fs::read(&cache_path).unwrap()).unwrap();
    cache["cache_identity"] = json!("stale-projection-identity");
    fs::write(&cache_path, serde_json::to_vec(&cache).unwrap()).unwrap();

    let regenerated = resolve(&root, &dependencies, None).unwrap();
    assert_eq!(
        regenerated.resolution.outcome,
        ResolutionOutcome::LocalRustdoc
    );
    assert!(regenerated.dependencies.iter().any(|dependency| {
        dependency
            .items
            .iter()
            .any(|item| item.name == "GeneratedValue")
    }));
    let cache: serde_json::Value = serde_json::from_slice(&fs::read(&cache_path).unwrap()).unwrap();
    assert_ne!(cache["cache_identity"], "stale-projection-identity");
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn member_cache_replays() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/projection-member-order-regression")
        .join(std::process::id().to_string());
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/run/projected-concrete-trait-operations/fixture-registry/terrane-concrete-selection-witness-0.1.0");
    fs::create_dir_all(root.join(".cargo")).unwrap();
    fs::write(
        root.join(".cargo/config.toml"),
        "[patch.crates-io]\nterrane-concrete-selection-witness = { path = \"fixture-registry/terrane-concrete-selection-witness-0.1.0\" }\n",
    )
    .unwrap();
    let package = "terrane-concrete-selection-witness-0.1.0";
    let destination = root.join("fixture-registry").join(package);
    fs::create_dir_all(destination.join("src")).unwrap();
    fs::copy(fixture.join("Cargo.toml"), destination.join("Cargo.toml")).unwrap();
    fs::copy(fixture.join("src/lib.rs"), destination.join("src/lib.rs")).unwrap();
    fs::write(
        root.join(DEPENDENCY_LOCK_FILE),
        "version = 4\n\n[[package]]\nname = \"terrane-concrete-selection-witness\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    let mut dependency = dependency(
        "terrane-concrete-selection-witness",
        "terrane-concrete-selection-witness",
        &[],
    );
    dependency.version = "=0.1.0".to_owned();
    let dependencies = [dependency];

    let first = resolve(&root, &dependencies, None).unwrap();
    let token = first.dependencies[0]
        .items
        .iter()
        .find(|item| item.name == "Token")
        .unwrap();
    let (ProjectedKind::ForeignType { static_methods, .. }
    | ProjectedKind::Enum { static_methods, .. }) = &token.kind
    else {
        panic!("expected projected native Token")
    };
    assert_eq!(
        static_methods
            .iter()
            .filter(|method| matches!(method.name.as_str(), "create" | "from_str"))
            .map(|method| method.name.as_str())
            .collect::<Vec<_>>(),
        ["create", "from_str"]
    );
    let first_hash = first.content_hash.clone();
    let identity = first.cache_identity.clone();

    let cache_path = root.join(".trn/dependencies/projection.json");
    let mut cache: serde_json::Value =
        serde_json::from_slice(&fs::read(&cache_path).unwrap()).unwrap();
    cache["cache_identity"] = json!("stale-member-order-identity");
    fs::write(&cache_path, serde_json::to_vec(&cache).unwrap()).unwrap();
    let mut rebuilt = resolve(&root, &dependencies, None).unwrap();
    assert_eq!(rebuilt.cache_identity, identity);
    assert_eq!(rebuilt.content_hash, first_hash);
    history::apply_projection_history(&root, &mut rebuilt, None).unwrap();
    let cache: serde_json::Value = serde_json::from_slice(&fs::read(&cache_path).unwrap()).unwrap();
    assert_eq!(cache["content_hash"], first_hash);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn versioned_signature_owners() {
    let root = std::mem::DropGuard::new(batch_fixture_root("signature-owners"), |root| {
        let _ = fs::remove_dir_all(root);
    });
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/run/projected-versioned-trait-defaults");
    crate::fixture::copy_project(&fixture, &root);
    let package = crate::Package::load(&*root).unwrap();
    let project = || resolve(&root, &package.rust_dependencies, None).unwrap();
    let projection = project();
    let witness = "/deps/witness";
    for (view, namespace, ty) in [
        (
            "VisibleDescriptor",
            "/deps/terrane-versioned-trait",
            ProjectedType::Int,
        ),
        ("Descriptor", "/deps/provider-v2", ProjectedType::Bool),
    ] {
        let owner = projection.item(namespace, "Hidden").unwrap();
        let ProjectedKind::ForeignType { fields, .. } = &owner.kind else {
            panic!("expected a native tuple struct");
        };
        assert_eq!(fields[0].ty, ty);
        let path = projection.foreign_rust_path(witness, view).unwrap();
        let (_, fields) = projection.borrowed_struct_view(path).unwrap();
        let extra = fields.iter().find(|field| field.name == "extra").unwrap();
        let ProjectedType::Optional(inner) = &extra.ty else {
            panic!("expected an optional field");
        };
        assert_eq!(inner.rust_type(), owner.rust_path);
    }
    // A unique lookup alone would also return None for two conflicting
    // entries. Inspect the inventory that is actually saved and replayed.
    assert!(
        !projection
            .dependencies
            .iter()
            .flat_map(|dep| &dep.items)
            .any(|item| item.namespace == witness && item.name == "Hidden")
    );
    fs::remove_file(root.join(".trn/dependencies/projection.json")).unwrap();
    let rebuilt = project();
    assert_eq!(rebuilt.content_hash, projection.content_hash);
    assert_eq!(
        rebuilt.native_owner_aliases,
        projection.native_owner_aliases
    );
}

fn write_versioned_factory_fixture(root: &Path) {
    fs::create_dir_all(root.join(".cargo")).unwrap();
    fs::write(
        root.join(".cargo/config.toml"),
        "[source.crates-io]\nreplace-with = 'fixture'\n[source.fixture]\ndirectory = 'vendor'\n",
    )
    .unwrap();
    for (name, version, dependencies, source) in [
        ("identity-owner", "0.1.0", "", "pub struct Value;"),
        (
            "identity-owner",
            "0.2.0",
            "",
            "pub struct Value; pub struct Hidden;",
        ),
        (
            "identity-factories",
            "1.0.0",
            "first = { package = 'identity-owner', version = '=0.1.0' }\n\
             second = { package = 'identity-owner', version = '=0.2.0' }\n",
            "pub fn old_factory() -> first::Value { first::Value }\n\
             pub fn new_factory() -> second::Value { second::Value }\n\
             pub fn hidden_factory() -> second::Hidden { second::Hidden }\n\
             pub type HiddenSuccess<T = second::Hidden> = Result<T, ()>;\n\
             pub fn hidden_alias_factory() -> HiddenSuccess { Ok(second::Hidden) }\n\
             pub type OpaqueFailure<T, E = Box<second::Hidden>> = Result<T, E>;\n\
             pub fn opaque_factory() -> OpaqueFailure<i64> { Ok(42) }\n\
             pub type OldAlias = first::Value;\n\
             pub type NewAlias = second::Value;\n",
        ),
        (
            "identity-facade",
            "1.0.0",
            "first = { package = 'identity-owner', version = '=0.1.0' }\n\
             second = { package = 'identity-owner', version = '=0.2.0' }\n\
             identity-factories = '=1.0.0'\n",
            "#[doc(no_inline)] pub use first::Value as OldValue;\n\
             #[doc(no_inline)] pub use first::Value as OldAgain;\n\
             #[doc(no_inline)] pub use second::Value as NewValue;\n\
             pub fn old() -> OldValue { OldValue }\n\
             pub fn new() -> NewValue { NewValue }\n\
             pub trait Extra { fn extra(&self) -> i64 { 7 } }\n\
             impl Extra for first::Value {}\n\
             pub struct NestedDescriptor<'a> { pub label: &'a str, pub extra: Option<Vec<second::Hidden>> }\n\
             pub struct VisibleDescriptor<'a> { pub label: &'a str, pub extra: Option<Vec<first::Value>> }\n\
             pub struct OwnedDescriptor { pub extra: Option<second::Hidden> }\n\
             impl OwnedDescriptor { pub fn new() -> Self { Self { extra: None } } }\n\
             #[doc(no_inline)] pub use identity_factories::{hidden_alias_factory, hidden_factory, new_factory, old_factory, opaque_factory, NewAlias, OldAlias};\n",
        ),
    ] {
        let package = root.join("vendor").join(format!("{name}-{version}"));
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!(
                "[package]\nname = '{name}'\nversion = '{version}'\nedition = '2024'\n\
                 [dependencies]\n{dependencies}"
            ),
        )
        .unwrap();
        fs::write(package.join("src/lib.rs"), source).unwrap();
        fs::write(
            package.join(".cargo-checksum.json"),
            r#"{"files":{},"package":null}"#,
        )
        .unwrap();
    }
}

#[test]
fn reexported_owner_is_version_exact() {
    let root = std::mem::DropGuard::new(batch_fixture_root("owner-versions"), |root| {
        let _ = fs::remove_dir_all(root);
    });
    write_versioned_factory_fixture(&root);
    let projection = resolve(
        &root,
        &[dependency("identity-facade", "identity-facade", &[])],
        None,
    )
    .unwrap();
    let native = |namespace, name| {
        projection.canonical_native_type(projection.foreign_rust_path(namespace, name).unwrap())
    };
    let facade = "/deps/identity-facade";
    assert_ne!(
        projection.foreign_rust_path(facade, "OldAgain"),
        projection.foreign_rust_path(facade, "OldValue")
    );
    assert_eq!(native(facade, "OldValue"), native(facade, "OldAgain"));
    assert_ne!(native(facade, "NewValue"), native(facade, "OldValue"));
    for (function, owner) in [
        ("old", "OldValue"),
        ("new", "NewValue"),
        ("old_factory", "OldValue"),
        ("new_factory", "NewValue"),
    ] {
        let item = projection
            .item(facade, function)
            .unwrap_or_else(|| panic!("missing projected {function}"));
        let ProjectedKind::Function(function) = &item.kind else {
            panic!("expected a projected function");
        };
        let result = function.result.rust_type();
        assert_eq!(
            projection.canonical_native_type(&result),
            native(facade, owner)
        );
    }
    for (alias, owner) in [("OldAlias", "OldValue"), ("NewAlias", "NewValue")] {
        let alias_path = projection.foreign_rust_path(facade, alias).unwrap();
        let target = projection
            .canonical_native_alias(&ProjectedType::Foreign {
                rust_path: alias_path.to_owned(),
                base_rust_path: alias_path.to_owned(),
                arguments: Vec::new(),
                name: alias.to_owned(),
            })
            .unwrap();
        assert_eq!(
            projection.canonical_native_type(&target.rust_type()),
            native(facade, owner)
        );
    }
    for hidden in ["hidden_factory", "hidden_alias_factory"] {
        assert!(projection.item(facade, hidden).is_none());
        assert!(projection.dependencies[0].declined.iter().any(|item| {
            item.rust_path == format!("identity_facade::{hidden}")
                && item
                    .reason
                    .contains("without a proven public package binding")
        }));
    }
    let ProjectedKind::Function(opaque) = &projection.item(facade, "opaque_factory").unwrap().kind
    else {
        panic!("expected a projected opaque-error function");
    };
    assert_eq!(opaque.result, ProjectedType::Int);
    assert_eq!(opaque.error.as_deref(), Some("Error"));
    assert!(
        projection
            .native_method_slot(facade, "OldValue", None, "extra", false, false)
            .is_some()
    );
    assert!(
        projection
            .native_method_slot(facade, "NewValue", None, "extra", false, false)
            .is_none()
    );
    assert_versioned_descriptor_views(&projection, facade);
}

fn assert_versioned_descriptor_views(projection: &Projection, facade: &str) {
    assert!(projection.item(facade, "NestedDescriptor").is_none());
    assert!(
        projection.dependencies[0].declined.iter().any(|item| {
            item.rust_path == "identity_facade::NestedDescriptor"
                && item
                    .reason
                    .contains("field `extra` has no proven public package binding")
        }),
        "{:?}",
        projection.dependencies[0].declined,
    );

    let visible = projection
        .foreign_rust_path(facade, "VisibleDescriptor")
        .unwrap();
    let (_, fields) = projection.borrowed_struct_view(visible).unwrap();
    assert!(
        fields.iter().any(|field| {
            field.name == "extra" && matches!(field.ty, ProjectedType::Optional(_))
        })
    );

    let owned = projection.item(facade, "OwnedDescriptor").unwrap();
    let ProjectedKind::ForeignType { fields, .. } = &owned.kind else {
        panic!("expected an opaque native type");
    };
    assert_eq!(fields, &[]);
    assert!(
        projection
            .native_method_slot(facade, "OwnedDescriptor", None, "new", true, false)
            .is_some()
    );
}

fn publication_fixture(root: &std::path::Path) {
    for (name, manifest, source) in [
        (
            "replay-owner",
            "[package]\nname = \"replay-owner\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            "pub struct Value;\n",
        ),
        (
            "replay-witness",
            "[package]\nname = \"replay-witness\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nreplay-owner = \"=0.1.0\"\n",
            "pub trait Extra { fn zeta(&self) -> i64 { 2 } fn alpha(&self) -> i64 { 1 } }\nimpl Extra for replay_owner::Value {}\n",
        ),
    ] {
        let crate_root = root.join("fixture-registry").join(format!("{name}-0.1.0"));
        fs::create_dir_all(crate_root.join("src")).unwrap();
        fs::write(crate_root.join("Cargo.toml"), manifest).unwrap();
        fs::write(crate_root.join("src/lib.rs"), source).unwrap();
    }
    fs::create_dir_all(root.join(".cargo")).unwrap();
    fs::write(
        root.join(".cargo/config.toml"),
        "[patch.crates-io]\nreplay-owner = { path = \"fixture-registry/replay-owner-0.1.0\" }\nreplay-witness = { path = \"fixture-registry/replay-witness-0.1.0\" }\n",
    )
    .unwrap();
    fs::write(
        root.join(DEPENDENCY_LOCK_FILE),
        "version = 4\n\n[[package]]\nname = \"replay-owner\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"replay-witness\"\nversion = \"0.1.0\"\ndependencies = [\n \"replay-owner\",\n]\n",
    )
    .unwrap();
}

#[test]
fn publication_replays() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/projection-publication-regression")
        .join(std::process::id().to_string());
    publication_fixture(&root);
    let mut owner = dependency("replay-owner", "replay-owner", &[]);
    owner.version = "=0.1.0".to_owned();
    let mut witness = dependency("replay-witness", "replay-witness", &[]);
    witness.version = "=0.1.0".to_owned();
    let dependencies = [owner, witness];
    let assert_recovered = |projection: &Projection| {
        let value = projection
            .dependencies
            .iter()
            .find(|dependency| dependency.name == "replay-owner")
            .unwrap()
            .items
            .iter()
            .find(|item| item.name == "Value")
            .unwrap();
        let ProjectedKind::ForeignType { methods, .. } = &value.kind else {
            panic!("expected projected replay owner");
        };
        assert_eq!(
            methods
                .iter()
                .filter(|method| matches!(method.name.as_str(), "alpha" | "zeta"))
                .map(|method| method.name.as_str())
                .collect::<Vec<_>>(),
            ["alpha", "zeta"]
        );
    };
    let first = resolve(&root, &dependencies, None).unwrap();
    assert_recovered(&first);
    let published_path = root.join(".trn/dependencies/projection.json");
    let read_published =
        || serde_json::from_slice::<Projection>(&fs::read(&published_path).unwrap()).unwrap();
    let mut published = read_published();
    assert_recovered(&published);
    assert_eq!(published.content_hash, first.content_hash);
    published.cache_identity = "stale-publication-identity".to_owned();
    fs::write(&published_path, serde_json::to_vec(&published).unwrap()).unwrap();
    let rebuilt = resolve(&root, &dependencies, None).unwrap();
    assert_eq!(rebuilt.resolution.outcome, ResolutionOutcome::LocalRustdoc);
    assert_recovered(&rebuilt);
    let republished = read_published();
    assert_recovered(&republished);
    assert_eq!(republished.content_hash, first.content_hash);
    let mut changed = rebuilt.clone();
    let method = changed
        .dependencies
        .iter_mut()
        .find(|dependency| dependency.name == "replay-owner")
        .unwrap()
        .items
        .iter_mut()
        .find(|item| item.name == "Value")
        .and_then(|item| match &mut item.kind {
            ProjectedKind::ForeignType { methods, .. } => {
                methods.iter_mut().find(|method| method.name == "alpha")
            }
            _ => None,
        })
        .unwrap();
    method.result = ProjectedType::Bool;
    assert_ne!(
        projection_content_hash(&rebuilt).unwrap(),
        projection_content_hash(&changed).unwrap()
    );
    fs::remove_dir_all(root).unwrap();
}

fn filtered_publication_fixture(root: &Path) {
    // A vendored crates.io source gives the private owner a registry identity
    // without depending on the network or the machine's Cargo cache.
    fs::create_dir_all(root.join(".cargo")).unwrap();
    fs::write(
        root.join(".cargo/config.toml"),
        "[source.crates-io]\nreplace-with = 'fixture'\n[source.fixture]\ndirectory = 'vendor'\n",
    )
    .unwrap();
    fs::write(root.join(DEPENDENCY_LOCK_FILE), "version = 4\n").unwrap();
    for (name, version, dependencies, source) in [
        ("publication-owner", "0.1.0", "", "pub struct Value;\n"),
        (
            "publication-provider",
            "0.1.0",
            "publication-owner = '=0.1.0'\n",
            "pub fn inspect(_: publication_owner::Value) -> i64 { 1 }\n\
             pub fn obsolete() -> i64 { 2 }\n\
             pub fn stable() -> i64 { 3 }\n",
        ),
        (
            "publication-facade",
            "0.1.0",
            "publication-provider = '=0.1.0'\n",
            "#[doc(no_inline)] pub use publication_provider::{inspect, obsolete, stable};\n",
        ),
        (
            "publication-facade",
            "0.2.0",
            "publication-provider = '=0.1.0'\n",
            "#[doc(no_inline)] pub use publication_provider::{inspect, stable};\n",
        ),
    ] {
        let package = root.join("vendor").join(format!("{name}-{version}"));
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!(
                "[package]\nname = '{name}'\nversion = '{version}'\nedition = '2024'\n\
                 [dependencies]\n{dependencies}"
            ),
        )
        .unwrap();
        fs::write(package.join("src/lib.rs"), source).unwrap();
        fs::write(
            package.join(".cargo-checksum.json"),
            r#"{"files":{},"package":null}"#,
        )
        .unwrap();
    }
}

#[test]
fn promoted_owner_reuse() {
    use crate::rust_interop::{BoundQuestion, ProbeAnswer};
    use crate::shared_cache::{Maintenance, maintain};

    if crate::private_cache::run() {
        return;
    }
    let root = std::env::home_dir().unwrap().join("promotion");
    filtered_publication_fixture(&root);
    let source = root.join("vendor/publication-facade-0.1.0/src/lib.rs");
    // A concrete nominal forces producer proofs before the hidden owner's
    // direct alias exists in the generated manifest.
    fs::write(
        &source,
        fs::read_to_string(&source).unwrap() + "pub struct Visible;\n",
    )
    .unwrap();
    let mut facade = dependency("publication-facade", "publication-facade", &[]);
    facade.version = "=0.1.0".to_owned();
    crate::with_compilation_cache(|| {
        let projection = resolve(&root, &[facade], None).unwrap();
        let workspace = root.join(".trn/dependencies");
        let key = super::super::cargo_workspace::proof_key(&workspace, "oracle.json").unwrap();
        let slot = crate::shared_cache::directory(crate::shared_cache::Kind::Proof, &key).unwrap();
        assert!(slot.join("oracle.json").is_file());
        let owner = projection
            .bound_dependencies
            .iter()
            .find(|edge| edge.package == "publication-owner")
            .unwrap();
        let entries = || maintain(Maintenance::Info).unwrap().usage["native"].0;
        let before = entries();
        let report = projection
            .program_oracle(&workspace)
            .prove_bounds(&[BoundQuestion {
                rust_type: format!("{}::Value", owner.name.replace('-', "_")),
                rust_bound: "Copy".to_owned(),
                inferred_parameters: Vec::new(),
            }])
            .unwrap();
        assert_eq!(report.evidence[0].answer, ProbeAnswer::No);
        assert_eq!(report.compiled_probe_count, 1);
        assert_eq!(entries(), before);
    });
}

#[test]
fn filtered_keeps_graph_and_history() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/projection-filtered-publication-regression")
        .join(std::process::id().to_string());
    // A killed test process can leave projection caches behind for a reused PID.
    match fs::remove_dir_all(&root) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("cannot reset fixture {}: {error}", root.display()),
    }
    filtered_publication_fixture(&root);
    let lock_path = root.join(DEPENDENCY_LOCK_FILE);
    let workspace_lock = root.join(".trn/dependencies/Cargo.lock");
    let history_path = root.join(".trn/projection-cache.json");
    let mut facade = dependency("publication-facade", "publication-facade", &[]);
    let namespace = "/deps/publication-facade";
    let demands = BTreeSet::from([(namespace.to_owned(), "stable".to_owned())]);
    let member_names = |projection: &Projection| {
        projection.dependencies[0]
            .items
            .iter()
            .map(|item| item.name.clone())
            .collect::<BTreeSet<_>>()
    };

    for (version, expected_removed) in [
        ("0.1.0", vec![]),
        (
            "0.2.0",
            vec![RemovedItem {
                namespace: namespace.to_owned(),
                name: "obsolete".to_owned(),
                previous_version: "0.1.0".to_owned(),
                current_version: "0.2.0".to_owned(),
            }],
        ),
    ] {
        facade.version = format!("={version}");
        let dependencies = std::slice::from_ref(&facade);
        let full = resolve(&root, dependencies, None).unwrap();
        let mut expected_members = BTreeSet::from(["inspect".to_owned(), "stable".to_owned()]);
        if version == "0.1.0" {
            expected_members.insert("obsolete".to_owned());
        }
        assert_eq!(member_names(&full), expected_members);
        assert_eq!(full.bound_dependencies.len(), 1);
        assert_eq!(full.bound_dependencies[0].package, "publication-owner");
        assert_eq!(full.removed, expected_removed);
        let complete_lock = fs::read(&lock_path).unwrap();
        assert_eq!(fs::read(&workspace_lock).unwrap(), complete_lock);
        let complete_history = fs::read(&history_path).unwrap();

        // Both filtered paths produce a narrower workspace graph. Neither can
        // replace the package's complete graph or make omissions into removals.
        for outcome in [
            ResolutionOutcome::LocalRustdoc,
            ResolutionOutcome::ExactCache,
        ] {
            let narrow = resolve(&root, dependencies, Some(&demands)).unwrap();
            assert_eq!(narrow.resolution.outcome, outcome);
            assert_eq!(member_names(&narrow), BTreeSet::from(["stable".to_owned()]));
            assert_eq!(narrow.bound_dependencies, []);
            assert_ne!(fs::read(&workspace_lock).unwrap(), complete_lock);
            assert_eq!(fs::read(&lock_path).unwrap(), complete_lock, "{outcome:?}");
            assert_eq!(
                fs::read(&history_path).unwrap(),
                complete_history,
                "{outcome:?}"
            );
        }
    }
    fs::remove_dir_all(root).unwrap();
}

fn batch_fixture_root(name: &str) -> std::path::PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(format!(
            "projection-batch-{name}-{}-{nonce}",
            std::process::id()
        ))
}

#[test]
fn rejects_json_before_fetch() {
    let root = std::mem::DropGuard::new(batch_fixture_root("json-target"), |root| {
        let _ = fs::remove_dir_all(root);
    });
    let dependencies = [dependency("not-fetched", "not-fetched", &[])];
    let error = terrane_rust_analysis::with_cargo_target("targets/custom.json", || {
        resolve(&root, &dependencies, None).unwrap_err()
    });
    assert!(
        error
            .message
            .contains("JSON target specifications are not supported for dependency projection"),
        "{error:?}"
    );
    assert!(error.message.contains("`targets/custom.json`"));
}

#[test]
fn shared_replay_across_processes() {
    const CHILD: &str = "TERRANE_TEST_SHARED_PROJECTION";
    if let Some(case) = std::env::var_os(CHILD) {
        let case = std::path::PathBuf::from(case);
        let mut owner = dependency("replay-owner", "replay-owner", &[]);
        owner.version = "=0.1.0".to_owned();
        let dependencies = [owner];
        let replay = || {
            let projection = resolve(&case, &dependencies, None).unwrap();
            assert!(projection.item("/deps/replay-owner", "Value").is_some());
            if case.ends_with("first") {
                assert_eq!(
                    projection.resolution.outcome,
                    ResolutionOutcome::LocalRustdoc
                );
                return;
            }
            assert_eq!(projection.resolution.outcome, ResolutionOutcome::ExactCache);
            let root = case.parent().unwrap();
            let cache = ".trn/dependencies/projection.ref";
            let original = fs::read(root.join("first").join(cache)).unwrap();
            assert_eq!(fs::read(case.join(cache)).unwrap(), original);
            assert_eq!(
                fs::read(case.join(DEPENDENCY_LOCK_FILE)).unwrap(),
                fs::read(root.join("first").join(DEPENDENCY_LOCK_FILE)).unwrap()
            );
            let workspace = case.join(".trn/dependencies");
            assert!(!workspace.join("projection.json").exists());
            let path = referenced_payload(&workspace);
            assert_eq!(
                path,
                referenced_payload(&root.join("first/.trn/dependencies"))
            );
            if case.ends_with("worker") {
                return;
            }
            let payload = fs::read(&path).unwrap();
            let mut damaged: serde_json::Value =
                serde_json::from_slice(&payload[..payload.len() - 32]).unwrap();
            damaged["content_hash"] = json!("damaged");
            fs::write(
                workspace.join("projection.json"),
                serde_json::to_vec(&damaged).unwrap(),
            )
            .unwrap();
            let error = resolve(&case, &dependencies, None).unwrap_err();
            assert!(
                error.message.contains("failed its content hash"),
                "{error:?}"
            );
            assert_eq!(fs::read(root.join("first").join(cache)).unwrap(), original);
            assert_eq!(fs::read(path).unwrap(), payload);
            fs::write(
                root.join("fixture-registry/replay-owner-0.1.0/src/lib.rs"),
                "pub struct Changed;\n",
            )
            .unwrap();
            let changed = resolve(&case, &dependencies, None).unwrap();
            assert_eq!(changed.resolution.outcome, ResolutionOutcome::LocalRustdoc);
            assert!(changed.item("/deps/replay-owner", "Changed").is_some());
            assert!(changed.item("/deps/replay-owner", "Value").is_none());
            assert!(changed.removed.iter().any(|item| item.name == "Value"));
        };
        // The producer and a second worker have independent thread-local
        // batches. A build must be able to consume the same artifact too.
        if case.ends_with("second") {
            crate::with_compilation_cache(replay);
        } else {
            crate::with_shared_check_batch(replay);
        }
        return;
    }
    let root = std::mem::DropGuard::new(batch_fixture_root("shared"), |root| {
        let _ = fs::remove_dir_all(root);
    });
    publication_fixture(&root);
    for name in ["first", "worker", "second"] {
        let case = root.join(name);
        fs::create_dir_all(&case).unwrap();
        fs::copy(
            root.join(DEPENDENCY_LOCK_FILE),
            case.join(DEPENDENCY_LOCK_FILE),
        )
        .unwrap();
        let output =
            crate::private_cache::cache_command::isolated(std::env::current_exe().unwrap(), &root)
                .args(["--exact", std::thread::current().name().unwrap()])
                .env(CHILD, &case)
                .output()
                .unwrap();
        assert!(
            output.status.success() && case.join(".trn/dependencies/projection.ref").is_file(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn managed_publication_recovers() {
    use sha2::Digest as _;
    if crate::private_cache::run() {
        return;
    }
    let root = std::mem::DropGuard::new(batch_fixture_root("recovery"), |root| {
        let _ = fs::remove_dir_all(root);
    });
    publication_fixture(&root);
    let mut owner = dependency("replay-owner", "replay-owner", &[]);
    owner.version = "=0.1.0".to_owned();
    let dependencies = [owner];
    let resolve = || resolve(&root, &dependencies, None);
    let workspace = root.join(".trn/dependencies");
    let reference = workspace.join("projection.ref");
    let history = root.join(".trn/projection-cache.json");
    crate::with_shared_check_batch(|| {
        let first = resolve().unwrap();
        let lock = fs::read(root.join(DEPENDENCY_LOCK_FILE)).unwrap();
        let expected = fs::read(&reference).unwrap();
        let path = referenced_payload(&workspace);
        let mut obsolete: serde_json::Value = serde_json::from_slice(&expected).unwrap();
        obsolete["projection_schema"] = json!("obsolete");
        fs::write(&reference, serde_json::to_vec(&obsolete).unwrap()).unwrap();
        assert!(artifact_fingerprint(&workspace).is_none());
        assert_eq!(
            resolve().unwrap().resolution.outcome,
            ResolutionOutcome::ExactCache
        );
        assert_eq!(fs::read(&reference).unwrap(), expected);
        let verified = artifact_fingerprint(&workspace).unwrap();
        fs::write(&reference, b"partial").unwrap();
        assert!(artifact_fingerprint(&workspace).is_none());
        let hit = resolve().unwrap();
        assert_eq!(hit.resolution.outcome, ResolutionOutcome::ExactCache);
        assert_eq!(fs::read(&reference).unwrap(), expected);
        assert_eq!(artifact_fingerprint(&workspace).unwrap(), verified);

        // Neither a batch hit nor a plausible local file can fill a lost
        // managed entry. Make this file semantically different but self-consistent.
        let bytes = fs::read(&path).unwrap();
        let mut forged: Projection = serde_json::from_slice(&bytes[..bytes.len() - 32]).unwrap();
        forged.dependencies[0].items.clear();
        forged.content_hash = projection_content_hash(&forged).unwrap();
        let local = workspace.join("projection.json");
        fs::write(&local, serde_json::to_vec(&forged).unwrap()).unwrap();
        fs::remove_file(&path).unwrap();
        fs::write(
            path.with_file_name(".projection.bin.1.0.tmp"),
            b"incomplete",
        )
        .unwrap();
        fs::remove_file(&history).unwrap();
        fs::create_dir(&history).unwrap();
        let error = resolve().unwrap_err();
        assert!(
            error
                .message
                .contains("cannot read disposable projection history"),
            "{error:?}"
        );
        assert!(!path.exists(), "a rejected producer published its payload");
        fs::remove_dir(&history).unwrap();
        let rebuilt = resolve().unwrap();
        assert_eq!(rebuilt.resolution.outcome, ResolutionOutcome::LocalRustdoc);
        assert_eq!(rebuilt.content_hash, first.content_hash);
        assert!(rebuilt.item("/deps/replay-owner", "Value").is_some());
        assert!(!local.exists());

        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        let error = resolve().unwrap_err();
        assert!(
            error.message.contains("cannot read dependency projection"),
            "{error:?}"
        );
        fs::remove_dir(&path).unwrap();
        let mut stale: serde_json::Value =
            serde_json::from_slice(&bytes[..bytes.len() - 32]).unwrap();
        stale["cache_identity"] = json!("stale");
        let mut stale = serde_json::to_vec(&stale).unwrap();
        stale.extend_from_slice(&sha2::Sha256::digest(&stale));
        for invalid in [b"truncated".as_slice(), &bytes[1..], &stale] {
            fs::write(&path, invalid).unwrap();
            assert!(artifact_fingerprint(&workspace).is_none());
            let recovered = resolve().unwrap();
            assert_eq!(
                recovered.resolution.outcome,
                ResolutionOutcome::LocalRustdoc
            );
            assert_eq!(recovered.content_hash, first.content_hash);
            assert_eq!(fs::read(root.join(DEPENDENCY_LOCK_FILE)).unwrap(), lock);
            assert_eq!(artifact_fingerprint(&workspace).unwrap(), verified);
        }
    });
}

#[test]
fn batch_isolates_root_state() {
    let cleanup = std::mem::DropGuard::new(batch_fixture_root("isolation"), |root| {
        let _ = fs::remove_dir_all(root);
    });
    publication_fixture(cleanup.as_path());
    let first = cleanup.join("first");
    let second = cleanup.join("second");
    let stale = cleanup.join("stale");
    let changed = cleanup.join("changed");
    for case in [&first, &second, &stale, &changed] {
        fs::create_dir_all(case).unwrap();
        fs::copy(
            cleanup.join(DEPENDENCY_LOCK_FILE),
            case.join(DEPENDENCY_LOCK_FILE),
        )
        .unwrap();
    }
    let mut owner = dependency("replay-owner", "replay-owner", &[]);
    owner.version = "=0.1.0".to_owned();
    let dependencies = [owner];
    let cache = |case: &Path| case.join(".trn/dependencies/projection.json");

    crate::with_check_batch(|| {
        let generated = resolve(&first, &dependencies, None).unwrap();
        assert_eq!(
            generated.resolution.outcome,
            ResolutionOutcome::LocalRustdoc
        );
        let mut prior = generated.clone();
        prior.cache_identity = "prior-projection".to_owned();
        prior.dependencies[0]
            .items
            .push(super::super::test_support::projected_function_item(
                "/deps/replay-owner",
                "former",
                "replay_owner::former",
            ));
        history::apply_projection_history(&second, &mut prior, None).unwrap();
        let replay = resolve(&second, &dependencies, None).unwrap();
        assert_eq!(replay.resolution.outcome, ResolutionOutcome::ExactCache);
        assert_eq!(replay.source, generated.source);
        assert_eq!(replay.content_hash, generated.content_hash);
        assert_eq!(replay.removed.len(), 1);
        assert_eq!(replay.removed[0].name, "former");
        assert_eq!(generated.removed, []);
        assert_eq!(
            fs::read(cache(&first)).unwrap(),
            fs::read(cache(&second)).unwrap()
        );
        assert_eq!(
            fs::read(second.join(DEPENDENCY_LOCK_FILE)).unwrap(),
            fs::read(second.join(".trn/dependencies/Cargo.lock")).unwrap(),
        );
        let warm = resolve(&second, &dependencies, None).unwrap();
        assert_eq!(warm.removed, replay.removed);

        let mut stale_artifact: serde_json::Value =
            serde_json::from_slice(&fs::read(cache(&first)).unwrap()).unwrap();
        stale_artifact["cache_identity"] = json!("prior-projection");
        fs::create_dir_all(cache(&stale).parent().unwrap()).unwrap();
        fs::write(cache(&stale), serde_json::to_vec(&stale_artifact).unwrap()).unwrap();
        let refreshed = resolve(&stale, &dependencies, None).unwrap();
        assert_eq!(refreshed.resolution.outcome, ResolutionOutcome::ExactCache);
        assert_eq!(refreshed.removed, []);
        assert_eq!(
            fs::read(cache(&stale)).unwrap(),
            fs::read(cache(&first)).unwrap()
        );

        let mut damaged: serde_json::Value =
            serde_json::from_slice(&fs::read(cache(&second)).unwrap()).unwrap();
        damaged["content_hash"] = json!("damaged");
        fs::write(cache(&second), serde_json::to_vec(&damaged).unwrap()).unwrap();
        let error = resolve(&second, &dependencies, None).unwrap_err();
        assert!(
            error.message.contains("failed its content hash"),
            "{error:?}"
        );

        fs::write(second.join(DEPENDENCY_LOCK_FILE), "invalid Cargo lock").unwrap();
        let error = resolve(&second, &dependencies, None).unwrap_err();
        assert!(
            error.message.contains("Cargo dependency projection failed")
                && error.message.contains("Cargo.lock"),
            "{error:?}"
        );

        fs::write(
            cleanup.join("fixture-registry/replay-owner-0.1.0/src/lib.rs"),
            "pub struct Changed;\n",
        )
        .unwrap();
        let rebuilt = resolve(&changed, &dependencies, None).unwrap();
        assert_ne!(rebuilt.cache_identity, generated.cache_identity);
        assert!(rebuilt.item("/deps/replay-owner", "Changed").is_some());
        assert!(rebuilt.item("/deps/replay-owner", "Value").is_none());
    });
}

#[test]
fn batch_isolates_path_inputs() {
    let cleanup = std::mem::DropGuard::new(batch_fixture_root("path"), |root| {
        let _ = fs::remove_dir_all(root);
    });
    let first = cleanup.join("first");
    let second = cleanup.join("second");
    publication_fixture(&first);
    publication_fixture(&second);
    fs::write(
        second.join("fixture-registry/replay-owner-0.1.0/src/lib.rs"),
        "pub struct Other;\n",
    )
    .unwrap();
    let mut owner = dependency("replay-owner", "replay-owner", &[]);
    owner.version = "=0.1.0".to_owned();
    let dependencies = [owner];

    crate::with_check_batch(|| {
        let generated = resolve(&first, &dependencies, None).unwrap();
        assert_eq!(
            generated.resolution.outcome,
            ResolutionOutcome::LocalRustdoc
        );
        assert!(generated.item("/deps/replay-owner", "Value").is_some());

        let other = resolve(&second, &dependencies, None).unwrap();
        assert_eq!(other.resolution.outcome, ResolutionOutcome::LocalRustdoc);
        assert_ne!(generated.cache_identity, other.cache_identity);
        assert!(other.item("/deps/replay-owner", "Other").is_some());
        assert!(other.item("/deps/replay-owner", "Value").is_none());

        // A real path in one graph must not be deemed covered by a fingerprint
        // of the other, even though the two graphs resolve the same package name/version.
        let first_workspace = first.join(".trn/dependencies");
        let second_workspace = second.join(".trn/dependencies");
        let metadata = resolved_dependency_metadata(&first_workspace).unwrap();
        let first_inputs = crate::cache_identity::local_rust_inputs(&first_workspace).unwrap();
        let second_inputs = crate::cache_identity::local_rust_inputs(&second_workspace).unwrap();
        assert!(can_share_generated(&metadata, &first_inputs));
        assert!(!can_share_generated(&metadata, &second_inputs));
    });
}

#[test]
fn batch_isolates_build_scripts() {
    if crate::private_cache::run() {
        return;
    }
    let cleanup = std::mem::DropGuard::new(batch_fixture_root("build-script"), |root| {
        let _ = fs::remove_dir_all(root);
    });
    publication_fixture(cleanup.as_path());
    fs::write(
        cleanup.join("fixture-registry/replay-owner-0.1.0/build.rs"),
        "fn main() {}\n",
    )
    .unwrap();
    let [first, second] = ["first", "second"].map(|name| {
        let case = cleanup.join(name);
        fs::create_dir_all(&case).unwrap();
        fs::copy(
            cleanup.join(DEPENDENCY_LOCK_FILE),
            case.join(DEPENDENCY_LOCK_FILE),
        )
        .unwrap();
        case
    });
    let mut owner = dependency("replay-owner", "replay-owner", &[]);
    owner.version = "=0.1.0".to_owned();
    let dependencies = [owner];

    crate::with_shared_check_batch(|| {
        let generated = resolve(&first, &dependencies, None).unwrap();
        assert_eq!(
            generated.resolution.outcome,
            ResolutionOutcome::LocalRustdoc
        );
        let rebuilt = resolve(&second, &dependencies, None).unwrap();
        assert_eq!(rebuilt.cache_identity, generated.cache_identity);
        assert_eq!(rebuilt.resolution.outcome, ResolutionOutcome::LocalRustdoc);
        let first_payload = referenced_payload(&first.join(".trn/dependencies"));
        let second_payload = referenced_payload(&second.join(".trn/dependencies"));
        assert_ne!(first_payload, second_payload);
        assert_eq!(
            resolve(&second, &dependencies, None)
                .unwrap()
                .resolution
                .outcome,
            ResolutionOutcome::ExactCache
        );
    });
}

fn future_batch_fixture(root: &Path) {
    fs::create_dir_all(root.join(".cargo")).unwrap();
    fs::write(
        root.join(".cargo/config.toml"),
        "[source.crates-io]\nreplace-with = 'fixture'\n[source.fixture]\ndirectory = 'vendor'\n",
    )
    .unwrap();
    for (name, dependencies, source) in [
        (
            "batch-third",
            "",
            "pub mod marker { #[derive(Debug)] pub struct Third; }\n",
        ),
        (
            "batch-keys",
            "batch-third = '=1.0.0'\n",
            "pub mod keys {\n\
                 #[derive(Debug)] pub struct First;\n\
                 #[derive(Debug)] pub struct Second;\n\
                 #[derive(Debug)] pub struct Unused;\n\
                 pub struct PeerGate<T>(T);\n\
                 impl<T: std::fmt::Debug> std::future::IntoFuture for PeerGate<T> {\n\
                     type Output = i64;\n\
                     type IntoFuture = std::future::Ready<i64>;\n\
                     fn into_future(self) -> Self::IntoFuture { std::future::ready(9) }\n\
                 }\n\
                 pub fn supplied() -> PeerGate<batch_third::marker::Third> {\n\
                     PeerGate(batch_third::marker::Third)\n\
                 }\n\
             }\n",
        ),
        (
            "batch-facade",
            "batch-keys = '=1.0.0'\nbatch-third = '=1.0.0'\n",
            "#![cfg_attr(doc, feature(allocator_ext))]\n\
             use std::future::{IntoFuture, Ready, ready};\n\
             #[doc(no_inline)] pub use batch_keys::keys;\n\
             #[doc(no_inline)] pub use batch_keys::keys::supplied;\n\
             #[doc(no_inline)] pub use batch_third::marker;\n\
             pub struct Gate<T>(T);\n\
             impl<T: std::fmt::Debug> IntoFuture for Gate<T> {\n\
                 type Output = i64;\n\
                 type IntoFuture = Ready<i64>;\n\
                 fn into_future(self) -> Self::IntoFuture { ready(7) }\n\
             }\n\
             pub fn first() -> Gate<keys::First> { Gate(keys::First) }\n\
             pub fn same() -> Gate<keys::First> { Gate(keys::First) }\n\
             pub fn deque() -> Gate<std::collections::VecDeque<i64>> { Gate([17].into()) }\n\
             pub fn utf8_error() -> Gate<std::string::FromUtf8Error> {\n\
                 Gate(String::from_utf8(vec![255]).unwrap_err())\n\
             }\n\
             pub fn second() -> Gate<keys::Second> { Gate(keys::Second) }\n\
             pub fn unused() -> Gate<keys::Unused> { Gate(keys::Unused) }\n\
             pub struct NoDebug;\n\
             pub fn sync() -> Gate<NoDebug> { Gate(NoDebug) }\n\
             pub struct Methods;\n\
             impl Methods {\n\
                 pub fn step(&self) -> Gate<keys::Second> { Gate(keys::Second) }\n\
             }\n\
             pub fn methods() -> Methods { Methods }\n\
             #[derive(Debug)] struct Private;\n\
             pub fn hidden() -> Gate<Private> { Gate(Private) }\n\
             #[cfg(doc)] pub struct Documented;\n\
             #[cfg(not(doc))] #[derive(Debug)] struct Documented;\n\
             pub fn documented_hidden() -> Gate<Documented> { Gate(Documented) }\n\
             #[cfg(doc)] pub mod doc_only { pub struct Marker; }\n\
             #[cfg(doc)] pub fn documented_module() -> Gate<doc_only::Marker> { Gate(doc_only::Marker) }\n\
             // Global is stable by itself, but specifying it for VecDeque requires allocator_ext.\n\
             #[cfg(doc)] pub fn documented_allocator() -> Gate<std::collections::VecDeque<i64, std::alloc::Global>> {\n\
                 Gate(std::collections::VecDeque::new_in(std::alloc::Global))\n\
             }\n",
        ),
    ] {
        let package = root.join("vendor").join(format!("{name}-1.0.0"));
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!(
                "[package]\nname = '{name}'\nversion = '1.0.0'\nedition = '2024'\n\
                 [dependencies]\n{dependencies}"
            ),
        )
        .unwrap();
        fs::write(package.join("src/lib.rs"), source).unwrap();
        fs::write(
            package.join(".cargo-checksum.json"),
            r#"{"files":{},"package":null}"#,
        )
        .unwrap();
    }
}

#[test]
fn future_batch_recovers() {
    let root = std::mem::DropGuard::new(batch_fixture_root("future"), |root| {
        let _ = fs::remove_dir_all(root);
    });
    future_batch_fixture(&root);
    let workspace = root.join(".trn/dependencies");
    let oracle = workspace.join("oracle.json");
    fs::create_dir_all(&oracle).unwrap();
    let namespace = "/deps/batch-facade";
    let declined = [
        "hidden",
        "documented_hidden",
        "documented_module",
        "documented_allocator",
    ];
    let demands = [
        "first",
        "same",
        "second",
        "sync",
        "methods",
        "supplied",
        "deque",
        "utf8_error",
    ]
    .into_iter()
    .chain(declined)
    .map(|name| (namespace.to_owned(), name.to_owned()))
    .collect();
    let dependencies = [dependency("batch-facade", "batch-facade", &[])];
    let failure = resolve(&root, &dependencies, Some(&demands)).unwrap_err();
    assert!(
        failure.message.contains("read projection oracle cache"),
        "{failure:?}"
    );
    assert!(!workspace.join("projection.json").exists());
    let lock = fs::read(workspace.join("Cargo.lock")).unwrap();
    let sources = fs::read_to_string(workspace.join("local-source-identity")).unwrap();
    let rustc_verbose = stable_rustc_verbose().unwrap();
    let config = crate::cache_identity::cargo_configuration(&workspace).unwrap();
    let target = selected_target(&config, &rustc_verbose).unwrap();
    let native_inputs =
        native_input_identity(&workspace, &sources, &target, &rustc_verbose).unwrap();
    let failed_identity =
        projection_cache_identity(&native_inputs, &dependencies, Some(&demands), containment());

    fs::remove_dir(&oracle).unwrap();
    let projection = resolve(&root, &dependencies, Some(&demands)).unwrap();
    assert_eq!(
        projection.resolution.outcome,
        ResolutionOutcome::LocalRustdoc
    );
    assert_eq!(projection.cache_identity, failed_identity);
    assert_eq!(fs::read(workspace.join("Cargo.lock")).unwrap(), lock);
    assert_eq!(
        fs::read_to_string(workspace.join("local-source-identity")).unwrap(),
        sources
    );
    for name in [
        "first",
        "same",
        "second",
        "supplied",
        "sync",
        "deque",
        "utf8_error",
    ] {
        let item = projection
            .item(namespace, name)
            .unwrap_or_else(|| panic!("missing {name}: {:?}", projection.dependencies[0].declined));
        let ProjectedKind::Function(function) = &item.kind else {
            panic!("projected {name} is not a function");
        };
        assert_eq!(function.is_async, name != "sync", "{name}");
    }
    let methods = projection.item(namespace, "Methods").unwrap();
    let ProjectedKind::ForeignType { methods, .. } = &methods.kind else {
        panic!("projected Methods is not a foreign type");
    };
    assert!(
        methods
            .iter()
            .any(|method| method.name == "step" && method.is_async)
    );
    assert!(projection.item(namespace, "unused").is_none());
    for name in declined {
        assert!(
            projection.item(namespace, name).is_none(),
            "projected {name}"
        );
        assert!(projection.dependencies[0].declined.iter().any(|decline| {
            decline.rust_path.rsplit("::").next() == Some(name)
                && decline.reason.contains("cannot prove")
        }));
    }
    assert_future_batch_receipts(&oracle);
    let cached = resolve(&root, &dependencies, Some(&demands)).unwrap();
    assert_eq!(cached.cache_identity, projection.cache_identity);
    assert_eq!(cached.resolution.outcome, ResolutionOutcome::ExactCache);
}

fn assert_future_batch_receipts(oracle: &Path) {
    // The two factories returning Gate<First> share the same questions.
    let cache: serde_json::Value = serde_json::from_slice(&fs::read(oracle).unwrap()).unwrap();
    let evidence = cache["calls"]
        .as_object()
        .unwrap()
        .values()
        .collect::<Vec<_>>();
    assert_eq!(evidence.len(), 18);
    assert!(evidence.iter().any(|entry| {
        entry["question"]["source"]
            .as_str()
            .unwrap()
            .contains("::batch_facade::keys::First")
    }));
    assert!(evidence.iter().any(|entry| {
        entry["question"]["source"]
            .as_str()
            .unwrap()
            .contains("::batch_facade::keys::PeerGate<::batch_facade::marker::Third>")
    }));
    assert!(evidence.iter().any(|entry| {
        entry["answer"] == "Yes"
            && entry["question"]["source"]
                .as_str()
                .unwrap()
                .contains("::std::collections::VecDeque<i64>")
    }));
    assert!(evidence.iter().any(|entry| {
        entry["answer"] == "Yes"
            && entry["question"]["source"]
                .as_str()
                .unwrap()
                .contains("::alloc::string::FromUtf8Error")
    }));
    assert!(evidence.iter().any(|entry| {
        entry["answer"] == "Unnameable"
            && entry["question"]["source"]
                .as_str()
                .unwrap()
                .contains("::batch_facade::doc_only::Marker")
    }));
    assert!(evidence.iter().any(|entry| {
        entry["answer"] == "Unnameable"
            && entry["question"]["source"]
                .as_str()
                .unwrap()
                .contains("::std::collections::VecDeque<i64, ::alloc::alloc::Global>")
    }));
    assert_eq!(
        evidence
            .iter()
            .filter(|entry| entry["answer"] == "Unnameable")
            .count(),
        6
    );
}

fn callback_future_fixture(root: &Path) {
    let package = root.join("vendor/callback-futures-1.0.0");
    fs::create_dir_all(package.join("src")).unwrap();
    fs::create_dir_all(root.join(".cargo")).unwrap();
    fs::write(
        root.join(".cargo/config.toml"),
        "[source.crates-io]\nreplace-with = 'fixture'\n[source.fixture]\ndirectory = 'vendor'\n",
    )
    .unwrap();
    fs::write(
        package.join("Cargo.toml"),
        "[package]\nname = 'callback-futures'\nversion = '1.0.0'\nedition = '2024'\n",
    )
    .unwrap();
    fs::write(
        package.join(".cargo-checksum.json"),
        r#"{"files":{},"package":null}"#,
    )
    .unwrap();
    fs::write(
        package.join("src/lib.rs"),
        r"
use std::{future::{Future, IntoFuture, Ready, ready}, pin::Pin, rc::Rc};

pub struct Good(Rc<i64>);

impl IntoFuture for Good {
    type Output = i64;
    type IntoFuture = Pin<Box<dyn Future<Output = i64> + Send>>;
    fn into_future(self) -> Self::IntoFuture { Box::pin(ready(*self.0)) }
}

pub struct Bad;

impl IntoFuture for Bad {
    type Output = i64;
    #[cfg(doc)]
    type IntoFuture = Ready<i64>;
    #[cfg(not(doc))]
    type IntoFuture = Pin<Box<dyn Future<Output = i64>>>;

    fn into_future(self) -> Self::IntoFuture {
        #[cfg(doc)]
        { ready(11) }
        #[cfg(not(doc))]
        { Box::pin(ready(11)) }
    }
}

pub struct Lending<'a>(&'a i64);

impl<'a> IntoFuture for Lending<'a> {
    type Output = i64;
    type IntoFuture = Pin<Box<dyn Future<Output = i64> + Send + 'a>>;
    fn into_future(self) -> Self::IntoFuture { Box::pin(async move { *self.0 }) }
}

pub trait GoodService: Send { fn number(&self) -> Good; }
pub trait BadService: Send { fn number(&self) -> Bad; }
pub trait LendingService: Send { fn number(&self) -> Lending<'_>; }
pub fn accept_good(_: Box<dyn Fn(Box<dyn GoodService>)>) {}
pub fn accept_good_again(_: Box<dyn Fn(Box<dyn GoodService>)>) {}
pub fn accept_bad(_: Box<dyn Fn(Box<dyn BadService>)>) {}
pub fn accept_lending(_: Box<dyn Fn(Box<dyn LendingService>)>) {}
pub fn bad_factory() -> Bad { Bad }
",
    )
    .unwrap();
}

#[test]
fn callback_future_requires_send() {
    use crate::rust_interop::ProbeAnswer;

    let root = std::mem::DropGuard::new(batch_fixture_root("callback-future"), |root| {
        let _ = fs::remove_dir_all(root);
    });
    callback_future_fixture(&root);
    let namespace = "/deps/callback-futures";
    let demands = [
        "accept-good",
        "accept-good-again",
        "accept-bad",
        "accept-lending",
        "bad-factory",
    ]
    .map(|name| (namespace.to_owned(), name.to_owned()))
    .into_iter()
    .collect();
    let dependencies = [dependency("callback-futures", "callback-futures", &[])];
    let projection = resolve(&root, &dependencies, Some(&demands)).unwrap();
    for name in ["accept_good", "accept_good_again"] {
        assert!(projection.item(namespace, name).is_some(), "{name}");
    }
    for name in ["accept_bad", "accept_lending"] {
        assert!(projection.item(namespace, name).is_none(), "{name}");
        assert!(
            projection.dependencies[0].declined.iter().any(|decline| {
                decline.rust_path.rsplit("::").next() == Some(name)
                    && decline.reason.contains("Send + 'static")
            }),
            "{name}: {:?}",
            projection.dependencies[0].declined
        );
    }
    let factory = projection.item(namespace, "bad_factory").unwrap();
    assert!(matches!(&factory.kind, ProjectedKind::Function(function) if function.is_async));

    let workspace = root.join(".trn/dependencies");
    let cache: serde_json::Value =
        serde_json::from_slice(&fs::read(workspace.join("oracle.json")).unwrap()).unwrap();
    let evidence = cache["calls"]
        .as_object()
        .unwrap()
        .values()
        .cloned()
        .map(|value| {
            serde_json::from_value::<crate::rust_interop::CallProbeEvidence>(value).unwrap()
        })
        .collect::<Vec<_>>();
    let metadata = resolved_dependency_metadata(&workspace).unwrap();
    let package_id = metadata.resolve.root.as_deref().unwrap();
    let mut answers = BTreeMap::new();
    for evidence in &evidence {
        assert!(evidence.matches_future(package_id));
        let obligation = &evidence.future.as_ref().unwrap().obligation;
        if obligation.owned_send {
            assert_eq!(obligation.output.as_deref(), Some("i64"));
            assert!(
                answers
                    .insert(obligation.owner.as_str(), &evidence.answer)
                    .is_none()
            );
            let mut substituted = evidence.clone();
            substituted.future.as_mut().unwrap().obligation.owned_send = false;
            assert!(!substituted.matches_future(package_id));
        }
    }
    assert_eq!(
        answers,
        BTreeMap::from([
            ("::callback_futures::Bad", &ProbeAnswer::No),
            ("::callback_futures::Good", &ProbeAnswer::Yes),
        ])
    );
    let cached = resolve(&root, &dependencies, Some(&demands)).unwrap();
    assert_eq!(cached.cache_identity, projection.cache_identity);
    assert_eq!(cached.resolution.outcome, ResolutionOutcome::ExactCache);
    assert!(cached.item(namespace, "accept_bad").is_none());
}
