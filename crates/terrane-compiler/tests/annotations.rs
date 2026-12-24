use terrane_compiler::{
    CompileTimeValue, DeclarationInterface, Package, SourceFile, SourceRole, SourceUnit, analyze,
    declaration_interface,
};

const SOURCE: &str =
    include_str!("../../../tests/conformance/run/declaration-annotations/case.trn");

fn metadata(text: &str) -> terrane_compiler::SemanticPackage {
    analyze(&Package::implicit("case.trn", text.to_owned())).expect("annotation source analyzes")
}

fn declaration<'a>(
    semantic: &'a terrane_compiler::SemanticPackage,
    suffix: &str,
) -> &'a terrane_compiler::DeclarationMetadata {
    semantic
        .declarations()
        .find(|record| record.identity == format!("/declaration-annotations::{suffix}"))
        .unwrap()
}

#[test]
fn annotations_resolve_typed_data_in_order_without_runtime_embedding() {
    let semantic = metadata(SOURCE);
    let parent = declaration(&semantic, "parent");
    assert_eq!(
        parent.documentation.as_deref(),
        Some("Parent documentation.\n\n    An indented example.")
    );
    assert_eq!(parent.annotations.len(), 3);
    assert_eq!(
        parent.annotations[0].payload,
        CompileTimeValue::Map(vec![(
            CompileTimeValue::String("value".into()),
            CompileTimeValue::String("shared".into())
        )])
    );
    assert_eq!(
        parent.annotations[1].payload,
        CompileTimeValue::Map(vec![(
            CompileTimeValue::String("value".into()),
            CompileTimeValue::String("second".into())
        )])
    );
    let CompileTimeValue::Map(data) = &parent.annotations[2].payload else {
        panic!("typed payload")
    };
    assert!(data.contains(&(
        CompileTimeValue::String("keys".into()),
        CompileTimeValue::Set(vec![
            CompileTimeValue::Integer("1".into()),
            CompileTimeValue::Integer("2".into())
        ])
    )));
    assert!(data.contains(&(
        CompileTimeValue::String("target".into()),
        CompileTimeValue::Descriptor("/core/types::int".into())
    )));
    assert!(data.contains(&(
        CompileTimeValue::String("pair".into()),
        CompileTimeValue::Tuple(vec![
            CompileTimeValue::Integer("5".into()),
            CompileTimeValue::Integer("6".into())
        ])
    )));
    assert!(data.contains(&(
        CompileTimeValue::String("scale".into()),
        CompileTimeValue::Float("0.5".into())
    )));
    assert!(data.contains(&(
        CompileTimeValue::String("enabled".into()),
        CompileTimeValue::Boolean(true)
    )));
    assert!(data.contains(&(
        CompileTimeValue::String("raw".into()),
        CompileTimeValue::Bytes(vec![65, 66])
    )));
    for (name, identity) in [
        ("callable-target", "/declaration-annotations::helper"),
        ("none-target", "/core/types::none"),
    ] {
        let CompileTimeValue::Map(payload) = &declaration(&semantic, name).annotations[0].payload
        else {
            panic!("descriptor payload")
        };
        assert!(payload.contains(&(
            CompileTimeValue::String("target".into()),
            CompileTimeValue::Descriptor(identity.into())
        )));
    }
    assert_eq!(
        declaration(&semantic, "helper::value")
            .documentation
            .as_deref(),
        Some("Parameter documentation.")
    );
    assert_eq!(declaration(&semantic, "helper::value").annotations.len(), 1);
    assert_eq!(declaration(&semantic, "parent::field").annotations.len(), 1);
    let compilation = terrane_compiler::compile("case.trn", SOURCE.to_owned()).unwrap();
    assert!(
        !compilation
            .rust
            .contains("UNIQUE_COMPILE_TIME_ANNOTATION_PAYLOAD")
    );
}

