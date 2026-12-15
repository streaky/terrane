use std::collections::{BTreeMap, BTreeSet, HashMap};

use rustdoc_types::{
    GenericArg, GenericArgs, GenericBound, Generics, Id, ItemKind, ItemSummary,
    Path as RustdocPath, TraitBoundModifier, Type,
};
use serde_json::json;
use terrane_interface_ir::native::ResolvedBuildId;

use crate::rust_interop::projection::{AssociatedNormalizationError, normalize_associated_result};

use super::{
    Containment, DeclinedItem, InvocationMode, PartialCallbackShape, PartialProjection,
    PartialProjectionRecord, ProjectedAssociatedImplementation, ProjectedAssociatedTypeRef,
    ProjectedBoundaryCapabilities, ProjectedCallbackInput, ProjectedDependency, ProjectedItem,
    ProjectedKind, ProjectedMemberDemands, ProjectedNativeAlias, ProjectedType, Projection,
    ProjectionDemandSites, ProjectionResolution, ProjectionSource, Receiver,
    collect_source_foreign, generated_projection_units, project_type, projectable_interface_bound,
    rewrite_rust_bound_root,
};

use super::test_support::{projected_foreign_type_item, projected_function_item};
use super::{NativeInterfaceInventory, checked_calls::Handoff};
use terrane_rust_analysis::prefer_public_path;

#[test]
fn canonical_name_beats_provider_hash() {
    let point = projected_foreign_type_item("/deps/iced", "Point", "iced::Point", "distance");
    let mut rectangle =
        projected_foreign_type_item("/deps/iced", "Rectangle", "iced::Rectangle", "center");
    let ProjectedKind::ForeignType { methods, .. } = &mut rectangle.kind else {
        unreachable!();
    };
    methods[0].result = ProjectedType::Foreign {
        rust_path: "iced::Point".to_owned(),
        name: "Point-provider-path-hash".to_owned(),
        base_rust_path: "iced::Point".to_owned(),
        arguments: Vec::new(),
    };
    let all_items = vec![&point, &rectangle];

    let foreign = collect_source_foreign(
        &all_items,
        &all_items,
        &ProjectedMemberDemands::new(),
        &|_| None,
        None,
        super::source_rendering::SourceForeign::default(),
    );

    assert_eq!(
        foreign.names.get("iced::Point").map(String::as_str),
        Some("Point")
    );
}

#[test]
fn public_reexports_share_members() {
    let facade = projected_foreign_type_item("/deps/api", "Value", "api::Value", "read");
    let provider = projected_foreign_type_item("/deps/owner", "Value", "owner::Value", "read");
    let demanded = ProjectedMemberDemands::from([(
        (provider.namespace.clone(), provider.name.clone()),
        BTreeSet::from(["read".to_owned()]),
    )]);
    let projection = Projection {
        native_owner_aliases: BTreeMap::from([(
            "api::Value".to_owned(),
            "owner::Value".to_owned(),
        )]),
        cache_identity: "public-member-demands".to_owned(),
        dependency_snapshot: None,
        native_build_identity: ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        content_hash: String::new(),
        dependencies: [("api", facade.clone()), ("owner", provider.clone())]
            .into_iter()
            .map(|(name, item)| ProjectedDependency {
                name: name.to_owned(),
                package: name.to_owned(),
                version: "0.1.0".to_owned(),
                items: vec![item],
                declined: Vec::new(),
                native_alias_identities: BTreeMap::new(),
                associated_implementations: Vec::new(),
                partial_declines: Vec::new(),
            })
            .collect(),
        bound_dependencies: Vec::new(),
        containment: Containment::Enforced,
        source: ProjectionSource::default(),
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution::default(),
        removed: Vec::new(),
    };
    assert_eq!(
        projection.owner_for_projected_type(&ProjectedType::Foreign {
            rust_path: provider.rust_path.clone(),
            base_rust_path: provider.rust_path.clone(),
            name: provider.name.clone(),
            arguments: Vec::new(),
        }),
        Some((provider.namespace.clone(), provider.name.clone()))
    );
    assert_eq!(
        projection.owner_for_projected_type(&ProjectedType::Foreign {
            rust_path: facade.rust_path.clone(),
            base_rust_path: facade.rust_path.clone(),
            name: facade.name.clone(),
            arguments: Vec::new(),
        }),
        Some((facade.namespace.clone(), facade.name.clone()))
    );
    let expanded = super::source_rendering::source_member_demands(
        &projection,
        &[&facade, &provider],
        &demanded,
    );
    assert_eq!(
        expanded[&(facade.namespace, facade.name)],
        BTreeSet::from(["read".to_owned()])
    );
}

#[test]
fn admission_requires_valid_syntax() {
    let ProjectedKind::Function(valid) =
        projected_function_item("/deps/witness", "ready", "witness::ready").kind
    else {
        unreachable!();
    };
    assert_eq!(super::inventory_member_syntax_gap(&valid), None);

    let ProjectedKind::Function(reserved) =
        projected_function_item("/deps/witness", "to", "witness::to").kind
    else {
        unreachable!();
    };
    assert_eq!(
        super::inventory_member_syntax_gap(&reserved).as_deref(),
        Some("expected `;` before function parameters")
    );
}

#[test]
fn type_lookup_uses_canonical_namespace() {
    let item = |namespace: &str, rust_path: &str| {
        let mut item = projected_function_item(namespace, "make", rust_path);
        let ProjectedKind::Function(function) = &mut item.kind else {
            unreachable!();
        };
        function.result = ProjectedType::Foreign {
            rust_path: rust_path.to_owned(),
            name: "Message".to_owned(),
            base_rust_path: rust_path.to_owned(),
            arguments: Vec::new(),
        };
        item
    };
    let mut projection = Projection {
        native_owner_aliases: BTreeMap::default(),
        cache_identity: "canonical-identities".to_owned(),
        dependency_snapshot: None,
        native_build_identity: ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        content_hash: String::new(),
        dependencies: vec![
            ProjectedDependency {
                name: "one".to_owned(),
                native_alias_identities: BTreeMap::new(),
                package: "one".to_owned(),
                version: "1.0.0".to_owned(),
                items: vec![item("/deps/one", "one::Message")],
                declined: Vec::new(),
                associated_implementations: Vec::new(),
                partial_declines: Vec::new(),
            },
            ProjectedDependency {
                name: "two".to_owned(),
                native_alias_identities: BTreeMap::new(),
                package: "two".to_owned(),
                version: "1.0.0".to_owned(),
                items: vec![item("/deps/two", "two::Message")],
                declined: Vec::new(),
                associated_implementations: Vec::new(),
                partial_declines: Vec::new(),
            },
        ],
        bound_dependencies: Vec::new(),
        containment: Containment::Enforced,
        source: ProjectionSource::default(),
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution::default(),
        removed: Vec::new(),
    };
    projection.checked_calls = Handoff::produce(&projection);
    for dependency in &mut projection.dependencies {
        dependency.items.clear();
    }

    assert_eq!(
        projection
            .projected_type("/deps/two", "Message")
            .map(|ty| ty.rust_type()),
        Some("two::Message".to_owned())
    );
    assert!(projection.projected_type("/app", "Message").is_none());
}

