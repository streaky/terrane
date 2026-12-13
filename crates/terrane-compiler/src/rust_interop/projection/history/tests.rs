use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use super::*;
use crate::rust_interop::projection::checked_calls::Handoff;
use crate::rust_interop::projection::*;

#[expect(
    clippy::too_many_lines,
    reason = "the history regression records a complete two-generation cache transition"
)]
#[test]
fn checks_versions_keep_removed() {
    for version in ["1.0.0", "2.0.0"] {
        let directory = std::env::temp_dir().join(format!(
            "terrane-projection-history-{}-{version}",
            std::process::id()
        ));
        fs::create_dir_all(&directory).unwrap();
        let dependency = |version: &str, items: Vec<ProjectedItem>| ProjectedDependency {
            name: "fixture".to_owned(),
            native_alias_identities: BTreeMap::new(),
            package: "fixture".to_owned(),
            version: version.to_owned(),
            items,
            declined: Vec::new(),
            associated_implementations: Vec::new(),
            partial_declines: Vec::new(),
        };
        let item = ProjectedItem {
            namespace: "/deps/fixture".to_owned(),
            name: "removed".to_owned(),
            rust_path: "fixture::removed".to_owned(),
            docs: None,
            kind: ProjectedKind::ForeignType {
                constructor: None,
                boundary: ProjectedBoundaryCapabilities::default(),
                fields: Vec::new(),
                borrowed_view: false,
                native_view_type: None,
                enum_payload: None,
                generic_parameters: Vec::new(),
                displayable: false,
                cloneable: false,
                copyable: false,
                methods: vec![ProjectedFunction {
                    checked_native: false,
                    conditional_factory: None,
                    scoped_await: None,
                    receiver_bounds: Vec::new(),
                    native_owner: None,
                    native_path: None,
                    name: "read".to_owned(),
                    generic_parameters: Vec::new(),
                    operation_owner_generics: Vec::new(),
                    rust_generic_arguments: Vec::new(),
                    parameters: Vec::new(),
                    result: ProjectedType::None,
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
                    receiver: Some(Receiver::Borrow),
                }],
                static_methods: vec![ProjectedFunction {
                    checked_native: false,
                    conditional_factory: None,
                    scoped_await: None,
                    receiver_bounds: Vec::new(),
                    native_owner: None,
                    native_path: None,
                    name: "create".to_owned(),
                    generic_parameters: Vec::new(),
                    operation_owner_generics: Vec::new(),
                    rust_generic_arguments: Vec::new(),
                    parameters: Vec::new(),
                    result: ProjectedType::None,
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
                }],
                constants: Vec::new(),
                send: false,
                sync: false,
            },
        };
        let mut old = Projection {
            native_owner_aliases: BTreeMap::default(),
            cache_identity: "old".to_owned(),
            dependency_snapshot: None,
            native_build_identity: terrane_interface_ir::native::ResolvedBuildId::new(""),
            checked_calls: Handoff::default(),
            interface_inventory: NativeInterfaceInventory::default(),
            content_hash: String::new(),
            dependencies: vec![dependency("1.0.0", vec![item])],
            bound_dependencies: Vec::new(),
            containment: Containment::Unavailable,
            source: ProjectionSource::Local,
            probes: Vec::new(),
            probe_wall_time_ms: 0,
            resolution: ProjectionResolution::default(),
            removed: Vec::new(),
        };
        apply_projection_history(&directory, &mut old, None).unwrap();
        let cache_path = directory.join(".trn/projection-cache.json");
        let mut current = Projection {
            native_owner_aliases: BTreeMap::default(),
            cache_identity: "current".to_owned(),
            dependency_snapshot: None,
            native_build_identity: terrane_interface_ir::native::ResolvedBuildId::new(""),
            checked_calls: Handoff::default(),
            interface_inventory: NativeInterfaceInventory::default(),
            content_hash: String::new(),
            dependencies: vec![dependency(version, Vec::new())],
            bound_dependencies: Vec::new(),
            containment: Containment::Unavailable,
            source: ProjectionSource::Local,
            probes: Vec::new(),
            probe_wall_time_ms: 0,
            resolution: ProjectionResolution::default(),
            removed: Vec::new(),
        };
        current.content_hash = projection_content_hash(&current).unwrap();
        apply_projection_history(&directory, &mut current, None).unwrap();
        assert_eq!(
            current
                .removed
                .iter()
                .map(|item| item.name.as_str())
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["removed", "removed.read", "removed::create"])
        );
        current.removed.clear();
        apply_projection_history(&directory, &mut current, None).unwrap();
        assert_eq!(current.removed.len(), 3);
        let persisted: serde_json::Value =
            serde_json::from_slice(&fs::read(&cache_path).unwrap()).unwrap();
        assert_eq!(persisted["dependencies"][0]["version"], version);
        assert_eq!(persisted["removed"].as_array().unwrap().len(), 3);
        assert_eq!(persisted["removed"][0]["previous_version"], "1.0.0");
        assert_eq!(persisted["removed"][0]["current_version"], version);
        assert!(persisted["cache_identity"].is_string());
        assert!(persisted["content_hash"].is_string());
        let cache_bytes = fs::read(&cache_path).unwrap();
        apply_projection_history(&directory, &mut current, None).unwrap();
        assert_eq!(fs::read(&cache_path).unwrap(), cache_bytes);
        current.dependencies[0].version = "2.0.1".to_owned();
        current.content_hash = projection_content_hash(&current).unwrap();
        apply_projection_history(&directory, &mut current, None).unwrap();
        let updated: serde_json::Value =
            serde_json::from_slice(&fs::read(&cache_path).unwrap()).unwrap();
        assert_eq!(updated["dependencies"][0]["version"], "2.0.1");
        assert_eq!(updated["removed"].as_array().unwrap().len(), 3);
        fs::remove_file(&cache_path).unwrap();
        apply_projection_history(&directory, &mut current, None).unwrap();
        assert_eq!(current.removed, [] as [RemovedItem; 0]);
        let rebuilt: serde_json::Value =
            serde_json::from_slice(&fs::read(&cache_path).unwrap()).unwrap();
        assert_eq!(rebuilt["removed"], serde_json::json!([]));
        fs::remove_dir_all(directory).unwrap();
    }
}