#[test]
fn inherited_fields_keep_origins_and_overrides_do_not_inherit_annotations() {
    let semantic = metadata(SOURCE);
    let base = declaration(&semantic, "parent");
    let child = declaration(&semantic, "child");
    assert_eq!(child.annotations, Vec::new());
    let base_field = base
        .fields
        .iter()
        .find(|field| field["name"] == "field")
        .unwrap();
    let inherited = child
        .fields
        .iter()
        .find(|field| field["name"] == "field")
        .unwrap();
    assert_eq!(inherited["origin"], base_field["origin"]);
    assert_eq!(
        declaration(&semantic, "parent::inherited")
            .annotations
            .len(),
        1
    );
    assert_eq!(
        declaration(&semantic, "override-child::inherited").annotations,
        Vec::new()
    );
    assert!(
        !semantic
            .declarations()
            .any(|record| record.identity.ends_with("::child::field"))
    );
}

#[test]
fn interface_edits_invalidate_fingerprints_without_changing_nominal_contracts() {
    let first = metadata(SOURCE);
    for edited in [
        SOURCE.replace(
            "UNIQUE_COMPILE_TIME_ANNOTATION_PAYLOAD",
            "EDITED_COMPILE_TIME_ANNOTATION_PAYLOAD",
        ),
        SOURCE.replace("Parent documentation.", "Edited documentation."),
    ] {
        let second = metadata(&edited);
        assert_eq!(
            first
                .units
                .iter()
                .flat_map(|unit| &unit.descriptors)
                .find(|value| value.name == "parent")
                .unwrap()
                .identity,
            second
                .units
                .iter()
                .flat_map(|unit| &unit.descriptors)
                .find(|value| value.name == "parent")
                .unwrap()
                .identity
        );
        assert_ne!(
            first.declaration_interface().fingerprint,
            second.declaration_interface().fingerprint
        );
    }
}

#[test]
fn source_independent_export_preserves_public_data_and_redacts_private_defaults() {
    let interface = metadata(SOURCE).declaration_interface();
    let json = interface.to_json().unwrap();
    let restored = DeclarationInterface::from_json(&json).unwrap();
    assert_eq!(restored, interface);
    assert!(!restored.declarations.iter().any(
        |record| record.identity.ends_with("::secret") || record.identity.contains("::hidden")
    ));
    let parent = restored
        .declarations
        .iter()
        .find(|record| record.identity.ends_with("::parent"))
        .unwrap();
    let parent_doc_span = parent.documentation_span.as_ref().unwrap();
    assert_eq!(
        &SOURCE[parent_doc_span.start..parent_doc_span.end],
        "    Parent documentation.\n\n        An indented example."
    );
    let parameter = restored
        .declarations
        .iter()
        .find(|record| record.identity.ends_with("::helper::value"))
        .unwrap();
    let parameter_doc_span = parameter.documentation_span.as_ref().unwrap();
    assert_eq!(
        &SOURCE[parameter_doc_span.start..parameter_doc_span.end],
        "Parameter documentation."
    );
    assert_eq!(parent.annotations.len(), 3);
    assert!(!parent.fields.iter().any(|field| field["name"] == "secret"));
    let credential = parent
        .fields
        .iter()
        .find(|field| field["name"] == "credential")
        .unwrap();
    assert!(credential["default"].is_null());
    assert!(!json.contains("private initializer"));
    assert!(!json.contains("secret initializer"));
    let mut tampered: serde_json::Value = serde_json::from_str(&json).unwrap();
    tampered["declarations"][0]["documentation"] = serde_json::json!("changed after signing");
    assert!(DeclarationInterface::from_json(&tampered.to_string()).is_err());
}

#[test]
fn nullable_schema_defaults_and_explicit_empty_prose_are_distinct() {
    let source = "namespace nullable-metadata\nfrom /core/annotations import annotation, annotation-target\nfrom /core/collections import list\n@[annotation; targets = (list; (instance annotation-target::class;))]\nclass prose\n    value string|none = none\n@[prose;]\nclass fallback\n@[prose; '']\nclass explicit\n";
    let semantic = analyze(&Package::implicit("case.trn", source.to_owned())).unwrap();
    let payloads = semantic
        .declarations()
        .filter(|record| {
            record.identity.ends_with("::fallback") || record.identity.ends_with("::explicit")
        })
        .map(|record| &record.annotations[0].payload)
        .collect::<Vec<_>>();
    assert_eq!(
        payloads,
        vec![
            &CompileTimeValue::Map(vec![(
                CompileTimeValue::String("value".into()),
                CompileTimeValue::None
            )]),
            &CompileTimeValue::Map(vec![(
                CompileTimeValue::String("value".into()),
                CompileTimeValue::String(String::new())
            )])
        ]
    );
}