#[test]
fn declared_type_refines_only_its_owner() {
    let namespace = "/deps/client";
    let mut factory = projected_function_item(namespace, "make", "client::make");
    let ProjectedKind::Function(function) = &mut factory.kind else {
        unreachable!();
    };
    function.result = ProjectedType::Foreign {
        rust_path: "transport::Message<Vec<u8>>".to_owned(),
        name: "Message".to_owned(),
        base_rust_path: "transport::Message".to_owned(),
        arguments: vec![ProjectedType::Bytes],
    };
    let application = function.result.clone();
    let mut projection = Projection {
        native_owner_aliases: BTreeMap::new(),
        cache_identity: String::new(),
        dependency_snapshot: None,
        native_build_identity: ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        content_hash: String::new(),
        dependencies: vec![ProjectedDependency {
            name: "client".to_owned(),
            native_alias_identities: BTreeMap::new(),
            package: "client".to_owned(),
            version: "1.0.0".to_owned(),
            items: vec![
                projected_foreign_type_item(namespace, "Message", "client::Message", "read"),
                factory,
            ],
            declined: Vec::new(),
            associated_implementations: Vec::new(),
            partial_declines: Vec::new(),
        }],
        bound_dependencies: Vec::new(),
        containment: Containment::Enforced,
        source: ProjectionSource::default(),
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution::default(),
        removed: Vec::new(),
    };
    projection.checked_calls = Handoff::produce(&projection);
    projection.dependencies[0].items.pop();
    let declared_type = ProjectedType::Foreign {
        rust_path: "client::Message".to_owned(),
        name: "Message".to_owned(),
        base_rust_path: "client::Message".to_owned(),
        arguments: Vec::new(),
    };
    assert_eq!(
        projection.projected_type(namespace, "Message"),
        Some(declared_type.clone())
    );

    // A Rust type alias fixing one argument does not admit every application
    // of the nominal constructor it aliases.
    projection.dependencies[0].native_alias_identities.insert(
        "client::Message".to_owned(),
        ProjectedNativeAlias {
            native_type: ProjectedType::Foreign {
                rust_path: "transport::Message<bool>".to_owned(),
                name: "Message".to_owned(),
                base_rust_path: "transport::Message".to_owned(),
                arguments: vec![ProjectedType::Bool],
            },
            generic_parameters: Vec::new(),
            generic_defaults: Vec::new(),
        },
    );
    assert_eq!(
        projection.projected_type(namespace, "Message"),
        Some(declared_type)
    );
    projection.dependencies[0].native_alias_identities.clear();

    let declared = &mut projection.dependencies[0].items[0];
    declared.rust_path = "transport::Message<T>".to_owned();
    assert_eq!(
        projection.projected_type(namespace, "Message"),
        Some(application.clone()),
        "a signature can refine an application of the same Rust owner"
    );

    projection.dependencies[0].items[0].rust_path = "client::Message<T>".to_owned();
    projection.native_owner_aliases.insert(
        "client::Message".to_owned(),
        "transport::Message".to_owned(),
    );
    assert_eq!(
        projection.projected_type(namespace, "Message"),
        Some(application),
        "an admitted nominal re-export preserves the same application"
    );
}

#[test]
fn bound_alias_rewrite_only_changes_path_roots() {
    assert_eq!(
        rewrite_rust_bound_root(
            "for<'value> factory::Decode<'value> + outer::factory::Marker",
            "factory",
            "renamed",
        ),
        "for<'value> renamed::Decode<'value> + outer::factory::Marker"
    );
}
#[test]
fn short_path_ties_use_lexical_order() {
    let id = Id(1);
    let mut paths = BTreeMap::new();
    prefer_public_path(&mut paths, id, "crate::zeta::Item".to_owned());
    prefer_public_path(&mut paths, id, "crate::alpha::Item".to_owned());
    assert_eq!(paths[&id], "crate::alpha::Item");
}
#[test]
fn public_paths_beat_shorter_preludes() {
    let id = Id(1);
    let mut paths = BTreeMap::new();
    prefer_public_path(&mut paths, id, "crate::prelude::Item".to_owned());
    prefer_public_path(&mut paths, id, "crate::algorithm::special::Item".to_owned());
    assert_eq!(paths[&id], "crate::algorithm::special::Item");
}

#[test]
fn projected_map_and_set_keys_require_scalars() {
    assert!(ProjectedType::String.is_terrane_scalar());
    assert!(ProjectedType::Bytes.is_terrane_scalar());
    assert!(!ProjectedType::Optional(Box::new(ProjectedType::String)).is_terrane_scalar());
    assert!(
        !ProjectedType::Sequence {
            rust_path: "alloc::vec::Vec<String>".to_owned(),
            item: Box::new(ProjectedType::String),
        }
        .is_terrane_scalar()
    );
    assert!(!ProjectedType::Tuple(vec![ProjectedType::String]).is_terrane_scalar());
}
#[test]
fn documents_split_into_namespace_units() {
    let document = "# report\n\
                        # Generated source unit: /deps/iced\n\
                        # Native path: iced::Element\n\
                        namespace deps/iced\n\
                        class Element\n\
                        \n\
                        # Generated source unit: /deps/iced/application\n\
                        namespace deps/iced/application\n\
                        interface ViewFn\n";
    let units = generated_projection_units(document).unwrap();
    assert_eq!(units.len(), 2);
    assert_eq!(units[0].namespace, "/deps/iced");
    assert_eq!(
        units[0].source,
        "# Native path: iced::Element\nnamespace deps/iced\nclass Element"
    );
    assert_eq!(units[1].namespace, "/deps/iced/application");
    assert_eq!(
        units[1].source,
        "namespace deps/iced/application\ninterface ViewFn"
    );
    assert_eq!(&document[units[0].start..][..20], "# Native path: iced:");
}

#[test]
fn unit_rejects_wrong_namespace() {
    let error = generated_projection_units(
        "# Generated source unit: /deps/iced\nnamespace deps/other\nclass Element\n",
    )
    .unwrap_err();
    assert!(error.contains("does not begin with `namespace deps/iced`"));
}

