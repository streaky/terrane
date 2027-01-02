use super::super::test_support::{cargo_metadata, dependency, projected_function_item};
use super::*;
#[test]
fn resolved_features_and_names() {
    let dependencies = [
        dependency("storage", "data-engine", &[]),
        dependency("overlays", "integration-overlays", &[]),
    ];
    let mut metadata = cargo_metadata(
        &[
            ("data", "data-engine", "1.0.0", "data_engine"),
            (
                "overlay",
                "integration-overlays",
                "1.0.0",
                "integration_overlays",
            ),
        ],
        &[("root", "storage", "data"), ("root", "overlays", "overlay")],
    );
    metadata.packages[1].metadata = serde_json::json!({
        "terrane": {
            "namespace-overlays": [{
                "module": "data_engine",
                "target-package": "data-engine",
                "feature": "data-engine"
            }]
        }
    });
    let node = metadata
        .resolve
        .nodes
        .iter_mut()
        .find(|node| node.id == "overlay")
        .unwrap();
    node.features = vec!["default".to_owned(), "data-engine".to_owned()];
    let graph = metadata.graph();
    let artifacts = std::cell::RefCell::default();
    let packages = Packages::new(&graph, &artifacts);
    assert_eq!(
        namespace_overlays_from_metadata(&packages, &dependencies).unwrap(),
        [NamespaceOverlay {
            provider_name: "overlays".to_owned(),
            provider_package: "integration-overlays".to_owned(),
            source_namespace: "/deps/overlays/data-engine".to_owned(),
            target_namespace: "/deps/storage".to_owned(),
        }]
    );
}

#[test]
fn resolved_version_gate() {
    let dependencies = [
        dependency("data", "data", &[]),
        dependency("selected-adapter", "adapter", &["bridge"]),
    ];
    let mut metadata = cargo_metadata(
        &[
            ("data", "data", "1.0.0", "data"),
            ("other", "adapter", "1.0.0", "adapter"),
            ("selected", "adapter", "2.0.0", "adapter"),
        ],
        &[
            ("root", "data", "data"),
            ("root", "selected_adapter", "selected"),
            ("data", "adapter", "other"),
        ],
    );
    metadata.packages[2].metadata = serde_json::json!({
        "terrane": {"namespace-overlays": [{
            "module": "data", "target-package": "data", "feature": "bridge"
        }]}
    });
    let overlays = |metadata: &terrane_rust_analysis::cargo_graph::Metadata| {
        let graph = metadata.graph();
        namespace_overlays_from_metadata(
            &Packages::new(&graph, &std::cell::RefCell::default()),
            &dependencies,
        )
        .unwrap()
    };
    for id in ["other", "selected"] {
        metadata
            .resolve
            .nodes
            .iter_mut()
            .find(|node| node.id == id)
            .unwrap()
            .features
            .push("bridge".to_owned());
        let actual = overlays(&metadata);
        if id == "other" {
            assert_eq!(actual, []);
        } else {
            assert_eq!(actual[0].source_namespace, "/deps/selected-adapter/data");
        }
    }
}

#[test]
fn direct_target_no_collision() {
    let mut metadata = cargo_metadata(
        &[("adapter", "adapter", "1.0.0", "custom_library")],
        &[("root", "custom_library", "adapter")],
    );
    metadata.packages[0].metadata = serde_json::json!({
        "terrane": {
            "namespace-overlays": [{
                "module": "upstream",
                "target-package": "upstream",
                "feature": "bridge"
            }]
        }
    });
    let node = metadata
        .resolve
        .nodes
        .iter_mut()
        .find(|node| node.id == "adapter")
        .unwrap();
    node.features.push("bridge".to_owned());
    let graph = metadata.graph();
    let artifacts = std::cell::RefCell::default();
    let packages = Packages::new(&graph, &artifacts);
    let undeclared = namespace_overlays_from_metadata(
        &packages,
        &[dependency("adapter", "adapter", &["bridge"])],
    )
    .unwrap_err();
    assert!(
        undeclared
            .message
            .contains("targets undeclared package `upstream`")
    );

    let overlay = NamespaceOverlay {
        provider_name: "adapter".to_owned(),
        provider_package: "adapter".to_owned(),
        source_namespace: "/deps/adapter/upstream".to_owned(),
        target_namespace: "/deps/upstream".to_owned(),
    };
    let mut projected = [
        ProjectedDependency {
            name: "upstream".to_owned(),
            native_alias_identities: BTreeMap::new(),
            package: "upstream".to_owned(),
            version: "1.0.0".to_owned(),
            items: vec![projected_function_item(
                "/deps/upstream",
                "open",
                "upstream::open",
            )],
            declined: Vec::new(),
            associated_implementations: Vec::new(),
            partial_declines: Vec::new(),
        },
        ProjectedDependency {
            name: "adapter".to_owned(),
            native_alias_identities: BTreeMap::new(),
            package: "adapter".to_owned(),
            version: "1.0.0".to_owned(),
            items: vec![projected_function_item(
                "/deps/adapter/upstream",
                "open",
                "adapter::upstream::open",
            )],
            declined: Vec::new(),
            associated_implementations: Vec::new(),
            partial_declines: Vec::new(),
        },
    ];
    let collision = apply_namespace_overlays(&mut projected, &[overlay]).unwrap_err();
    assert!(
        collision
            .message
            .contains("collides on `/deps/upstream::open`")
    );
}