#[test]
fn metadata_identities_scope_local_and_interface_callables() {
    let source = "namespace metadata-identities\ninterface shape\n    function area int;\ntrait measurement\n    function unit-count int;\nfunction first;\n    function helper int;\n        return 1\n    return\nfunction second;\n    function helper int;\n        return 2\n    return\n";
    let semantic = analyze(&Package::implicit("case.trn", source.to_owned())).unwrap();
    let identities = semantic
        .declarations()
        .map(|record| record.identity.as_str())
        .collect::<Vec<_>>();
    assert!(identities.contains(&"/metadata-identities::shape::area"));
    assert!(identities.contains(&"/metadata-identities::first::helper"));
    assert!(identities.contains(&"/metadata-identities::second::helper"));
    assert!(identities.contains(&"/metadata-identities::measurement::unit-count"));
}

#[test]
fn metadata_parameter_defaults_distinguish_unsupported_from_missing() {
    let source = "namespace default-metadata\nfunction consume string; missing string, runtime string = ('seed'.concat; 'value')\n    return runtime\n";
    let semantic = analyze(&Package::implicit("case.trn", source.to_owned())).unwrap();
    let record = semantic
        .declarations()
        .find(|record| record.identity == "/default-metadata::consume")
        .unwrap();
    let parameters = record.signature.as_ref().unwrap()["parameters"]
        .as_array()
        .unwrap();
    assert!(parameters[0]["default"].is_null());
    assert_eq!(
        parameters[1]["default"],
        serde_json::json!({"kind": "unsupported"})
    );
}

#[test]
fn callable_signatures_preserve_resolved_type_shapes() {
    let source = concat!(
        "namespace signature-shapes\n",
        "from /signature-types import leaf as chosen\n",
        "from /core/collections import list, map\n",
        "function echo (map of string, (list of chosen))|none; value (map of string, (list of chosen))|none\n",
        "    return value\n",
        "function count int; value string\n",
        "    return 1\n",
        "function notify;\n",
        "    return\n",
    );
    let mut package = Package::implicit("case.trn", source.to_owned());
    package.units.push(SourceUnit {
        relative_path: "signature-types.trn".into(),
        source: SourceFile::new(
            12,
            "signature-types.trn".into(),
            "namespace signature-types\npublic class leaf\n    value int = 0\n".into(),
        ),
        expected_namespace: None,
        prelude: true,
        role: SourceRole::Production,
    });
    let semantic = analyze(&package).unwrap();
    let signature = |name: &str| {
        semantic
            .declarations()
            .find(|record| record.identity == format!("/signature-shapes::{name}"))
            .unwrap()
            .signature
            .as_ref()
            .unwrap()
    };
    let nested = serde_json::json!({
        "kind": "optional",
        "element": {
            "kind": "map",
            "key": {"kind": "scalar", "name": "string"},
            "value": {"kind": "list", "element": {"kind": "class", "identity": "/signature-types::leaf"}}
        }
    });
    let echo = signature("echo");
    assert_eq!(echo["result_shape"], nested);
    assert_eq!(echo["parameters"][0]["type_shape"], nested);
    assert!(echo["result"].is_string());
    assert!(echo["result_kind"].is_object());
    assert_eq!(echo["parameters"][0]["name"], "value");
    assert_eq!(
        signature("count")["result_shape"],
        serde_json::json!({"kind": "scalar", "name": "int"})
    );
    assert_eq!(
        signature("count")["parameters"][0]["type_shape"],
        serde_json::json!({"kind": "scalar", "name": "string"})
    );
    assert!(signature("notify")["result_shape"].is_null());
}