#[test]
fn callback_name_is_lsp_signature() {
    let callback = ProjectedType::Callback {
        carrier: None,
        rust_name: "F".to_owned(),
        native_bound: None,
        native_method: None,
        native_result: None,
        native_substitutions: BTreeMap::new(),
        parameters: vec![
            ProjectedCallbackInput::source(ProjectedType::String, None),
            ProjectedCallbackInput::source(ProjectedType::Bool, None),
        ],
        admitted_shapes: Vec::new(),
        parameters_destination_selected: false,
        result: Box::new(ProjectedType::Int),
        invocation_mode: InvocationMode::Shared,
        is_async: true,
        retained: true,
        invocation_local: false,
        send: true,
        sync: true,
    };
    assert_eq!(
        callback.terrane_name(),
        "async function from string, bool to int"
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one inventory scenario verifies direct, inherited, admitted, and unused ordering"
)]
fn inventory_separates_unused_and_demanded() {
    let projection = Projection {
        native_owner_aliases: BTreeMap::default(),
        cache_identity: "inventory".to_owned(),
        dependency_snapshot: None,
        native_build_identity: ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        content_hash: "content".to_owned(),
        dependencies: vec![ProjectedDependency {
            name: "witness".to_owned(),
            native_alias_identities: BTreeMap::new(),
            package: "witness".to_owned(),
            version: "1.0.0".to_owned(),
            items: vec![projected_function_item(
                "/deps/witness",
                "accepted",
                "witness::accepted",
            )],
            declined: vec![
                DeclinedItem {
                    rust_path: "witness::required_gap".to_owned(),
                    reason: "requires a borrowed result".to_owned(),
                },
                DeclinedItem {
                    rust_path: "witness::callback_gap".to_owned(),
                    reason: "requires an unsupported callback".to_owned(),
                },
                DeclinedItem {
                    rust_path: "witness::unused_gap".to_owned(),
                    reason: "requires an unsupported generic".to_owned(),
                },
            ],
            associated_implementations: Vec::new(),
            partial_declines: vec![
                PartialProjectionRecord {
                    rust_path: "witness::required_gap".to_owned(),
                    reason: "requires a borrowed result".to_owned(),
                    references: BTreeSet::from([
                        "witness::accepted".to_owned(),
                        "witness::callback_gap".to_owned(),
                    ]),
                    projection: PartialProjection::Function {
                        signature: "fn required_gap(callback: impl witness::Callback)".to_owned(),
                        generic_constraints: vec!["State: 'static".to_owned()],
                        callback_shapes: vec![PartialCallbackShape {
                            parameter: "callback".to_owned(),
                            contract: "witness::Callback".to_owned(),
                            methods: vec!["fn invoke(self: &Self, state: &State)".to_owned()],
                        }],
                    },
                },
                PartialProjectionRecord {
                    rust_path: "witness::callback_gap".to_owned(),
                    reason: "requires an unsupported callback".to_owned(),
                    references: BTreeSet::new(),
                    projection: PartialProjection::NominalType {
                        declaration: "interface callback-gap".to_owned(),
                        native_kind: "trait".to_owned(),
                        generic_parameters: vec!["State".to_owned()],
                    },
                },
            ],
        }],
        bound_dependencies: Vec::new(),
        containment: Containment::Enforced,
        source: ProjectionSource::default(),
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution::default(),
        removed: Vec::new(),
    };
    let demands = ProjectionDemandSites::from([(
        ("/deps/witness".to_owned(), "required-gap".to_owned(), None),
        BTreeSet::from(["src/main.trn:7:9".to_owned()]),
    )]);

    let inventory = projection.unavailable_inventory(&demands);

    assert_eq!(inventory.len(), 3);
    assert_eq!(inventory[0].rust_path, "witness::callback_gap");
    assert_eq!(inventory[0].required_by, BTreeSet::new());
    assert_eq!(
        inventory[0].required_by_contracts,
        BTreeSet::from(["witness::required_gap".to_owned()])
    );
    assert_eq!(inventory[1].rust_path, "witness::required_gap");
    assert_eq!(
        inventory[1].required_by,
        BTreeSet::from(["src/main.trn:7:9".to_owned()])
    );
    assert_eq!(inventory[2].rust_path, "witness::unused_gap");
    assert_eq!(inventory[2].required_by, BTreeSet::new());

    let document = projection.documented_inventory(&demands);
    let required_heading = document
        .find("# Required unavailable projected declarations")
        .unwrap();
    let callback_gap = document
        .find("# Native path: witness::callback_gap")
        .unwrap();
    let required_gap = document
        .find("# Native path: witness::required_gap")
        .unwrap();
    let unused_heading = document
        .find("# Unused unavailable projected declarations")
        .unwrap();
    let unused_gap = document.find("# Native path: witness::unused_gap").unwrap();
    let projected_heading = document.find("# Projected Terrane declarations").unwrap();
    assert!(required_heading < callback_gap);
    assert!(callback_gap < required_gap);
    assert!(required_gap < projected_heading);
    assert!(projected_heading < unused_heading);
    assert!(unused_heading < unused_gap);
    assert!(document.contains(
        "# Function shape: fn required_gap(callback: impl witness::Callback)\n\
             # Generic constraint: State: 'static\n\
             # Callback parameter `callback`: witness::Callback\n\
             #   Required callback method: fn invoke(self: &Self, state: &State)"
    ));
    assert!(document.contains(
        "# Native path: witness::callback_gap\n\
             # Terrane namespace: /deps/witness\n\
             # Unavailable declaration: callback-gap\n\
             # Projection status: unavailable (required)"
    ));
    assert!(document.contains("# Required by projection contracts:\n# - witness::required_gap"));
    assert!(document.contains(
        "# Required admitted projected declarations\n\
             #\n\
             # Native path: witness::accepted\n\
             # Terrane namespace: /deps/witness\n\
             # Projected declaration: accepted\n\
             # Required by projection contracts:\n\
             # - witness::required_gap"
    ));
    assert!(document.contains(
        "# Generated partial contract: parameterized native trait template\n\
             # Native trait template parameters: State\n\
             # Terrane nominal declaration: none"
    ));
    assert!(!document.contains("interface callback-gap"));
    let units = generated_projection_units(&document).unwrap();
    assert_eq!(units, Vec::new());
}

