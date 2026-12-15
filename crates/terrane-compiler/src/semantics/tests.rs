use super::prelude::*;
use crate::package::RustDependency;
use crate::rust_interop::projection::{
    Containment, DeclinedItem, NativeInterfaceInventory, ProjectedBoundaryCapabilities,
    ProjectedDependency, ProjectedItem, ProjectedKind, Projection, ProjectionResolution,
    ProjectionSource, checked_calls::Handoff,
};

mod native_identity_storage;

fn ambiguous_projection() -> Projection {
    let dependency = |package: &str, rust_path: &str, send: bool| ProjectedDependency {
        name: package.to_owned(),
        native_alias_identities: BTreeMap::new(),
        package: package.to_owned(),
        version: "1.0.0".to_owned(),
        items: vec![ProjectedItem {
            namespace: "/deps/shared".to_owned(),
            name: "Generic".to_owned(),
            rust_path: rust_path.to_owned(),
            docs: None,
            kind: ProjectedKind::ForeignType {
                generic_parameters: Vec::new(),
                constructor: None,
                methods: Vec::new(),
                static_methods: Vec::new(),
                constants: Vec::new(),
                cloneable: false,
                copyable: false,
                send,
                sync: false,
                boundary: ProjectedBoundaryCapabilities::default(),
                fields: Vec::new(),
                borrowed_view: false,
                native_view_type: None,
                enum_payload: None,
                displayable: false,
            },
        }],
        declined: Vec::new(),
        associated_implementations: Vec::new(),
        partial_declines: Vec::new(),
    };
    Projection {
        native_owner_aliases: BTreeMap::default(),
        cache_identity: "ambiguous-semantics".to_owned(),
        dependency_snapshot: None,
        native_build_identity: terrane_interface_ir::native::ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        content_hash: String::new(),
        dependencies: vec![
            dependency("one", "one::Generic<A>", true),
            dependency("two", "two::Generic<B>", false),
        ],
        bound_dependencies: Vec::new(),
        containment: Containment::Enforced,
        source: ProjectionSource::default(),
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution::default(),
        removed: Vec::new(),
    }
}

#[test]
fn same_name_import_aliases_rejected_at_every_depth() {
    for source in [
        "namespace app\nfrom /core/types import int as int\n",
        "namespace app\nfrom /core/types import string, int as int\n",
        "namespace app\nfunction main;\n    from /core/types import int as int\n",
    ] {
        let package = Package::implicit("main.trn", source.to_owned());
        let failure = analyze(&package).expect_err("an explicit alias must change the spelling");
        assert_eq!(failure.diagnostics[0].code.as_ref(), "S2063");
        let span = failure.diagnostics[0]
            .primary
            .expect("alias diagnostic span");
        assert_eq!(&source[span.start..span.end], "int");
        assert_eq!(span.start, source.rfind("int").unwrap());
    }
}

#[test]
fn ambiguous_projected_import_names_every_rust_identity() {
    let package = Package::implicit(
        "main.trn",
        "namespace app\nfrom /deps/shared import Generic\n".to_owned(),
    );
    let failure = analyze_with_projection(&package, ambiguous_projection()).unwrap_err();
    assert_eq!(failure.diagnostics[0].code.as_ref(), "S2056");
    for identity in ["one::Generic<A>", "two::Generic<B>"] {
        assert!(failure.diagnostics[0].message.contains(identity));
    }
}

#[test]
fn local_function_value_preserves_callable_result_type() {
    let package = Package::implicit(
        "main.trn",
        "namespace app\nfunction first int;\n    function helper int;\n        return 1\n    value = helper;\n    return value\n".to_owned(),
    );
    let semantic = analyze(&package).expect("the local function call has the declared int result");
    let value = semantic
        .units
        .iter()
        .filter(|unit| !unit.bundled)
        .flat_map(|unit| &unit.typed_bindings)
        .find(|binding| binding.name == "value")
        .unwrap();
    assert_eq!(value.value_type, ValueType::Scalar(ScalarType::Int));
}

#[test]
fn local_function_value_rejects_incompatible_enclosing_result() {
    let package = Package::implicit(
        "main.trn",
        "namespace app\nfunction first string;\n    function helper int;\n        return 1\n    value = helper;\n    return value\n".to_owned(),
    );
    let failure = analyze(&package).expect_err("int callable must not satisfy string result");
    assert_eq!(failure.diagnostics[0].code.as_ref(), "T0015");
}

#[test]
fn ambiguous_projected_destination_names_every_rust_identity() {
    let semantic = analyze_with_projection(
        &Package::implicit("main.trn", "namespace app\n".to_owned()),
        ambiguous_projection(),
    )
    .unwrap();

    let error = destination_projected_type(
        &semantic,
        &ValueType::Object(ObjectIdentity::new("/deps/shared", "Generic")),
    )
    .unwrap_err();

    assert_eq!(
        error,
        "projected object `/deps/shared::Generic` is ambiguous: projected Rust types `one::Generic<A>`, `two::Generic<B>`"
    );
}