#[test]
fn declaration_interface_sources_only_include_referenced_authored_files() {
    let interface = metadata(SOURCE).declaration_interface();
    assert!(
        interface
            .sources
            .values()
            .all(|path| !path.starts_with("/core/"))
    );
    assert!(interface.sources.values().any(|path| path == "case.trn"));
}

#[test]
fn pre_consumer_metadata_preserves_declared_throwable_identities() {
    let mut package = Package::implicit(
        "main.trn",
        r"namespace throwable-metadata
from /core/errors import throwable as any-error, division-by-zero as divide-error
from /other-errors import collision as remote-collision

public class collision implements any-error
    message string = 'local'
    function render string;
        return this.message

public function local-failure none throws collision;
    return
public function remote-failure none throws remote-collision;
    return
public function builtin-failure none throws divide-error;
    return
public function broad-failure none throws any-error;
    return
public function inferred-failure;
    throw division-by-zero
public function generic-failure of (T implements any-error) none throws T;
    return
"
        .into(),
    );
    package.units.push(SourceUnit {
        relative_path: "other.trn".into(),
        source: SourceFile::new(
            package.next_source_id(),
            "other.trn".into(),
            r"namespace other-errors
from /core/errors import throwable
public class collision implements throwable
    message string = 'remote'
    function render string;
        return this.message
"
            .into(),
        ),
        expected_namespace: None,
        prelude: true,
        role: SourceRole::Production,
    });

    let interface = declaration_interface(&package).unwrap();
    for (name, types, identities) in [
        (
            "local-failure",
            &["collision"][..],
            &[Some("/throwable-metadata::collision")][..],
        ),
        (
            "remote-failure",
            &["collision"][..],
            &[Some("/other-errors::collision")][..],
        ),
        (
            "builtin-failure",
            &["division-by-zero"][..],
            &[Some("/core/errors::division-by-zero")][..],
        ),
        (
            "broad-failure",
            &["throwable"][..],
            &[Some("/core/errors::throwable")][..],
        ),
        ("inferred-failure", &[][..], &[][..]),
        ("generic-failure", &["T"][..], &[None][..]),
    ] {
        let identity = format!("/throwable-metadata::{name}");
        let declaration = interface
            .declarations
            .iter()
            .find(|declaration| declaration.identity == identity)
            .unwrap();
        assert_eq!(
            declaration.contracts["throwable_types"],
            serde_json::json!(types),
            "{name}"
        );
        assert_eq!(
            declaration.contracts["throwable_type_identities"],
            serde_json::json!(identities),
            "{name}"
        );
        assert_eq!(
            declaration.contracts["escaping_throwables"],
            serde_json::json!([]),
            "{name}"
        );
    }
}

#[test]
fn enum_descriptor_is_prepared_for_semantic_analysis() {
    let semantic = analyze(&Package::implicit(
        "enum.trn",
        "namespace enum-metadata\nenum choice\n    ready\n    failed; reason string\n".to_owned(),
    ))
    .unwrap();
    let descriptor = semantic
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .find(|descriptor| {
            descriptor.identity.namespace == "/enum-metadata"
                && descriptor.identity.name == "choice"
        })
        .unwrap();
    assert_eq!(
        descriptor.kind,
        terrane_compiler::semantics::ObjectKind::Enum
    );
}

#[test]
fn duplicate_map_and_set_metadata_entries_are_rejected() {
    for source in [
        SOURCE.replace("(set; 1, 2)", "(set; 1, 1)"),
        SOURCE.replace(
            "(map; (entry; 'a', 3))",
            "(map; (entry; 'a', 3), (entry; 'a', 4))",
        ),
        SOURCE
            .replace("keys set of int", "keys set of float")
            .replace("(set; 1, 2)", "(set; 1, 1.0)"),
        SOURCE
            .replace("pairs map of string, int", "pairs map of float, int")
            .replace(
                "(map; (entry; 'a', 3))",
                "(map; (entry; 1, 3), (entry; 1.0, 4))",
            ),
    ] {
        let failure = analyze(&Package::implicit("case.trn", source)).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "S2110");
    }
}