#[test]
fn inventory_records_admissions_and_declines() {
    let mut widget = projected_foreign_type_item(
        "/deps/witness",
        "Widget",
        "std::sync::Weak<\n    dyn witness::Listener<witness::Event> + Send + Sync,\n>",
        "ready",
    );
    super::conversions::add_from(&mut widget);
    let blocked = format!("{}::blocked", widget.rust_path);
    let reason = "requires an unsupported borrow\nDetails: # Generated source unit: /deps/example";
    let projection = Projection {
        native_owner_aliases: BTreeMap::default(),
        cache_identity: "members".to_owned(),
        dependency_snapshot: None,
        native_build_identity: ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        content_hash: "content".to_owned(),
        dependencies: vec![ProjectedDependency {
            name: "witness".to_owned(),
            native_alias_identities: BTreeMap::new(),
            package: "witness".to_owned(),
            version: "1.0.0".to_owned(),
            items: vec![widget],
            declined: vec![DeclinedItem {
                rust_path: blocked.clone(),
                reason: reason.to_owned(),
            }],
            associated_implementations: Vec::new(),
            partial_declines: vec![PartialProjectionRecord {
                rust_path: blocked,
                reason: reason.to_owned(),
                references: BTreeSet::new(),
                projection: PartialProjection::Function {
                    signature: "fn blocked(\n    &self,\n) -> &str".to_owned(),
                    generic_constraints: Vec::new(),
                    callback_shapes: Vec::new(),
                },
            }],
        }],
        bound_dependencies: Vec::new(),
        containment: Containment::Enforced,
        source: ProjectionSource::default(),
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution::default(),
        removed: Vec::new(),
    };

    let (document, source_units) =
        projection.documented_inventory_with_units(&ProjectionDemandSites::new());
    let active = &document[source_units.clone()];
    let active_units = generated_projection_units(active).unwrap();
    assert_eq!(active_units[0].namespace, "/deps/witness");
    assert!(
        active_units[0]
            .source
            .contains("class Widget\n    function ready;")
    );
    assert!(!active.contains("# Unused unavailable projected declarations"));
    assert!(document[..source_units.start].ends_with("# Projected Terrane declarations\n"));
    assert!(document[source_units.end..].contains("# Unused unavailable projected declarations"));
    let mut units = generated_projection_units(&document).unwrap();
    assert_eq!(units.len(), 1);
    let unit = units.pop().unwrap();
    let source = crate::SourceFile::new(0, "projection.trn".into(), unit.source);
    let parsed = crate::parser::parse(&source, crate::lexer::lex(&source).unwrap());
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);

    assert!(document.contains("class Widget\n    function ready;"));
    assert!(document.contains("  # Unavailable native members retained for structure"));
    assert!(document.contains("  # blocked\n  # Native path: std::sync::Weak<"));
    assert!(document.contains("  # Native signature: fn blocked("));
    assert!(document.contains("  # Projection gap: requires an unsupported borrow"));
    assert!(!document.contains("function from"));
    assert!(!document.contains("  # from\n"));
}

#[test]
fn exact_decline_beats_suffixes() {
    let dependency = |name: &str, rust_path: &str, reason: &str| ProjectedDependency {
        name: name.to_owned(),
        native_alias_identities: BTreeMap::new(),
        package: name.to_owned(),
        version: "1.0.0".to_owned(),
        items: Vec::new(),
        declined: vec![DeclinedItem {
            rust_path: rust_path.to_owned(),
            reason: reason.to_owned(),
        }],
        associated_implementations: Vec::new(),
        partial_declines: Vec::new(),
    };
    let dependencies = vec![
        dependency("one", "one::Type::build", "first reason"),
        dependency("two", "two::Type::build", "second reason"),
    ];
    assert_eq!(
        Projection::unique_declined_reason(&dependencies, Some("one::Type::build"), "::build"),
        Some("first reason")
    );
    assert_eq!(
        Projection::unique_declined_reason(&dependencies, None, "::build"),
        None
    );
}

fn shared_generic_dependency(name: &str, rust_path: &str) -> ProjectedDependency {
    ProjectedDependency {
        name: name.to_owned(),
        native_alias_identities: BTreeMap::new(),
        package: name.to_owned(),
        version: "1.0.0".to_owned(),
        items: vec![ProjectedItem {
            namespace: "/deps/shared".to_owned(),
            name: "Generic".to_owned(),
            rust_path: rust_path.to_owned(),
            docs: None,
            kind: ProjectedKind::ForeignType {
                constructor: None,
                methods: Vec::new(),
                static_methods: Vec::new(),
                constants: Vec::new(),
                boundary: ProjectedBoundaryCapabilities::default(),
                fields: Vec::new(),
                borrowed_view: false,
                native_view_type: None,
                enum_payload: None,
                generic_parameters: Vec::new(),
                displayable: false,
                cloneable: false,
                copyable: false,
                send: false,
                sync: false,
            },
        }],
        declined: Vec::new(),
        associated_implementations: Vec::new(),
        partial_declines: Vec::new(),
    }
}

#[test]
fn ambiguous_types_do_not_resolve() {
    let nested_dependency = |dependency_name: &str, rust_path: &str| {
        let mut dependency = shared_generic_dependency(dependency_name, rust_path);
        let mut item = projected_function_item("/deps/shared", dependency_name, "shared::make");
        let ProjectedKind::Function(function) = &mut item.kind else {
            unreachable!();
        };
        function.result = ProjectedType::Foreign {
            rust_path: rust_path.to_owned(),
            name: "Message".to_owned(),
            base_rust_path: rust_path.to_owned(),
            arguments: Vec::new(),
        };
        dependency.items = vec![item];
        dependency
    };
    let projection = |dependencies| {
        let mut projection = Projection {
            native_owner_aliases: BTreeMap::default(),
            cache_identity: "ambiguous-identities".to_owned(),
            dependency_snapshot: None,
            native_build_identity: ResolvedBuildId::new(""),
            checked_calls: Handoff::default(),
            interface_inventory: NativeInterfaceInventory::default(),
            content_hash: String::new(),
            dependencies,
            bound_dependencies: Vec::new(),
            containment: Containment::Enforced,
            source: ProjectionSource::default(),
            probes: Vec::new(),
            probe_wall_time_ms: 0,
            resolution: ProjectionResolution::default(),
            removed: Vec::new(),
        };
        projection.checked_calls = Handoff::produce(&projection);
        projection
    };

    let mut first = shared_generic_dependency("one", "one::Generic<A>");
    let ProjectedKind::ForeignType { send, .. } = &mut first.items[0].kind else {
        unreachable!();
    };
    *send = true;
    let direct = projection(vec![
        first,
        shared_generic_dependency("two", "two::Generic<B>"),
    ]);
    assert!(direct.item("/deps/shared", "Generic").is_none());
    assert_eq!(
        direct.item_ambiguity("/deps/shared", "Generic").as_deref(),
        Some("projected Rust types `one::Generic<A>`, `two::Generic<B>`")
    );
    assert!(direct.projected_type("/deps/shared", "Generic").is_none());
    assert!(!direct.projected_type_is_send("/deps/shared", "Generic"));
    let source_error = direct
        .source_for_imports(&BTreeMap::from([(
            "/deps/shared".to_owned(),
            BTreeSet::from(["Generic".to_owned()]),
        )]))
        .unwrap_err();
    assert_eq!(
        source_error,
        "projected import `/deps/shared::Generic` is ambiguous: projected Rust types `one::Generic<A>`, `two::Generic<B>`"
    );
    assert!(
        projection(vec![
            nested_dependency("one", "one::Message"),
            nested_dependency("two", "two::Message"),
        ])
        .projected_type("/deps/shared", "Message")
        .is_none()
    );

    let mut nested_reexport = projection(vec![
        nested_dependency("facade", "facade::Message"),
        nested_dependency("provider", "provider::Message"),
    ]);
    nested_reexport
        .native_owner_aliases
        .insert("facade::Message".to_owned(), "provider::Message".to_owned());
    let resolved = nested_reexport
        .projected_type("/deps/shared", "Message")
        .unwrap();
    assert_eq!(
        nested_reexport.canonical_native_type(&resolved.rust_type()),
        "provider::Message"
    );
}