#[test]
fn cache_hits_keep_content_origin() {
    let directory =
        std::env::temp_dir().join(format!("terrane-projection-origin-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let generated = ProjectionResolution {
        outcome: ResolutionOutcome::LocalRustdoc,
        events: Vec::new(),
    };
    let mut projection = Projection {
        native_owner_aliases: BTreeMap::default(),
        cache_identity: "stable-identity".to_owned(),
        dependency_snapshot: None,
        native_build_identity: terrane_interface_ir::native::ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        content_hash: String::new(),
        dependencies: Vec::new(),
        bound_dependencies: vec![ProjectedBoundDependency {
            name: "serde_core".to_owned(),
            package: "serde_core".to_owned(),
            version: "1.0.229".to_owned(),
            features: Vec::new(),
        }],
        containment: Containment::Unavailable,
        source: ProjectionSource::Local,
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: generated.clone(),
        removed: Vec::new(),
    };
    projection.content_hash = projection_content_hash(&projection).unwrap();
    apply_projection_history(&directory, &mut projection, None).unwrap();
    projection.resolution = ProjectionResolution {
        outcome: ResolutionOutcome::ExactCache,
        events: Vec::new(),
    };
    apply_projection_history(&directory, &mut projection, None).unwrap();
    let history: ProjectionHistory =
        serde_json::from_slice(&fs::read(directory.join(".trn/projection-cache.json")).unwrap())
            .unwrap();
    assert_eq!(history.resolution, Some(generated));
    assert_eq!(history.format, 4);
    assert_eq!(history.bound_dependencies, projection.bound_dependencies);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn v3_migration_keeps_removed_members() {
    let legacy = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/projection-history/format-3.lock"
    ));
    let inventory: serde_json::Value = serde_json::from_str(legacy).unwrap();
    let expected = inventory["dependencies"][0]["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|member| {
            (
                member[0].as_str().unwrap().to_owned(),
                member[1].as_str().unwrap().to_owned(),
            )
        })
        .collect::<BTreeSet<_>>();
    let directory = std::env::temp_dir().join(format!(
        "terrane-projection-format-three-{}",
        std::process::id()
    ));
    fs::create_dir_all(&directory).unwrap();
    fs::create_dir_all(directory.join(".trn")).unwrap();
    fs::write(directory.join(".trn/projection-cache.json"), legacy).unwrap();
    let mut projection = Projection {
        native_owner_aliases: BTreeMap::default(),
        cache_identity: "format-three-migration".to_owned(),
        content_hash: String::new(),
        dependency_snapshot: None,
        native_build_identity: terrane_interface_ir::native::ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        dependencies: vec![ProjectedDependency {
            name: "bytes".to_owned(),
            native_alias_identities: BTreeMap::new(),
            package: "bytes".to_owned(),
            version: "1.10.2".to_owned(),
            items: Vec::new(),
            declined: Vec::new(),
            associated_implementations: Vec::new(),
            partial_declines: Vec::new(),
        }],
        bound_dependencies: Vec::new(),
        containment: Containment::Unavailable,
        source: ProjectionSource::Local,
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution {
            outcome: ResolutionOutcome::LocalRustdoc,
            events: Vec::new(),
        },
        removed: Vec::new(),
    };
    projection.content_hash = projection_content_hash(&projection).unwrap();
    apply_projection_history(&directory, &mut projection, None).unwrap();
    assert_eq!(
        projection
            .removed
            .iter()
            .map(|member| (member.namespace.clone(), member.name.clone(),))
            .collect::<BTreeSet<_>>(),
        expected
    );
    let migrated: ProjectionHistory =
        serde_json::from_slice(&fs::read(directory.join(".trn/projection-cache.json")).unwrap())
            .unwrap();
    assert_eq!(migrated.format, 4);
    fs::remove_dir_all(directory).unwrap();
}
#[test]
fn migration_detects_replay_drift() {
    let directory = std::env::temp_dir().join(format!(
        "terrane-projection-provenance-{}",
        std::process::id()
    ));
    fs::create_dir_all(directory.join(".trn")).unwrap();
    fs::write(
        directory.join(".trn/projection-cache.json"),
        b"{\"format\":1,\"dependencies\":[],\"removed\":[]}\n",
    )
    .unwrap();
    let mut projection = Projection {
        native_owner_aliases: BTreeMap::default(),
        cache_identity: "stable-identity".to_owned(),
        dependency_snapshot: None,
        native_build_identity: terrane_interface_ir::native::ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        content_hash: String::new(),
        dependencies: Vec::new(),
        bound_dependencies: Vec::new(),
        containment: Containment::Unavailable,
        source: ProjectionSource::Local,
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution::default(),
        removed: Vec::new(),
    };
    projection.content_hash = projection_content_hash(&projection).unwrap();
    apply_projection_history(&directory, &mut projection, None).unwrap();

    let migrated: ProjectionHistory =
        serde_json::from_slice(&fs::read(directory.join(".trn/projection-cache.json")).unwrap())
            .unwrap();
    assert_eq!(migrated.format, 4);
    assert_eq!(migrated.source, Some(ProjectionSource::Local));
    assert_eq!(migrated.rustdoc_format, Some(rustdoc_types::FORMAT_VERSION));
    assert_eq!(
        migrated.content_hash.as_deref(),
        Some(projection.content_hash.as_str())
    );

    projection.source = ProjectionSource::Remote;
    apply_projection_history(&directory, &mut projection, None).unwrap();
    let changed_source: ProjectionHistory =
        serde_json::from_slice(&fs::read(directory.join(".trn/projection-cache.json")).unwrap())
            .unwrap();
    assert_eq!(changed_source.source, Some(ProjectionSource::Remote));
    let cache_path = directory.join(".trn/projection-cache.json");
    let stable_bytes = fs::read(&cache_path).unwrap();

    let semantic_hash = projection.content_hash.clone();
    projection.probe_wall_time_ms = 1;
    projection.content_hash = projection_content_hash(&projection).unwrap();
    assert_eq!(projection.content_hash, semantic_hash);
    apply_projection_history(&directory, &mut projection, None).unwrap();
    assert_eq!(fs::read(&cache_path).unwrap(), stable_bytes);
    projection
        .native_owner_aliases
        .insert("foo::State".to_owned(), "foo::state::State".to_owned());
    projection.content_hash = projection_content_hash(&projection).unwrap();
    let error = apply_projection_history(&directory, &mut projection, None).unwrap_err();
    assert!(error.message.contains("projection cache replay mismatch"));
    assert!(error.message.contains(&semantic_hash));
    assert!(error.message.contains(&projection.content_hash));
    assert!(error.message.contains(&cache_path.display().to_string()));
    assert_eq!(fs::read(&cache_path).unwrap(), stable_bytes);
    fs::remove_dir_all(directory).unwrap();
}