#[test]
fn projected_reexports_precede_authored_imports() {
    let mut projection = ambiguous_projection();
    for (dependency, namespace) in projection
        .dependencies
        .iter_mut()
        .zip(["/deps/facade", "/deps/provider"])
    {
        dependency.name = namespace.trim_start_matches("/deps/").to_owned();
        dependency.package = dependency.name.clone();
        dependency.items[0].namespace = namespace.to_owned();
        dependency.items[0].rust_path = "provider::Generic".to_owned();
    }
    let mut renamed = projection.dependencies[1].items[0].clone();
    renamed.name = "PublicGeneric".to_owned();
    projection.dependencies[1].items.push(renamed);
    let mut package = Package::implicit(
        "main.trn",
        concat!(
            "namespace app\n",
            "from /deps/provider import Generic as ProviderGeneric, PublicGeneric\n",
            "from /deps/facade import Generic as FacadeGeneric\n",
        )
        .to_owned(),
    );
    for name in ["provider", "facade"] {
        package.rust_dependencies.push(RustDependency {
            name: name.to_owned(),
            package: name.to_owned(),
            version: "=1.0.0".to_owned(),
            features: Vec::new(),
            default_features: false,
            target: None,
            effects: Vec::new(),
        });
    }
    let semantic = analyze_with_projection(&package, projection).unwrap();
    let symbols = &semantic.namespaces["/app"].symbols;
    assert_eq!(
        symbols["ProviderGeneric"].identity,
        symbols["FacadeGeneric"].identity
    );
    assert_eq!(
        symbols["PublicGeneric"].identity,
        symbols["FacadeGeneric"].identity
    );
    assert_eq!(
        semantic.namespaces["/deps/provider"].symbols["PublicGeneric"].identity,
        symbols["FacadeGeneric"].identity
    );
}

#[test]
fn published_field_keeps_caller_origin() {
    use crate::rust_interop::projection::{
        ProjectedField, ProjectedFieldConversion, ProjectedType,
    };

    let mut projection = ambiguous_projection();
    projection.dependencies.truncate(1);
    let item = &mut projection.dependencies[0].items[0];
    item.namespace = "/deps/one".to_owned();
    item.name = "Counter".to_owned();
    item.rust_path = "one::Counter".to_owned();
    let ProjectedKind::ForeignType { fields, .. } = &mut item.kind else {
        unreachable!();
    };
    fields.push(ProjectedField {
        name: "count".to_owned(),
        rust_name: "count".to_owned(),
        ty: ProjectedType::Bool,
        rust_type: "bool".to_owned(),
        conversion: ProjectedFieldConversion::Identity,
    });
    projection.interface_inventory = NativeInterfaceInventory::produce(&projection);
    let ProjectedKind::ForeignType { fields, .. } = &mut projection.dependencies[0].items[0].kind
    else {
        unreachable!();
    };
    fields[0].ty = ProjectedType::String;
    let text = concat!(
        "namespace app\n",
        "from /deps/one import Counter as NativeCounter\n",
        "function flag bool; counter ref NativeCounter\n",
        "    return counter.count\n",
        "function caller; counter ref NativeCounter\n",
        "    answer = flag; counter\n",
    );
    let mut package = Package::implicit("main.trn", text.to_owned());
    package.rust_dependencies.push(RustDependency {
        name: "one".to_owned(),
        package: "one".to_owned(),
        version: "=1.0.0".to_owned(),
        features: Vec::new(),
        default_features: false,
        target: None,
        effects: Vec::new(),
    });
    let semantic = analyze_with_projection(&package, projection).unwrap();
    let native = semantic
        .units
        .iter()
        .find(|unit| unit.namespace == "/deps/one")
        .unwrap();
    let counter = native
        .descriptors
        .iter()
        .find(|descriptor| descriptor.name == "Counter")
        .unwrap();
    assert_eq!(
        counter.fields[0].value_type,
        ValueType::Scalar(ScalarType::Bool)
    );
    assert_eq!(counter.fields[0].span.file, native.source.id());

    let source = semantic
        .units
        .iter()
        .find(|unit| unit.namespace == "/app")
        .unwrap();
    let function = semantic.namespaces["/app"].symbols["flag"]
        .declaration_span
        .unwrap();
    assert_eq!(function.file, package.units[0].source.id());
    assert!(
        source.source.text()[function.start..function.end]
            .starts_with("function flag bool; counter ref NativeCounter\n")
    );
    let answer = source
        .typed_bindings
        .iter()
        .find(|binding| binding.name == "answer")
        .unwrap();
    assert_eq!(answer.value_type, ValueType::Scalar(ScalarType::Bool));
}

fn unavailable_projection() -> Projection {
    Projection {
        native_owner_aliases: BTreeMap::default(),
        cache_identity: "unavailable-semantics".to_owned(),
        content_hash: String::new(),
        dependency_snapshot: None,
        native_build_identity: terrane_interface_ir::native::ResolvedBuildId::new(""),
        checked_calls: Handoff::default(),
        interface_inventory: NativeInterfaceInventory::default(),
        dependencies: vec![ProjectedDependency {
            name: "shared".to_owned(),
            native_alias_identities: BTreeMap::new(),
            package: "shared".to_owned(),
            version: "1.0.0".to_owned(),
            items: Vec::new(),
            declined: vec![DeclinedItem {
                rust_path: "shared::Missing".to_owned(),
                reason: "requires a compiler capability".to_owned(),
            }],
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
    }
}

fn package_with_unavailable_import(source: &str) -> Package {
    let mut package = Package::implicit("main.trn", source.to_owned());
    package.rust_dependencies.push(RustDependency {
        name: "shared".to_owned(),
        package: "shared".to_owned(),
        version: "=1.0.0".to_owned(),
        features: Vec::new(),
        default_features: false,
        target: None,
        effects: Vec::new(),
    });
    package
}

#[test]
fn unused_unavailable_projected_import_does_not_fail_analysis() {
    let package = package_with_unavailable_import(
        "namespace app\nfrom /deps/shared import Missing\nfunction main;\n    return\n",
    );

    analyze_with_projection(&package, unavailable_projection()).unwrap();
}

#[test]
fn demanded_unavailable_projected_import_fails_at_the_demand() {
    let package = package_with_unavailable_import(
        "namespace app\nfrom /deps/shared import Missing\nfunction main;\n    print; Missing\n",
    );

    let failure = analyze_with_projection(&package, unavailable_projection()).unwrap_err();

    assert_eq!(failure.diagnostics[0].code.as_ref(), "S2029");
    let primary = failure.diagnostics[0].primary.unwrap();
    assert_eq!(
        &package.units[0].source.text()[primary.start..primary.end],
        "Missing"
    );
}

#[test]
fn compiler_owned_declarations_require_kebab_case() {
    let package = Package::implicit(
        "main.trn",
        "namespace app\nfunction NotKebab;\n  return\nfunction main;\n  return\n".to_owned(),
    );
    let mut semantic = analyze(&package).unwrap();
    semantic.units[0].bundled = true;

    let failure = validate_compiler_owned_names(&semantic.units).unwrap_err();
    assert_eq!(failure.diagnostics[0].code.as_ref(), "S2018");
    assert_eq!(
        failure.diagnostics[0].message,
        "compiler-owned declaration `NotKebab` is not kebab-case"
    );
}

#[test]
fn authored_name_style_is_an_opt_in_warning() {
    let package = Package::implicit(
        "main.trn",
        "namespace app\nfunction main;\n  Answer = 42\n  print; Answer\n".to_owned(),
    );
    let semantic = analyze(&package).unwrap();

    assert_eq!(warnings(&semantic, false, false), Vec::new());
    let diagnostics = warnings(&semantic, true, false);
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.code.as_ref() == "S2018"
            && diagnostic.message == "declared name `Answer` is not kebab-case"
            && diagnostic.severity == crate::Severity::Warning
    }));
}