fn borrowed_text(lifetime: &str) -> Type {
    Type::BorrowedRef {
        lifetime: Some(lifetime.to_owned()),
        is_mutable: false,
        type_: Box::new(Type::Primitive("str".to_owned())),
    }
}

fn boundary_function(input: Type) -> rustdoc_types::Function {
    rustdoc_types::Function {
        sig: rustdoc_types::FunctionSignature {
            inputs: vec![("text".to_owned(), input)],
            output: None,
            is_c_variadic: false,
        },
        generics: Generics {
            params: Vec::new(),
            where_predicates: Vec::new(),
        },
        header: rustdoc_types::FunctionHeader {
            is_const: false,
            is_unsafe: false,
            is_async: false,
            abi: rustdoc_types::Abi::Rust,
        },
        has_body: true,
        default_unstable: None,
    }
}

fn project_boundary_function(
    function: &rustdoc_types::Function,
    index: &HashMap<Id, rustdoc_types::Item>,
) -> Result<super::ProjectedFunction, String> {
    super::project_function(
        function,
        index,
        &HashMap::new(),
        &BTreeMap::new(),
        None,
        false,
    )
}

#[test]
fn static_ref_aliases_admit_only_shared_text() {
    let alias_id = Id(42);
    let function = boundary_function(Type::ResolvedPath(RustdocPath {
        path: "StaticText".to_owned(),
        id: alias_id,
        args: None,
    }));
    let alias = rustdoc_types::Item {
        id: alias_id,
        crate_id: 0,
        name: Some("StaticText".to_owned()),
        span: None,
        visibility: rustdoc_types::Visibility::Public,
        docs: None,
        links: HashMap::new(),
        attrs: Vec::new(),
        deprecation: None,
        const_stability: None,
        stability: None,
        inner: rustdoc_types::ItemEnum::TypeAlias(rustdoc_types::TypeAlias {
            type_: borrowed_text("'static"),
            generics: function.generics.clone(),
        }),
    };
    let mut index = HashMap::from([(alias_id, alias)]);
    let projected = project_boundary_function(&function, &index).unwrap();
    assert!(projected.parameters[0].requires_static_text_literal());

    for (is_mutable, primitive) in [(true, "str"), (false, "u32")] {
        let rustdoc_types::ItemEnum::TypeAlias(alias) =
            &mut index.get_mut(&alias_id).unwrap().inner
        else {
            unreachable!("fixture defines a type alias");
        };
        alias.type_ = Type::BorrowedRef {
            is_mutable,
            lifetime: Some("'static".to_owned()),
            type_: Box::new(Type::Primitive(primitive.to_owned())),
        };
        let failure = project_boundary_function(&function, &index).unwrap_err();
        assert!(failure.contains("requires a static reference"));
    }
}

#[test]
fn borrowed_signature_boundaries() {
    let mut function = boundary_function(borrowed_text("'input"));
    let index = HashMap::new();
    let projected = project_boundary_function(&function, &index).unwrap();
    assert_eq!(projected.parameters[0].ty, ProjectedType::String);
    assert!(projected.parameters[0].borrowed);
    assert!(!projected.parameters[0].requires_static_text_literal());
    assert_eq!(
        projected.parameters[0].borrow_lifetime.as_deref(),
        Some("'input")
    );

    function.sig.inputs[0].1 = Type::BorrowedRef {
        lifetime: None,
        is_mutable: false,
        type_: Box::new(Type::Slice(Box::new(Type::Primitive("i64".to_owned())))),
    };
    let projected = project_boundary_function(&function, &index).unwrap();
    let parameter = &projected.parameters[0];
    assert!(parameter.borrowed && !parameter.mutable_borrow && !parameter.borrowed_str);
    assert_eq!(parameter.borrow_lifetime.as_deref(), Some("'_"));
    assert!(matches!(
        &parameter.ty,
        ProjectedType::Sequence { item, .. } if item.as_ref() == &ProjectedType::Int
    ));

    let writable_slice = |primitive: &str| Type::BorrowedRef {
        lifetime: None,
        is_mutable: true,
        type_: Box::new(Type::Slice(Box::new(Type::Primitive(primitive.to_owned())))),
    };
    let mut writable = boundary_function(writable_slice("i64"));
    assert!(
        project_boundary_function(&writable, &index)
            .unwrap_err()
            .contains("same element storage")
    );
    writable.sig.inputs[0].1 = writable_slice("u8");
    let projected = project_boundary_function(&writable, &index).unwrap();
    let bytes = &projected.parameters[0];
    assert!(bytes.mutable_borrow && bytes.borrows_sequence());
    assert_eq!(bytes.ty, ProjectedType::Bytes);

    let slice = std::mem::replace(&mut function.sig.inputs[0].1, Type::Tuple(vec![]));
    function.sig.inputs[0].1 = Type::Tuple(vec![slice]);
    assert_eq!(
        project_boundary_function(&function, &index).unwrap_err(),
        "nested borrowed parameter cannot cross a projected boundary"
    );

    function.sig.inputs.clear();
    function.sig.output = Some(borrowed_text("'static"));
    assert_eq!(
        project_boundary_function(&function, &index).unwrap_err(),
        "borrowed result values require an invocation-scoped lender"
    );
}