fn empty_projection() -> Projection {
    let mut projection = Projection {
        native_owner_aliases: BTreeMap::default(),
        cache_identity: "stable-identity".to_owned(),
        dependency_snapshot: None,
        native_build_identity: terrane_interface_ir::native::ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        content_hash: String::new(),
        dependencies: Vec::new(),
        bound_dependencies: Vec::new(),
        containment: Containment::Unavailable,
        source: ProjectionSource::Local,
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution::default(),
        removed: Vec::new(),
    };
    projection.content_hash = projection_content_hash(&projection).unwrap();
    projection
}

#[test]
fn invalid_histories_are_replaced() {
    for (label, bytes) in [
        ("malformed", b"{truncated".as_slice()),
        (
            "unsupported",
            b"{\"format\":99,\"dependencies\":[],\"removed\":[]}\n".as_slice(),
        ),
    ] {
        let directory = std::env::temp_dir().join(format!(
            "terrane-projection-disposable-{label}-{}",
            std::process::id()
        ));
        let cache_path = directory.join(".trn/projection-cache.json");
        fs::create_dir_all(cache_path.parent().unwrap()).unwrap();
        fs::write(&cache_path, bytes).unwrap();
        let mut projection = empty_projection();
        apply_projection_history(&directory, &mut projection, None).unwrap();
        let persisted: ProjectionHistory =
            serde_json::from_slice(&fs::read(&cache_path).unwrap()).unwrap();
        assert_eq!(persisted.format, 4);
        assert_eq!(
            persisted.content_hash.as_deref(),
            Some(projection.content_hash.as_str())
        );
        fs::remove_dir_all(directory).unwrap();
    }
}