#[test]
fn name_style_warnings_only_cover_authored_declarations() {
    use crate::rust_interop::projection::{ProjectedFunction, ProjectedType, Receiver};

    let mut projection = ambiguous_projection();
    projection.dependencies.truncate(1);
    let dependency = &mut projection.dependencies[0];
    let mut child = dependency.items[0].clone();
    child.namespace = "/deps/one".to_owned();
    child.name = "ForeignChild".to_owned();
    child.rust_path = "one::ForeignChild".to_owned();
    let parent = &mut dependency.items[0];
    parent.namespace = "/deps/one".to_owned();
    parent.name = "ForeignType".to_owned();
    parent.rust_path = "one::ForeignType".to_owned();
    if let ProjectedKind::ForeignType { methods, .. } = &mut parent.kind {
        methods.push(ProjectedFunction {
            checked_native: false,
            conditional_factory: None,
            scoped_await: None,
            receiver_bounds: Vec::new(),
            native_owner: None,
            native_path: None,
            name: "ReadChild".to_owned(),
            generic_parameters: Vec::new(),
            operation_owner_generics: Vec::new(),
            rust_generic_arguments: Vec::new(),
            parameters: Vec::new(),
            result: ProjectedType::Foreign {
                rust_path: "one::ForeignChild".to_owned(),
                name: "ForeignChild".to_owned(),
                base_rust_path: "one::ForeignChild".to_owned(),
                arguments: Vec::new(),
            },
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
        });
    }
    // Resolved inventories are ordered by namespace and name for lookup.
    dependency.items.insert(0, child);
    let mut package = Package::implicit(
        "main.trn",
        concat!(
            "namespace app\n",
            "from /deps/one import ForeignType\n",
            "function main;\n",
            "  Answer = 42\n",
            "  callback = function int;\n",
            "    return 1\n",
            "  print; Answer\n",
            "function read-child; value ForeignType\n",
            "  child = value.ReadChild\n",
        )
        .to_owned(),
    );
    package.rust_dependencies.push(RustDependency {
        name: "one".to_owned(),
        package: "one".to_owned(),
        version: "=1.0.0".to_owned(),
        features: Vec::new(),
        default_features: false,
        target: None,
        effects: Vec::new(),
    });
    let semantic = analyze_with_projection(&package, projection).unwrap();

    let diagnostics = warnings(&semantic, true, false);
    let style = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code.as_ref() == "S2018")
        .expect("authored Answer binding remains a warning");
    assert_eq!(style.message, "declared name `Answer` is not kebab-case");
    let answer = semantic.units[0].source.text().find("Answer = 42").unwrap();
    assert_eq!(style.primary.unwrap().start, answer);
    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code.as_ref() == "S2018")
            .count(),
        1
    );
}

#[test]
fn authored_class_style_uses_defining_span() {
    let mut package = Package::implicit(
        "main.trn",
        concat!(
            "namespace app\n",
            "from /app/shape import BadShape\n",
            "function main;\n",
            "  return\n",
            "function use-bad-shape; value BadShape\n",
            "  return\n",
        )
        .to_owned(),
    );
    package.units.push(crate::SourceUnit {
        relative_path: std::path::PathBuf::from("shape.trn"),
        source: crate::SourceFile::new(
            1,
            std::path::PathBuf::from("shape.trn"),
            "namespace app/shape\nclass BadShape\n".to_owned(),
        ),
        expected_namespace: None,
        prelude: true,
        role: crate::package::SourceRole::Production,
    });
    let semantic = analyze(&package).unwrap();
    let diagnostics = warnings(&semantic, true, false);
    let style = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code.as_ref() == "S2018")
        .collect::<Vec<_>>();
    assert_eq!(style.len(), 1);
    let diagnostic = style[0];
    let span = diagnostic.primary.unwrap();
    let shape = semantic
        .units
        .iter()
        .find(|unit| unit.source.path().ends_with("shape.trn"))
        .unwrap();
    assert_eq!(span.file, shape.source.id());
    assert_eq!(
        span.start,
        shape.source.text().find("class BadShape").unwrap()
    );
}