#[test]
fn generic_paths_keep_names_and_native_identity() {
    let id = Id(1);
    let paths = HashMap::from([(
        id,
        ItemSummary {
            crate_id: 0,
            path: vec!["witness".to_owned(), "Wrapper".to_owned()],
            kind: ItemKind::Struct,
        },
    )]);
    let instantiated = |primitive: &str| {
        Type::ResolvedPath(RustdocPath {
            path: "witness::Wrapper".to_owned(),
            id,
            args: Some(Box::new(GenericArgs::AngleBracketed {
                args: vec![GenericArg::Type(Type::Primitive(primitive.to_owned()))],
                constraints: Vec::new(),
            })),
        })
    };
    let index = HashMap::new();
    let generics = BTreeMap::new();

    let left = project_type(&instantiated("u8"), &index, &paths, &generics).unwrap();
    let right = project_type(&instantiated("u16"), &index, &paths, &generics).unwrap();

    assert_ne!(left, right);
    assert!(matches!(
        left,
        ProjectedType::Foreign {
            rust_path, name, ..
        }
            if rust_path == "witness::Wrapper<u8>" && name == "Wrapper"
    ));
    assert!(matches!(
        right,
        ProjectedType::Foreign {
            rust_path, name, ..
        }
            if rust_path == "witness::Wrapper<u16>" && name == "Wrapper"
    ));
}
#[test]
fn standard_aggregates_project_recursively() {
    let vec_id = Id(1);
    let string_id = Id(2);
    let map_id = Id(3);
    let option_id = Id(4);
    let paths = HashMap::from([
        (
            vec_id,
            ItemSummary {
                crate_id: 0,
                path: vec!["alloc".to_owned(), "vec".to_owned(), "Vec".to_owned()],
                kind: ItemKind::Struct,
            },
        ),
        (
            string_id,
            ItemSummary {
                crate_id: 0,
                path: vec!["alloc".to_owned(), "string".to_owned(), "String".to_owned()],
                kind: ItemKind::Struct,
            },
        ),
        (
            map_id,
            ItemSummary {
                crate_id: 0,
                path: vec![
                    "std".to_owned(),
                    "collections".to_owned(),
                    "HashMap".to_owned(),
                ],
                kind: ItemKind::Struct,
            },
        ),
        (
            option_id,
            ItemSummary {
                crate_id: 0,
                path: vec!["core".to_owned(), "option".to_owned(), "Option".to_owned()],
                kind: ItemKind::Enum,
            },
        ),
    ]);
    let resolved = |id, path: &str, arguments: Vec<Type>| {
        Type::ResolvedPath(RustdocPath {
            path: path.to_owned(),
            id,
            args: Some(Box::new(GenericArgs::AngleBracketed {
                args: arguments.into_iter().map(GenericArg::Type).collect(),
                constraints: Vec::new(),
            })),
        })
    };
    let string = resolved(string_id, "alloc::string::String", Vec::new());
    let vector = resolved(vec_id, "alloc::vec::Vec", vec![string.clone()]);
    let map = resolved(
        map_id,
        "std::collections::HashMap",
        vec![string, Type::Primitive("u16".to_owned())],
    );
    let optional = resolved(
        option_id,
        "core::option::Option",
        vec![Type::Primitive("u16".to_owned())],
    );
    let index = HashMap::new();
    let generics = BTreeMap::new();

    assert!(matches!(
        project_type(&vector, &index, &paths, &generics).unwrap(),
        ProjectedType::Sequence { item, .. } if *item == ProjectedType::String
    ));
    assert!(matches!(
        project_type(&map, &index, &paths, &generics).unwrap(),
        ProjectedType::Mapping { key, value, ordered: false, .. }
            if *key == ProjectedType::String
                && *value == ProjectedType::RustInt("u16".to_owned())
    ));
    assert_eq!(
        project_type(&optional, &index, &paths, &generics).unwrap(),
        ProjectedType::Optional(Box::new(ProjectedType::RustInt("u16".to_owned())))
    );
    assert_eq!(
        project_type(
            &Type::Tuple(vec![
                Type::Primitive("u16".to_owned()),
                Type::Primitive("u16".to_owned()),
            ]),
            &index,
            &paths,
            &generics,
        )
        .unwrap(),
        ProjectedType::Tuple(vec![
            ProjectedType::RustInt("u16".to_owned()),
            ProjectedType::RustInt("u16".to_owned()),
        ])
    );
}

#[test]
fn method_lookup_keeps_colliding_namespaces() {
    let mut projection: Projection = serde_json::from_value(json!({
        "cache_identity": "test",
        "native_build_identity": "witness-build",
        "containment": "Unavailable",
        "dependencies": [{
            "name": "witness",
            "package": "witness",
            "version": "1.0.0",
            "declined": [],

            "items": [
                {
                    "namespace": "/deps/witness/async",
                    "name": "Response",
                    "rust_path": "witness::async::Response",
                    "docs": null,
                    "kind": {"ForeignType": {"methods": [{
                        "name": "touch",
                        "parameters": [],
                        "result": "None",
                        "error": null,
                        "is_async": false,
                        "receiver": "Borrow"
                    }]}}
                },
                {
                    "namespace": "/deps/witness/blocking",
                    "name": "Response",
                    "rust_path": "witness::blocking::Response",
                    "docs": null,
                    "kind": {"ForeignType": {"methods": [{
                        "name": "touch",
                        "parameters": [],
                        "result": "None",
                        "error": null,
                        "is_async": false,
                        "receiver": "MutableBorrow"
                    }]}}
                }
            ]
        }]
    }))
    .unwrap();

    projection.checked_calls = Handoff::produce(&projection);
    projection.dependencies.clear();
    for (namespace, receiver) in [
        ("/deps/witness/async", Receiver::Borrow),
        ("/deps/witness/blocking", Receiver::MutableBorrow),
    ] {
        let binding = projection
            .bind_native_method(namespace, "Response", None, "touch", false, false)
            .unwrap()
            .unwrap();
        assert_eq!(binding.operation().unwrap().receiver, Some(receiver));
    }
}

#[test]
fn signatures_distinguish_same_named_types() {
    let projection: Projection = serde_json::from_value(json!({
        "cache_identity": "test",
        "native_build_identity": "witness-build",
        "containment": "Unavailable",
        "dependencies": [{
            "name": "witness",
            "package": "witness",
            "version": "1.0.0",
            "declined": [],
            "items": [{
                "namespace": "/deps/witness",
                "name": "cross",
                "rust_path": "witness::cross",
                "docs": null,
                "kind": {"Function": {
                    "name": "cross",
                    "parameters": [
                        {
                            "name": "left",
                            "ty": {"Foreign": {
                                "rust_path": "witness::left::Response",
                                "name": "Response"
                            }},
                            "borrowed": false,
                            "mutable_borrow": false
                        },
                        {
                            "name": "right",
                            "ty": {"Foreign": {
                                "rust_path": "witness::right::Response",
                                "name": "Response"
                            }},
                            "borrowed": false,
                            "mutable_borrow": false
                        }
                    ],
                    "result": "None",
                    "error": null,
                    "is_async": false,
                    "receiver": null
                }}
            }]
        }]
    }))
    .unwrap();

    assert_eq!(
        projection.foreign_imports("/deps/witness"),
        BTreeMap::from([
            (
                "Response-hash-h20d8feeba582".to_owned(),
                "witness::left::Response".to_owned()
            ),
            (
                "Response-hash-h52b4adb0f322".to_owned(),
                "witness::right::Response".to_owned()
            )
        ])
    );
    let sources = projection
        .source_for_imports(&BTreeMap::from([(
            "/deps/witness".to_owned(),
            BTreeSet::from(["cross".to_owned()]),
        )]))
        .unwrap();
    assert!(sources[0].1.contains(
        "function cross; left Response-hash-h20d8feeba582, right Response-hash-h52b4adb0f322"
    ));
}