#[test]
fn cache_read_errors_propagate() {
    let directory = std::env::temp_dir().join(format!(
        "terrane-projection-cache-read-error-{}",
        std::process::id()
    ));
    let cache_path = directory.join(".trn/projection-cache.json");
    fs::create_dir_all(&cache_path).unwrap();
    let mut projection = empty_projection();
    let error = apply_projection_history(&directory, &mut projection, None).unwrap_err();
    assert!(error.message.contains(cache_path.to_str().unwrap()));
    assert!(cache_path.is_dir());
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn write_failure_and_recovery() {
    let root = std::env::temp_dir().join(format!(
        "terrane-history-write-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let root = std::mem::DropGuard::new(root, |path| {
        let _ = fs::remove_dir_all(path);
    });
    let parent = root.join(".trn");
    let missing = root.join("missing");
    let path = parent.join("projection-cache.json");
    // Reads see a miss, but creating the parent fails even as root.
    std::os::unix::fs::symlink(&missing, &parent).unwrap();
    assert_eq!(
        fs::read(&path).unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    let mut projection = empty_projection();
    let dependencies = HistoryInventory::from([ProjectionHistoryDependency {
        name: "fixture".into(),
        version: "1.0.0".into(),
        members: BTreeMap::new(),
    }]);
    let error =
        apply_projection_history(&root, &mut projection, Some(dependencies.clone())).unwrap_err();
    assert!(error.message.contains(path.to_str().unwrap()));
    assert_eq!(fs::read_link(&parent).unwrap(), missing);
    assert!(!missing.try_exists().unwrap());
    assert!(!path.try_exists().unwrap());

    fs::remove_file(&parent).unwrap();
    fs::create_dir(&parent).unwrap();
    apply_projection_history(&root, &mut projection, Some(dependencies.clone())).unwrap();
    let recovered = read_projection_history(&path).unwrap().unwrap();
    assert_eq!(recovered.dependencies, dependencies);
    assert_eq!(fs::read_dir(&parent).unwrap().count(), 1);
}