#[test]
fn unused_top_level_function_warning_is_opt_in() {
    let package = Package::implicit(
        "main.trn",
        "namespace app\nfunction helper;\n  print; 1\nfunction main;\n  print; 2\n".to_owned(),
    );
    let semantic = analyze(&package).unwrap();

    assert_eq!(warnings(&semantic, false, false), Vec::new());
    let diagnostics = warnings(&semantic, false, true);
    assert_eq!(
        diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code.as_ref())
            .collect::<Vec<_>>(),
        vec!["W4005"]
    );
}

#[test]
fn task_write_liveness_preserves_unread_overwrites() {
    let source = concat!(
        "namespace task-liveness\n",
        "async function value int; item int\n",
        "    return item\n",
        "async function main;\n",
        "    pending = (value; 1)\n",
        "    _ = await pending\n",
        "    pending = (value; 2)\n",
        "    pending = (value; 3)\n",
        "    _ = await pending\n",
    );
    let semantic = analyze(&Package::implicit("main.trn", source.to_owned())).unwrap();
    let diagnostics = warnings(&semantic, false, false);
    assert_eq!(
        diagnostics
            .iter()
            .map(|warning| (warning.code.as_ref(), warning.primary.unwrap().start,))
            .collect::<Vec<_>>(),
        vec![("W4002", source.find("pending = (value; 2)").unwrap())],
    );
}

#[test]
fn repeated_loop_target_reads_match_each_declaration() {
    let source = concat!(
        "namespace loop-liveness\n",
        "from /core/collections import range\n",
        "function main;\n",
        "    for index in (range; 0, 2)\n",
        "        print; index\n",
        "    for index in (range; 0, 2)\n",
        "        print; index\n",
        "    for index in (range; 0, 2)\n",
        "        print; index\n",
    );
    let semantic = analyze(&Package::implicit("main.trn", source.to_owned())).unwrap();
    assert_eq!(warnings(&semantic, false, false), Vec::new());
}

#[test]
fn object_union_arm_identity_follows_import_aliases() {
    let package = Package::implicit(
        "main.trn",
        concat!(
            "namespace app\n",
            "from /core/errors import throwable as first, throwable as second\n",
            "function main;\n",
            "  return\n",
        )
        .to_owned(),
    );
    let semantic = analyze(&package).unwrap();
    let unit = &semantic.units[0];
    let first = unit.source.text().find("first").unwrap();
    let second = unit.source.text().find("second").unwrap();

    assert_eq!(
        union_arm_identity(&semantic, unit, "first", first),
        union_arm_identity(&semantic, unit, "second", second),
    );
}

#[test]
fn arbitrary_object_optional_types_are_semantic_values() {
    let package = Package::implicit(
            "main.trn",
            "namespace app\nclass widget\nfunction maybe widget|none;\n  return none\nfunction main;\n  value widget|none = maybe;\n  return\n".to_owned(),
        );
    let semantic = analyze(&package).unwrap();
    let maybe = semantic.units[0]
        .functions
        .iter()
        .find(|function| function.name == "maybe")
        .unwrap();

    assert!(matches!(
        &maybe.return_type,
        Some(ValueType::Optional(inner))
            if matches!(inner.as_ref(), ValueType::Object(identity) if identity.name == "widget")
    ));
}

#[test]
fn source_map_application_does_not_select_unrelated_native_map() {
    use crate::rust_interop::projection::{
        ProjectedFunction, ProjectedGenericParameter, ProjectedType,
    };

    let mut projection = ambiguous_projection();
    projection.dependencies.truncate(1);
    projection.dependencies[0].items = vec![ProjectedItem {
        namespace: "/deps/one".to_owned(),
        name: "map".to_owned(),
        rust_path: "one::map".to_owned(),
        docs: None,
        kind: ProjectedKind::Function(ProjectedFunction {
            checked_native: false,
            conditional_factory: None,
            scoped_await: None,
            receiver_bounds: Vec::new(),
            native_owner: None,
            native_path: None,
            name: "map".to_owned(),
            generic_parameters: ["K", "V"]
                .into_iter()
                .map(|name| ProjectedGenericParameter {
                    name: name.to_owned(),
                    input_selected: true,
                    rust_bounds: Vec::new(),
                    default: None,
                })
                .collect(),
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
        }),
    }];
    let mut package = Package::implicit(
        "main.trn",
        concat!(
            "namespace app\n",
            "from /core/collections import map\n",
            "from /deps/one import map as native-map\n",
            "class widget\n",
            "function read widget; fields map of string, widget\n",
            "    found = fields['one']\n",
            "    return found\n",
        )
        .to_owned(),
    );
    package.rust_dependencies.push(RustDependency {
        name: "one".to_owned(),
        package: "one".to_owned(),
        version: "=1.0.0".to_owned(),
        features: Vec::new(),
        default_features: false,
        target: None,
        effects: Vec::new(),
    });
    let semantic = analyze_with_projection(&package, projection)
        .expect("a source map descriptor is not a same-named native callable");
    let found = semantic
        .units
        .iter()
        .filter(|unit| !unit.bundled)
        .flat_map(|unit| &unit.typed_bindings)
        .find(|binding| binding.name == "found")
        .unwrap();
    assert_eq!(
        found.value_type,
        ValueType::Object(ObjectIdentity::new("/app", "widget")),
    );
}

