use terrane_interface_ir::{
    FieldAccess, Kind, Type, project_rustdoc, read_artifact, read_terrane, render_terrane,
    write_artifact,
};

mod support;
use support::Fixture;

#[test]
fn authored_fields_and_constructor_round_trip_in_order() {
    let source = concat!(
        "namespace descriptor\n",
        "class Record of (T)\n",
        "    maybe T|none\n",
        "    value T\n",
        "    static label string\n",
        "    static async int\n",
        "    associated uint8\n",
        "    constant version uint32\n",
        "    static async function load T;\n",
        "    function construct; value T, maybe T|none\n",
        "        this.value = move value\n",
        "        this.maybe = move maybe\n",
    );
    let ir = read_terrane(source).unwrap();
    let Kind::Class(owner) = &ir.namespaces["descriptor"].declarations["Record"].kind else {
        panic!("expected class");
    };
    assert_eq!(
        owner
            .fields
            .iter()
            .map(|field| (field.name.as_str(), field.access))
            .collect::<Vec<_>>(),
        [
            ("maybe", FieldAccess::Instance),
            ("value", FieldAccess::Instance),
            ("label", FieldAccess::Static),
            ("async", FieldAccess::Static),
            ("associated", FieldAccess::Instance),
            ("version", FieldAccess::Constant),
        ]
    );
    assert!(owner.methods["load"].function.is_async);
    assert_eq!(
        owner.fields[0].ty,
        Type::Optional(Box::new(Type::Named("T".into())))
    );
    let constructor = owner.constructor.as_ref().unwrap();
    assert_eq!(
        constructor
            .params
            .iter()
            .map(|param| param.name.as_str())
            .collect::<Vec<_>>(),
        ["value", "maybe"]
    );
    assert_eq!(
        constructor.body.as_deref(),
        Some("this.value = move value\nthis.maybe = move maybe")
    );
    let yaml = write_artifact(&ir).unwrap();
    assert_eq!(read_artifact(&yaml).unwrap(), ir);
    assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);
    let mut contract = ir;
    contract.strip_bodies();
    let Kind::Class(owner) = &contract.namespaces["descriptor"].declarations["Record"].kind else {
        panic!("expected class");
    };
    assert_eq!(owner.constructor.as_ref().unwrap().body, None);
}

#[test]
fn native_descriptors_match_handwritten_declarations() {
    let source =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/descriptors.rs");
    let fixture = Fixture::with_dependencies("descriptors", &source, &[]);
    let doc = serde_json::from_slice(&std::fs::read(fixture.0.join("descriptors.json")).unwrap())
        .unwrap();
    let projection = project_rustdoc(&doc, "descriptor").unwrap();
    let oracle = read_terrane(include_str!("fixtures/descriptors.trn")).unwrap();
    assert_eq!(projection.interface, oracle, "{:#?}", projection.gaps);
    for (owner, reason) in [
        ("HiddenOrdinal::n1", "native tuple index 1"),
        ("NonExhaustive::count", "omitted"),
        ("NestedOptional::count", "nested optional carriers"),
        ("MixedTuple::value", "heterogeneous"),
        (
            "GenericMaterialized::construct",
            "nested borrowed parameter",
        ),
        ("Escaping::value", "static borrowed fields"),
        ("Ordinal::construct", "reserved for a Terrane constructor"),
    ] {
        let path = format!("/descriptor/{owner}");
        assert!(
            projection
                .gaps
                .iter()
                .any(|gap| gap.path == path && gap.reason.contains(reason)),
            "missing {owner}: {:#?}",
            projection.gaps
        );
    }
    assert_eq!(
        read_artifact(&write_artifact(&projection.interface).unwrap()).unwrap(),
        oracle
    );
    assert_eq!(
        read_terrane(&render_terrane(&oracle).unwrap()).unwrap(),
        oracle
    );
}

#[test]
fn descriptor_codec_rejects_duplicate_field_and_constructor_slots() {
    for (members, reason) in [
        (
            "        fields:\n          - {name: value, type: int, access: instance}\n          - {name: value, type: string, access: static}\n",
            "duplicate field `value`",
        ),
        (
            "        constructor:\n          params:\n            - {name: value, type: int}\n            - {name: value, type: string}\n",
            "duplicate constructor parameter `value`",
        ),
    ] {
        let text = format!(
            "format: terrane-interface/2\nnamespaces:\n  fixture:\n    declarations:\n      Record:\n        kind: class\n{members}"
        );
        let error = read_artifact(&text).unwrap_err();
        assert!(error.contains(reason), "{error}");
    }
}
