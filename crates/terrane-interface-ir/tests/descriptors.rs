use terrane_interface_ir::{
    FieldAccess, Kind, Receiver, Type, project_rustdoc, read_artifact, read_terrane,
    render_terrane, write_artifact,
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
fn contextual_field_names_round_trip_with_each_access() {
    for (access, prefix) in [
        (FieldAccess::Instance, ""),
        (FieldAccess::Static, "static "),
        (FieldAccess::Constant, "constant "),
    ] {
        for name in [
            "async",
            "mutable",
            "consuming",
            "unsafe",
            "associated",
            "static",
            "constant",
        ] {
            if access == FieldAccess::Instance && matches!(name, "static" | "constant") {
                continue;
            }
            let source =
                format!("namespace descriptor\nclass Record\n    public {prefix}{name} ref int\n");
            let ir = read_terrane(&source).unwrap_or_else(|error| panic!("{source}{error}"));
            let Kind::Class(owner) = &ir.namespaces["descriptor"].declarations["Record"].kind
            else {
                panic!("expected class");
            };
            let [field] = owner.fields.as_slice() else {
                panic!("expected one field for {source}");
            };
            assert_eq!(field.name, name);
            assert_eq!(field.access, access);
            assert_eq!(field.ty, Type::Ref(Box::new(Type::Named("int".into()))));
            assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);
        }
    }
}

#[test]
fn storage_prefix_names_cannot_render_as_instance_fields() {
    for (prefix, access) in [
        ("static", FieldAccess::Static),
        ("constant", FieldAccess::Constant),
    ] {
        let mut ir = read_terrane(&format!(
            "namespace descriptor\nclass Record\n    public {prefix} ref int\n"
        ))
        .unwrap();
        let declaration = ir
            .namespaces
            .get_mut("descriptor")
            .unwrap()
            .declarations
            .get_mut("Record")
            .unwrap();
        let Kind::Class(owner) = &mut declaration.kind else {
            panic!("expected class");
        };
        // The ambiguous spelling already denotes a different (qualified) field.
        assert_eq!(owner.fields[0].name, "ref");
        assert_eq!(owner.fields[0].access, access);
        assert_eq!(owner.fields[0].ty, Type::Named("int".into()));
        owner.fields[0].name = prefix.into();
        owner.fields[0].access = FieldAccess::Instance;
        owner.fields[0].ty = Type::Ref(Box::new(Type::Named("int".into())));

        let error = render_terrane(&ir).unwrap_err();
        assert!(error.contains(&format!("field name `{prefix}`")), "{error}");
    }
}

#[test]
fn grouped_field_types_preserve_associated_slots_and_method_headers() {
    let ir = read_terrane(concat!(
        "namespace descriptor\n",
        "class Record\n",
        "    associated type Item\n",
        "    public associated (type)\n",
        "    public unsafe (function to int)\n",
        "    public async (function to int)\n",
        "    public mutable (async function to int)\n",
        "    public consuming (function to int)\n",
        "    public static async function load int;\n",
        "    public async function scan int;\n",
        "    public mutable async function update int;\n",
        "    public consuming function finish int;\n",
    ))
    .unwrap();
    let Kind::Class(owner) = &ir.namespaces["descriptor"].declarations["Record"].kind else {
        panic!("expected class");
    };
    assert!(owner.associated.contains("Item"));
    assert_eq!(owner.fields.len(), 5);
    assert_eq!(owner.fields[0].name, "associated");
    assert_eq!(owner.fields[0].ty, Type::Named("type".into()));
    for field in &owner.fields[1..] {
        assert!(matches!(&field.ty, Type::Callable(_)), "{field:?}");
    }
    for (name, receiver, is_async) in [
        ("load", Receiver::Static, true),
        ("scan", Receiver::Shared, true),
        ("update", Receiver::Mutable, true),
        ("finish", Receiver::Consuming, false),
    ] {
        let method = &owner.methods[name].function;
        assert_eq!(method.receiver, receiver);
        assert_eq!(method.is_async, is_async);
    }
    assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);

    for header in ["unsafe function execute;", "unsafe function to int"] {
        assert!(
            read_terrane(&format!(
                "namespace descriptor\nclass Record\n    public {header}\n"
            ))
            .is_err(),
            "{header} must not be read as a field"
        );
    }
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