fn checked_call_fixture() -> (Package, Projection) {
    use crate::rust_interop::projection::{
        ProjectedFunction, ProjectedParameter, ProjectedType, Receiver, checked_calls,
    };

    let mut projection = ambiguous_projection();
    projection.native_build_identity =
        terrane_interface_ir::native::ResolvedBuildId::new("checked-build");
    projection.dependencies.truncate(1);
    let owner = &mut projection.dependencies[0].items[0];
    owner.namespace = "/deps/one".to_owned();
    owner.name = "Counter".to_owned();
    owner.rust_path = "one::Counter".to_owned();
    let ProjectedKind::ForeignType { methods, .. } = &mut owner.kind else {
        unreachable!()
    };
    methods.push(ProjectedFunction {
        checked_native: true,
        conditional_factory: None,
        scoped_await: None,
        native_owner: Some(owner.rust_path.clone()),
        native_path: None,
        name: "reserve".to_owned(),
        parameters: vec![ProjectedParameter {
            name: "additional".to_owned(),
            ty: ProjectedType::RustInt("usize".to_owned()),
            borrow_lifetime: None,
            borrowed: false,
            mutable_borrow: false,
            borrowed_str: false,
            generic_parameter: None,
            generic_bounds: Vec::new(),
            generic_interface: None,
            associated_type: None,
        }],
        generic_parameters: Vec::new(),
        receiver_bounds: Vec::new(),
        operation_owner_generics: Vec::new(),
        rust_generic_arguments: Vec::new(),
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
        receiver: Some(Receiver::MutableBorrow),
    });
    projection.checked_calls = checked_calls::Handoff::produce(&projection);
    let mut package = Package::implicit(
        "main.trn",
        concat!(
            "namespace app\n",
            "from /deps/one import Counter\n",
            "function reserve; value shared ref Counter, amount int\n",
            "    value.reserve; amount\n",
        )
        .to_owned(),
    );
    package.rust_dependencies.push(RustDependency {
        name: "one".to_owned(),
        package: "one".to_owned(),
        version: "=1.0.0".to_owned(),
        features: Vec::new(),
        default_features: false,
        target: None,
        effects: Vec::new(),
    });
    (package, projection)
}

#[test]
fn checked_call_cannot_rediscover_a_binding() {
    let (package, projection) = checked_call_fixture();
    let mut no_binding = projection.clone();
    let mut wire = serde_json::to_value(&no_binding.checked_calls).unwrap();
    wire["methods"]["/deps/one"]["Counter"]["reserve"][0]["binding"] = serde_json::Value::Null;
    no_binding.checked_calls = serde_json::from_value(wire).unwrap();

    let mut wrong_declaration = projection.clone();
    let mut wire = serde_json::to_value(&projection.checked_calls).unwrap();
    wire["methods"]["/deps/one"]["Counter"]["reserve"][0]["declaration"]["id"]["owner"] =
        serde_json::Value::String("OtherCounter".to_owned());
    wrong_declaration.checked_calls = serde_json::from_value(wire).unwrap();

    let mut stale_signature = projection.clone();
    let mut wire = serde_json::to_value(&projection.checked_calls).unwrap();
    wire["methods"]["/deps/one"]["Counter"]["reserve"][0]["declaration"]["signature"]["params"]
        [0]["name"] = serde_json::Value::String("count".to_owned());
    stale_signature.checked_calls = serde_json::from_value(wire).unwrap();

    let mut other_build = projection;
    other_build.native_build_identity =
        terrane_interface_ir::native::ResolvedBuildId::new("foreign-build");
    for (projection, message) in [
        (no_binding, "missing native binding"),
        (
            wrong_declaration,
            "native binding belongs to a different declaration",
        ),
        (
            stale_signature,
            "native binding has a stale public signature",
        ),
        (
            other_build,
            "native binding belongs to a different resolved build",
        ),
    ] {
        let error = analyze_with_projection(&package, projection).unwrap_err();
        let diagnostic = &error.diagnostics[0];
        assert_eq!(diagnostic.code.as_ref(), "T0119", "{}", diagnostic.message);
        assert_eq!(diagnostic.message, format!("`reserve`: {message}"));
        let span = diagnostic.primary.unwrap();
        assert_eq!(&error.source.text()[span.start..span.end], "value.reserve");
    }
}

#[test]
fn checked_call_uses_the_published_conversion() {
    use terrane_interface_ir::native::{ArgumentConversion, NativeScalar};
    let (package, mut projection) = checked_call_fixture();
    let owner = &mut projection.dependencies[0].items[0];
    let ProjectedKind::ForeignType { methods, .. } = &mut owner.kind else {
        unreachable!()
    };
    // Replay the publication without any discovery record for the method.
    methods.clear();
    projection.checked_calls =
        serde_json::from_slice(&serde_json::to_vec(&projection.checked_calls).unwrap()).unwrap();
    let semantic = analyze_with_projection(&package, projection).unwrap();
    let caller = semantic
        .units
        .iter()
        .find(|unit| unit.namespace == "/app")
        .unwrap();
    let (span, plan) = caller
        .checked_calls
        .get()
        .unwrap()
        .native
        .iter()
        .next()
        .unwrap();
    assert_eq!(
        &caller.source.text()[span.start..span.end],
        "value.reserve; amount"
    );
    let CheckedNativeCall::Scalar { binding, operands } = plan else {
        panic!("expected a checked scalar method");
    };
    assert_eq!(&**operands, &[(0, ScalarType::Int)]);
    assert_eq!(
        binding.arguments(),
        &[ArgumentConversion::CheckedInteger(NativeScalar::Usize)]
    );
}