#[test]
fn rendered_throws_resolves_public_errors() {
    let namespace = "/deps/witness";
    let remote = "/deps/witness/remote";
    let ambiguous = "/deps/witness/ambiguous";
    let mut local_error = projected_foreign_type_item(namespace, "Error", "witness::Error", "read");
    let mut remote_error =
        projected_foreign_type_item(remote, "Error", "witness::remote::Error", "read");
    let mut ambiguous_first =
        projected_foreign_type_item(ambiguous, "Error", "witness::ambiguous::First", "read");
    let mut ambiguous_second =
        projected_foreign_type_item(ambiguous, "Error", "witness::ambiguous::Second", "read");
    for item in [
        &mut local_error,
        &mut remote_error,
        &mut ambiguous_first,
        &mut ambiguous_second,
    ] {
        let ProjectedKind::ForeignType { displayable, .. } = &mut item.kind else {
            unreachable!();
        };
        *displayable = true;
    }
    let ProjectedKind::ForeignType { methods, .. } = &mut local_error.kind else {
        unreachable!();
    };
    methods[0].receiver = Some(Receiver::Borrow);
    methods[0].error = Some("witness::remote::Error".to_owned());
    let callable = |name: &str, error: &str| {
        let mut item = projected_function_item(namespace, name, &format!("witness::{name}"));
        let ProjectedKind::Function(function) = &mut item.kind else {
            unreachable!();
        };
        function.error = Some(error.to_owned());
        item
    };
    let projection: Projection = serde_json::from_value(json!({
        "cache_identity": "render-errors",
        "native_build_identity": "witness-build",
        "containment": "Unavailable",
        "dependencies": [{
            "name": "witness",
            "package": "witness",
            "version": "1.0.0",
            "declined": [],
            "items": [
                local_error,
                callable("ambiguous", "witness::ambiguous::First"),
                callable("external", "witness::remote::Error"),
                callable("hidden", "witness::hidden::Error"),
                callable("local", "witness::Error"),
                callable("opaque", "Error"),
                ambiguous_first,
                ambiguous_second,
                remote_error,
            ],
        }],
    }))
    .unwrap();
    let sources = projection
        .source_for_imports_with_members(
            &BTreeMap::from([(
                namespace.to_owned(),
                BTreeSet::from(
                    ["ambiguous", "external", "hidden", "local", "opaque"].map(str::to_owned),
                ),
            )]),
            &ProjectedMemberDemands::from([(
                (namespace.to_owned(), "Error".to_owned()),
                BTreeSet::from(["read".to_owned()]),
            )]),
        )
        .unwrap()
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    assert!(sources[remote].contains("class Error\n"));
    let caller = &sources[namespace];
    let remote_alias = caller
        .lines()
        .find_map(|line| line.strip_prefix("from /deps/witness/remote import Error as "))
        .unwrap();
    assert_ne!(remote_alias, "Error");
    assert!(caller.contains("class Error\n"));
    assert!(caller.contains("function local throws Error;"));
    assert!(caller.contains(&format!("function external throws {remote_alias};")));
    assert!(caller.contains(&format!("    function read throws {remote_alias};")));
    assert!(caller.contains("function hidden throws dependency-error;"));
    assert!(caller.contains("function opaque throws dependency-error;"));
    assert!(caller.contains("function ambiguous throws dependency-error;"));
    assert!(!sources.contains_key(ambiguous));
    assert!(!caller.contains("/deps/witness/hidden"));
}

#[test]
fn wider_primitives_project_without_narrowing() {
    let paths = HashMap::new();
    let index = HashMap::new();
    let generics = BTreeMap::new();

    assert_eq!(
        project_type(&Type::Primitive("u8".to_owned()), &index, &paths, &generics).unwrap(),
        ProjectedType::RustInt("u8".to_owned())
    );
    assert_eq!(
        project_type(
            &Type::Primitive("f32".to_owned()),
            &index,
            &paths,
            &generics
        )
        .unwrap(),
        ProjectedType::Float32
    );
    assert_eq!(
        project_type(
            &Type::Primitive("char".to_owned()),
            &index,
            &paths,
            &generics
        )
        .unwrap(),
        ProjectedType::Char
    );
}

#[test]
fn dynamic_traits_reject_multiple_non_auto() {
    let bound = |id, path: &str| GenericBound::TraitBound {
        trait_: RustdocPath {
            path: path.to_owned(),
            id: Id(id),
            args: None,
        },
        generic_params: Vec::new(),
        modifier: TraitBoundModifier::None,
    };
    let bounds = [bound(1, "witness::One"), bound(2, "witness::Two")];
    let error =
        projectable_interface_bound(&bounds, &HashMap::new(), &HashMap::new(), None).unwrap_err();
    assert_eq!(
        error,
        "generic input requires one projectable interface bound"
    );
}
#[test]
fn associated_cycles_and_finite_chains() {
    let owner = ProjectedType::Foreign {
        rust_path: "provider::Request".to_owned(),
        base_rust_path: "provider::Request".to_owned(),
        name: "Request".to_owned(),
        arguments: Vec::new(),
    };
    let associated = |owner: &str, member: &str| {
        ProjectedType::Associated(ProjectedAssociatedTypeRef {
            owner: owner.to_owned(),
            owner_type: None,
            owner_arguments: Vec::new(),
            trait_rust_path: Some("provider::Protocol".to_owned()),
            trait_arguments: Vec::new(),
            member: member.to_owned(),
        })
    };
    let recipe = |member: &str, ty| ProjectedAssociatedImplementation {
        owner_rust_path: "provider::Request".to_owned(),
        owner_pattern: owner.clone(),
        trait_rust_path: "provider::Protocol".to_owned(),
        trait_arguments: Vec::new(),
        member: member.to_owned(),
        ty,
        requires_native_selection: false,
    };
    let result = associated("T", "First");
    let substitutions = BTreeMap::from([("T".to_owned(), owner.clone())]);
    let mut equations = [
        recipe("First", associated("Self", "Second")),
        recipe("Second", associated("Self", "First")),
    ];
    assert_eq!(
        normalize_associated_result(&result, &substitutions, equations.iter(), None),
        Err(AssociatedNormalizationError::Unsupported),
    );
    equations[1].ty = ProjectedType::Bool;
    assert_eq!(
        normalize_associated_result(&result, &substitutions, equations.iter(), None),
        Ok(ProjectedType::Bool),
    );
    let result = ProjectedType::Generic("A".to_owned());
    let cyclic_substitutions = BTreeMap::from([
        ("A".to_owned(), ProjectedType::Generic("B".to_owned())),
        ("B".to_owned(), ProjectedType::Generic("A".to_owned())),
    ]);
    assert_eq!(
        normalize_associated_result(&result, &cyclic_substitutions, std::iter::empty(), None),
        Err(AssociatedNormalizationError::Unsupported),
    );
    let finite_substitutions = BTreeMap::from([
        ("A".to_owned(), ProjectedType::Generic("B".to_owned())),
        ("B".to_owned(), ProjectedType::Bool),
    ]);
    assert_eq!(
        normalize_associated_result(&result, &finite_substitutions, std::iter::empty(), None),
        Ok(ProjectedType::Bool),
    );
}
#[test]
fn associated_results_reject_ambiguity() {
    let mut projection = associated_reply_projection();
    let owner = ProjectedType::Foreign {
        rust_path: "provider::protocol::Request<u32>".to_owned(),
        base_rust_path: "provider::protocol::Request".to_owned(),
        name: "Request".to_owned(),
        arguments: vec![ProjectedType::Int],
    };
    for ty in [ProjectedType::Bool, ProjectedType::String] {
        projection.dependencies[0].associated_implementations.push(
            ProjectedAssociatedImplementation {
                owner_rust_path: "provider::protocol::Request".to_owned(),
                owner_pattern: ProjectedType::Foreign {
                    rust_path: "provider::protocol::Request".to_owned(),
                    base_rust_path: "provider::protocol::Request".to_owned(),
                    name: "Request".to_owned(),
                    arguments: vec![ProjectedType::Generic("R".to_owned())],
                },
                trait_rust_path: "provider::text::Reply".to_owned(),
                trait_arguments: vec![ProjectedType::Generic("R".to_owned())],
                member: "Response".to_owned(),
                ty,
                requires_native_selection: false,
            },
        );
    }
    let result = ProjectedType::Associated(ProjectedAssociatedTypeRef {
        owner: "T".to_owned(),
        owner_type: None,
        owner_arguments: Vec::new(),
        trait_rust_path: Some("provider::text::Reply".to_owned()),
        trait_arguments: vec![ProjectedType::Int],
        member: "Response".to_owned(),
    });
    assert_eq!(
        projection.normalize_associated_result(
            &result,
            &BTreeMap::from([("T".to_owned(), owner)]),
            None,
        ),
        Err(AssociatedNormalizationError::Ambiguous)
    );
}