#[test]
fn indexed_native_members_choose_the_exact_closed_owner() {
    use terrane_interface_ir::native::BindingError;

    use crate::rust_interop::projection::{ProjectedType, checked_calls};

    let (_, mut projection) = checked_call_fixture();
    let mut first = projection.dependencies[0].items[0].clone();
    let mut second = first.clone();
    for (item, owner, integer) in [
        (&mut first, "one::Counter<A>", "u16"),
        (&mut second, "one::Counter<B>", "usize"),
    ] {
        item.rust_path = owner.to_owned();
        let ProjectedKind::ForeignType { methods, .. } = &mut item.kind else {
            unreachable!();
        };
        methods[0].native_owner = Some(owner.to_owned());
        methods[0].parameters[0].ty = ProjectedType::RustInt(integer.to_owned());
    }
    projection.dependencies[0].items = vec![first, second];
    let publication = checked_calls::Handoff::produce(&projection);
    projection.checked_calls =
        serde_json::from_slice(&serde_json::to_vec(&publication).unwrap()).unwrap();
    // The wire index alone identifies the selected callable; neither scanning
    // the generic declaration nor selecting the first matching family works.
    projection.dependencies.clear();
    let bind = |owner| {
        projection.bind_native_method("/deps/one", "Counter", owner, "reserve", false, false)
    };
    assert!(
        bind(None).unwrap().is_none(),
        "the unqualified owner is ambiguous"
    );
    for (owner, integer) in [("one::Counter<A>", "u16"), ("one::Counter<B>", "usize")] {
        use crate::rust_interop::projection::checked_calls::BoundNativeCall;
        use terrane_interface_ir::native::{ArgumentConversion, NativeScalar};
        let BoundNativeCall::Scalar(binding) = bind(Some(owner)).unwrap().unwrap() else {
            panic!("expected a checked scalar method");
        };
        assert_eq!(
            binding.arguments(),
            &[ArgumentConversion::CheckedInteger(
                NativeScalar::from_rust_name(integer).unwrap()
            )]
        );
    }

    // The public owner and parameter types match; only the closed Rust owners differ.
    let mut wire = serde_json::to_value(&publication).unwrap();
    let entries = wire["methods"]["/deps/one"]["Counter"]["reserve"]
        .as_array_mut()
        .unwrap();
    let first_binding = entries[0]["binding"].take();
    entries[0]["binding"] = entries[1]["binding"].take();
    entries[1]["binding"] = first_binding;
    projection.checked_calls = serde_json::from_value(wire).unwrap();
    for owner in ["one::Counter<A>", "one::Counter<B>"] {
        assert_eq!(
            projection
                .bind_native_method("/deps/one", "Counter", Some(owner), "reserve", false, false)
                .unwrap_err(),
            BindingError::DeclarationMismatch
        );
    }
}

#[test]
fn caller_uses_published_native_signature_not_operation_spelling() {
    use crate::rust_interop::projection::ProjectedType;

    let (package, mut projection) = checked_call_fixture();
    let owner = &mut projection.dependencies[0].items[0];
    let ProjectedKind::ForeignType { methods, .. } = &mut owner.kind else {
        unreachable!();
    };
    // The loaded public declaration still accepts `int`. This independent
    // native record must not become its checker-to-declaration contract.
    methods[0].parameters[0].ty = ProjectedType::Bool;
    methods[0].parameters[0].name = "different-native-label".to_owned();
    let semantic = analyze_with_projection(&package, projection).unwrap();
    let unit = semantic
        .units
        .iter()
        .find(|unit| unit.namespace == "/deps/one")
        .unwrap();
    let contract = unit
        .local_functions()
        .find(|function| function.name == "reserve")
        .unwrap();
    assert_eq!(contract.parameters[0].name, "additional");
    assert_eq!(
        contract.parameters[0].value_type,
        Some(ValueType::Scalar(ScalarType::Int))
    );
}

fn borrowed_string_call_fixture() -> (Package, Projection) {
    use crate::rust_interop::projection::{ProjectedType, checked_calls};

    let (package, mut projection) = checked_call_fixture();
    let item = &mut projection.dependencies[0].items[0];
    let ProjectedKind::ForeignType { methods, .. } = &mut item.kind else {
        unreachable!()
    };
    let mut function = methods.remove(0);
    function.checked_native = false;
    function.native_owner = None;
    function.receiver = None;
    function.name = "read_text".to_owned();
    function.parameters[0].name = "text".to_owned();
    function.parameters[0].ty = ProjectedType::String;
    function.parameters[0].borrowed = true;
    function.parameters[0].borrowed_str = true;
    item.rust_path = "one::read_text".to_owned();
    item.name = function.name.clone();
    item.kind = ProjectedKind::Function(function);
    projection.checked_calls = checked_calls::Handoff::produce(&projection);
    let mut caller = Package::implicit(
        "main.trn",
        concat!(
            "namespace app\n",
            "from /deps/one import read_text\n",
            "function main;\n",
            "    read_text; \"hello\"\n",
        )
        .to_owned(),
    );
    caller.rust_dependencies = package.rust_dependencies;
    (caller, projection)
}

#[test]
fn published_free_function_rejects_missing_slot() {
    let (package, projection) = borrowed_string_call_fixture();
    for remove_item in [false, true] {
        let mut wire = serde_json::to_value(&projection.checked_calls).unwrap();
        if remove_item {
            wire["slots"].as_object_mut().unwrap().remove("/deps/one");
        } else {
            wire["slots"]["/deps/one"]["read_text"][0]["free"] = serde_json::Value::Null;
        }
        let mut missing = projection.clone();
        missing.checked_calls = serde_json::from_value(wire).unwrap();
        let error = analyze_with_projection(&package, missing).unwrap_err();
        let diagnostic = &error.diagnostics[0];
        assert_eq!(diagnostic.code.as_ref(), "T0119");
        assert_eq!(diagnostic.message, "`read_text`: missing native binding");
        let span = diagnostic.primary.unwrap();
        assert_eq!(&error.source.text()[span.start..span.end], "read_text");
    }
}

#[test]
fn missing_binding_reports_chain_producer() {
    use crate::rust_interop::projection::{ProjectedType, Receiver};

    let (package, mut projection) = checked_call_fixture();
    let counter = &mut projection.dependencies[0].items[0];
    let ProjectedKind::ForeignType { methods, .. } = &mut counter.kind else {
        unreachable!()
    };
    let mut make = methods[0].clone();
    make.name = "make".to_owned();
    make.parameters.clear();
    make.receiver = None;
    make.native_owner = None;
    make.result = ProjectedType::Foreign {
        name: counter.name.clone(),
        rust_path: counter.rust_path.clone(),
        base_rust_path: counter.rust_path.clone(),
        arguments: Vec::new(),
    };
    methods[0].name = "read".to_owned();
    methods[0].receiver = Some(Receiver::Borrow);
    methods[0].parameters.clear();
    methods[0].result = ProjectedType::Bool;
    projection.dependencies[0].items.push(ProjectedItem {
        namespace: "/deps/one".to_owned(),
        name: make.name.clone(),
        rust_path: "one::make".to_owned(),
        docs: None,
        kind: ProjectedKind::Function(make),
    });
    projection.checked_calls = Handoff::produce(&projection);
    projection.interface_inventory = NativeInterfaceInventory::produce(&projection);
    projection.dependencies[0].items.pop();
    let mut caller = Package::implicit(
        "main.trn",
        "namespace app\nfrom /deps/one import make\nfunction main;\n    print; ((make;).read;)\n"
            .to_owned(),
    );
    caller.rust_dependencies = package.rust_dependencies;
    let mut wire = serde_json::to_value(&projection.checked_calls).unwrap();
    analyze_with_projection(&caller, projection.clone()).unwrap();

    // Only the declaration can supply the receiver of `read` now.
    wire["operations"]["function"]["/deps/one"][""]["make"][0]["binding"] = serde_json::Value::Null;
    projection.checked_calls = serde_json::from_value(wire).unwrap();
    let error = analyze_with_projection(&caller, projection).unwrap_err();
    let diagnostic = &error.diagnostics[0];
    assert_eq!(diagnostic.code.as_ref(), "T0119");
    assert_eq!(diagnostic.message, "`make`: missing native binding");
    let span = diagnostic.primary.unwrap();
    assert_eq!(&error.source.text()[span.start..span.end], "make");
}

#[test]
fn string_borrow_stays_in_native_plan() {
    let (package, mut projection) = borrowed_string_call_fixture();
    let wire = serde_json::to_value(&projection.checked_calls).unwrap();
    let entry = &wire["operations"]["function"]["/deps/one"][""]["read_text"][0];
    let named_string = serde_json::json!({"named": "string"});
    assert_eq!(
        entry["declaration"]["signature"]["portable"]["params"][0]["ty"],
        named_string
    );
    projection.checked_calls = serde_json::from_value(wire.clone()).unwrap();
    projection.dependencies[0].items.clear();
    analyze_with_projection(&package, projection.clone()).expect("a Terrane string fits the call");
    let binding = projection
        .bind_native_function("/deps/one", "read_text")
        .unwrap()
        .unwrap();
    assert!(binding.operation().unwrap().parameters[0].borrowed_str);

    let stale = serde_json::json!({"ref": named_string});
    for also_change_public_signature in [false, true] {
        let mut wire = wire.clone();
        let entry = &mut wire["operations"]["function"]["/deps/one"][""]["read_text"][0];
        entry["binding"]["declaration"]["signature"]["portable"]["params"][0]["ty"] = stale.clone();
        if also_change_public_signature {
            // Matching wire signatures must still agree with the typed declaration.
            entry["declaration"]["signature"]["portable"]["params"][0]["ty"] = stale.clone();
        }
        projection.checked_calls = serde_json::from_value(wire).unwrap();
        let error = analyze_with_projection(&package, projection.clone()).unwrap_err();
        let diagnostic = &error.diagnostics[0];
        assert_eq!(diagnostic.code.as_ref(), "T0119");
        assert_eq!(
            diagnostic.message,
            "`read_text`: native binding has a stale public signature"
        );
    }
}

#[test]
fn native_macro_binding_cannot_be_rediscovered() {
    use crate::rust_interop::projection::checked_calls::Handoff;
    use terrane_interface_ir::{MacroOperand, MacroSignature, native::ResolvedBuildId};

    let mut package = Package::implicit(
        "main.trn",
        concat!(
            "namespace app\n",
            "from /deps/one/macros import sum\n",
            "function calculate int;\n",
            "    return sum; 1\n",
        )
        .to_owned(),
    );
    package.rust_dependencies.push(RustDependency {
        name: "one".to_owned(),
        package: "one".to_owned(),
        version: "=1.0.0".to_owned(),
        features: Vec::new(),
        default_features: false,
        target: None,
        effects: Vec::new(),
    });
    let mut projection = ambiguous_projection();
    projection.native_build_identity = ResolvedBuildId::new("selected-build");
    projection.dependencies.truncate(1);
    let signature = MacroSignature::expression();
    projection.dependencies[0].items = vec![ProjectedItem {
        namespace: "/deps/one/macros".to_owned(),
        name: "sum".to_owned(),
        rust_path: "one::sum".to_owned(),
        docs: None,
        kind: ProjectedKind::Macro(signature),
    }];
    projection.checked_calls = Handoff::produce(&projection);
    let mut missing = projection.clone();
    let mut artifact = serde_json::to_value(&missing.checked_calls).unwrap();
    artifact["macros"]["/deps/one/macros"]["sum"]["binding"] = serde_json::Value::Null;
    missing.checked_calls = serde_json::from_value(artifact).unwrap();
    let mut foreign = projection.clone();
    foreign.native_build_identity = ResolvedBuildId::new("other-build");
    let mut stale = signature;
    stale.operands[0] = MacroOperand::Literal;
    projection.dependencies[0].items[0].kind = ProjectedKind::Macro(stale);
    for (projection, reason) in [
        (missing, "missing native binding"),
        (
            foreign,
            "native binding belongs to a different resolved build",
        ),
        (projection, "native binding has a stale public signature"),
    ] {
        let error = analyze_with_projection(&package, projection).unwrap_err();
        let diagnostic = &error.diagnostics[0];
        assert_eq!(diagnostic.code.as_ref(), "T0119");
        assert_eq!(
            diagnostic.message,
            format!("cannot invoke native macro `sum`: {reason}")
        );
        let span = diagnostic.primary.unwrap();
        assert_eq!(&error.source.text()[span.start..span.end], "sum; 1");
    }
}