fn associated_reply_projection() -> Projection {
    let recipe = |trait_rust_path: &str, ty| ProjectedAssociatedImplementation {
        owner_rust_path: "provider::protocol::Request".to_owned(),
        owner_pattern: ProjectedType::Foreign {
            rust_path: "provider::protocol::Request".to_owned(),
            name: "Request".to_owned(),
            base_rust_path: "provider::protocol::Request".to_owned(),
            arguments: vec![ProjectedType::Generic("R".to_owned())],
        },
        trait_rust_path: trait_rust_path.to_owned(),
        trait_arguments: vec![ProjectedType::Generic("TraitArg".to_owned())],
        member: "Response".to_owned(),
        ty,
        requires_native_selection: false,
    };
    Projection {
        cache_identity: "associated-output-recipes".to_owned(),
        dependency_snapshot: None,
        native_build_identity: ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        content_hash: String::new(),
        dependencies: vec![ProjectedDependency {
            name: "provider".to_owned(),
            package: "provider".to_owned(),
            version: "1.0.0".to_owned(),
            items: Vec::new(),
            declined: Vec::new(),
            native_alias_identities: BTreeMap::new(),
            associated_implementations: vec![
                recipe(
                    "provider::text::Reply",
                    ProjectedType::Generic("R".to_owned()),
                ),
                recipe("provider::count::Reply", ProjectedType::Int),
                ProjectedAssociatedImplementation {
                    owner_rust_path: "provider::protocol::Request".to_owned(),
                    owner_pattern: ProjectedType::Reference {
                        inner: Box::new(ProjectedType::Foreign {
                            rust_path: "provider::protocol::Request".to_owned(),
                            name: "Request".to_owned(),
                            base_rust_path: "provider::protocol::Request".to_owned(),
                            arguments: vec![ProjectedType::Generic("R".to_owned())],
                        }),
                        mutable: false,
                        lifetime: None,
                    },
                    trait_rust_path: "provider::text::Reply".to_owned(),
                    trait_arguments: vec![ProjectedType::Generic("TraitArg".to_owned())],
                    member: "Response".to_owned(),
                    ty: ProjectedType::Char,
                    requires_native_selection: false,
                },
            ],
            partial_declines: Vec::new(),
        }],
        native_owner_aliases: BTreeMap::new(),
        containment: Containment::Enforced,
        bound_dependencies: Vec::new(),
        source: ProjectionSource::default(),
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution::default(),
        removed: Vec::new(),
    }
}

#[test]
fn associated_outputs_and_owner_identity() {
    let projection = associated_reply_projection();
    let substitutions = BTreeMap::from([
        (
            "T".to_owned(),
            ProjectedType::Foreign {
                rust_path: "client_alias::Request<string>".to_owned(),
                name: "Request".to_owned(),
                base_rust_path: "provider::protocol::Request".to_owned(),
                arguments: vec![ProjectedType::String],
            },
        ),
        ("X".to_owned(), ProjectedType::String),
    ]);
    let result = |trait_rust_path: &str| {
        ProjectedType::Optional(Box::new(ProjectedType::Sequence {
            rust_path: "Vec".to_owned(),
            item: Box::new(ProjectedType::Associated(ProjectedAssociatedTypeRef {
                owner: "T".to_owned(),
                owner_type: None,
                owner_arguments: Vec::new(),
                trait_rust_path: Some(trait_rust_path.to_owned()),
                trait_arguments: vec![ProjectedType::Generic("X".to_owned())],
                member: "Response".to_owned(),
            })),
        }))
    };
    let text_result = result("provider::text::Reply");
    let text = projection
        .normalize_associated_result(&text_result, &substitutions, None)
        .unwrap();
    let count = projection
        .normalize_associated_result(&result("provider::count::Reply"), &substitutions, None)
        .unwrap();
    let mut reference_substitutions = substitutions.clone();
    reference_substitutions.insert(
        "T".to_owned(),
        ProjectedType::Reference {
            inner: Box::new(substitutions["T"].clone()),
            mutable: false,
            lifetime: None,
        },
    );
    let reference_result = projection
        .normalize_associated_result(&text_result, &reference_substitutions, None)
        .unwrap();
    let reference_obligations = projection
        .associated_equality_obligations(&text_result, &reference_substitutions, None)
        .unwrap();
    assert!(matches!(
        &reference_obligations[0].owner,
        ProjectedType::Reference { inner, mutable: false, .. }
            if inner.rust_type() == "provider::protocol::Request<String>"
    ));
    assert_eq!(reference_result.rust_type(), "Option<Vec<char>>");
    let obligations = projection
        .associated_equality_obligations(&text_result, &substitutions, None)
        .unwrap();
    assert_eq!(obligations[0].owner_parameter.as_deref(), Some("T"));
    assert_eq!(obligations[0].trait_rust_path, "provider::text::Reply");
    assert_eq!(obligations[0].trait_arguments, vec![ProjectedType::String]);
    assert_eq!(obligations[0].member, "Response");
    assert_eq!(obligations[0].result, ProjectedType::String);
    assert_eq!(text.rust_type(), "Option<Vec<String>>");
    assert_eq!(count.rust_type(), "Option<Vec<i64>>");
}