fn analyze_native_error_fixture(source: &str) -> Result<SemanticPackage, SemanticFailure> {
    use crate::rust_interop::projection::{ProjectedFunction, ProjectedType};
    use terrane_ir_interop::errors::OPAQUE_ERROR;

    // Model the admitted projection, not Rustdoc discovery or native code generation.
    let mut projection = ambiguous_projection();
    projection.dependencies.truncate(1);
    let items = &mut projection.dependencies[0].items;
    let error = &mut items[0];
    error.namespace = "/deps/one".to_owned();
    error.name = "Fault".to_owned();
    error.rust_path = "one::Fault".to_owned();
    let ProjectedKind::ForeignType { displayable, .. } = &mut error.kind else {
        unreachable!();
    };
    *displayable = true;
    items.extend(
        [("fail_generic", OPAQUE_ERROR), ("fail_typed", "one::Fault")].map(|(name, error)| {
            ProjectedItem {
                namespace: "/deps/one".to_owned(),
                name: name.to_owned(),
                rust_path: format!("one::{name}"),
                docs: None,
                kind: ProjectedKind::Function(ProjectedFunction {
                    checked_native: true,
                    conditional_factory: None,
                    scoped_await: None,
                    native_owner: None,
                    native_path: None,
                    name: name.to_owned(),
                    parameters: Vec::new(),
                    generic_parameters: Vec::new(),
                    receiver_bounds: Vec::new(),
                    operation_owner_generics: Vec::new(),
                    rust_generic_arguments: Vec::new(),
                    result: ProjectedType::None,
                    destination_result: None,
                    error: Some(error.to_owned()),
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
            }
        }),
    );
    projection.checked_calls = Handoff::produce(&projection);
    projection.interface_inventory = NativeInterfaceInventory::produce(&projection);
    projection.dependencies[0]
        .items
        .retain(|item| !matches!(item.kind, ProjectedKind::Function(_)));
    let mut package = Package::implicit("main.trn", source.to_owned());
    package.rust_dependencies.push(RustDependency {
        name: "one".to_owned(),
        package: "one".to_owned(),
        version: "=1.0.0".to_owned(),
        features: Vec::new(),
        default_features: false,
        target: None,
        effects: Vec::new(),
    });
    analyze_with_projection(&package, projection)
}

fn assert_native_error_contract(
    semantic: &SemanticPackage,
    function: &str,
    error_namespace: &str,
    error: &str,
) {
    let caller = semantic
        .units
        .iter()
        .find(|unit| unit.namespace == "/app")
        .unwrap();
    let use_offset = caller.source.text().rfind(function).unwrap();
    let declaration = resolved_function_contract(caller, function, use_offset).unwrap();
    assert!(declaration.throws);
    assert_eq!(
        declaration.thrown_types,
        [ValueType::Object(ObjectIdentity::new(
            error_namespace,
            error
        ))]
    );
    assert_eq!(
        declaration.escaping_throwables,
        BTreeSet::from([format!("{error_namespace}::{error}")])
    );
}

#[test]
fn native_error_handoff_publishes_visible_throwable() {
    let semantic = analyze_native_error_fixture(
        "namespace app\n\
         from /deps/one import Fault, fail_typed\n\
         function relay throws Fault;\n    fail_typed;\n",
    )
    .expect("the direct call fits the visible native error bound");
    assert_native_error_contract(&semantic, "fail_typed", "/deps/one", "Fault");
}

#[test]
fn native_error_handoff_keeps_generic_channel() {
    let semantic = analyze_native_error_fixture(
        "namespace app\n\
         from /core/errors import dependency-error\n\
         from /deps/one import fail_generic\n\
         function accept; operation function to none throws dependency-error\n    return\n\
         function relay throws dependency-error;\n    fail_generic;\n\
         function main;\n    accept; fail_generic\n",
    )
    .expect("the opaque native error remains compatible with a dependency-error callable");
    assert_native_error_contract(
        &semantic,
        "fail_generic",
        "/core/errors",
        "dependency-error",
    );
}

#[test]
fn native_error_handoff_rejects_typed_callable_in_generic_channel() {
    let failure = analyze_native_error_fixture(
        "namespace app\n\
         from /core/errors import dependency-error\n\
         from /deps/one import fail_typed\n\
         function accept; operation function to none throws dependency-error\n    return\n\
         function main;\n    accept; fail_typed\n",
    )
    .expect_err("a dependency-error callable cannot propagate Fault");
    let diagnostic = &failure.diagnostics[0];
    assert_eq!(diagnostic.code.as_ref(), "T0012", "{failure:?}");
    assert_eq!(
        diagnostic.message,
        "`operation` requires `function to none throws dependency-error`, found `function to none throws Fault`"
    );
    let span = diagnostic.primary.unwrap();
    assert_eq!(&failure.source.text()[span.start..span.end], "fail_typed");
}
