mod support;

use std::{fs, path::Path};

use terrane_interface_ir::{
    EnumVariantShape, Kind, Param, Type, project_rustdoc, read_artifact, read_terrane,
    render_terrane, write_artifact,
};

#[test]
fn authored_enums_preserve_payload_kinds_and_order() {
    let source = r"namespace example
public enum Message of (T)
    @[doc; completion without data]
    Stop
    Delivered; value T, urgent bool
";
    let ir = read_terrane(source).unwrap();
    let Kind::Enum(enumeration) = &ir.namespaces["example"].declarations["Message"].kind else {
        panic!("expected the authored enum");
    };
    assert!(!enumeration.open);
    let [stop, delivered] = enumeration.variants.as_slice() else {
        panic!("the two declared variants must survive");
    };
    assert_eq!(stop.name, "Stop");
    assert_eq!(stop.docs.as_deref(), Some("completion without data"));
    assert_eq!(stop.shape, EnumVariantShape::Unit);
    assert_eq!(delivered.name, "Delivered");
    assert_eq!(
        delivered.shape,
        EnumVariantShape::Named(vec![
            Param {
                name: "value".into(),
                ty: Type::Named("T".into())
            },
            Param {
                name: "urgent".into(),
                ty: Type::Named("bool".into())
            },
        ]),
    );
    let artifact = write_artifact(&ir).unwrap();
    assert_eq!(read_artifact(&artifact).unwrap(), ir);
    assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);
}

#[test]
fn enum_boundary_preserves_distinct_constructor_and_extractor_types() {
    let source = r"namespace example
public class NativeText
public enum Message open
    Text(NativeText) from string into bytes
    Unit
    EmptyTuple()
    EmptyRecord;
";
    let ir = read_terrane(source).unwrap();
    let Kind::Enum(enumeration) = &ir.namespaces["example"].declarations["Message"].kind else {
        panic!("expected the projected enum");
    };
    assert!(enumeration.open);
    assert_eq!(
        enumeration.variants[0].shape,
        EnumVariantShape::Tuple {
            fields: vec![Type::Named("NativeText".into())],
            construct_from: Some(Type::Named("string".into())),
            extract_as: Some(Type::Named("bytes".into())),
        },
    );
    assert_eq!(enumeration.variants[1].shape, EnumVariantShape::Unit);
    assert!(
        matches!(&enumeration.variants[2].shape, EnumVariantShape::Tuple { fields, .. } if fields.is_empty())
    );
    assert!(
        matches!(&enumeration.variants[3].shape, EnumVariantShape::Named(fields) if fields.is_empty())
    );
    let decoded = read_artifact(&write_artifact(&ir).unwrap()).unwrap();
    assert_eq!(decoded, ir);
    assert_eq!(
        read_terrane(&render_terrane(&decoded).unwrap()).unwrap(),
        ir
    );
}

#[test]
fn enum_codec_rejects_ambiguous_variants_and_member_shapes() {
    for (members, reason) in [
        (
            "[{name: Stop, kind: unit}, {name: Stop, kind: unit}]",
            "duplicate enum variant",
        ),
        (
            "[{name: Pair, kind: tuple, fields: [int64, string], construct-from: bool}]",
            "exactly one positional field",
        ),
        (
            "[{name: Stop, kind: unit, payload-record: Carrier}]",
            "only aggregate payloads",
        ),
        ("[{name: Stop, kind: unit, fields: []}]", "unknown field"),
        (
            "[{name: Named, kind: named, fields: [{name: value, type: int64}, {name: value, type: bool}]}]",
            "duplicate field",
        ),
    ] {
        let artifact = format!(
            "format: terrane-interface/2\nnamespaces:\n  api:\n    declarations:\n      Event:\n        kind: enum\n        variants: {members}\n"
        );
        let error = read_artifact(&artifact).unwrap_err();
        assert!(error.contains(reason), "{error}");
    }
    let error = read_terrane(
        "namespace example\npublic enum Event\n    Stop\n    public static function Stop Event;\n",
    )
    .unwrap_err();
    assert!(error.contains("conflicting enum method `Stop`"), "{error}");
}

#[test]
fn native_enum_keeps_match_payloads_distinct_from_boundary_operations() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/enum_boundaries.rs");
    let fixture = support::Fixture::with_dependencies("enum_boundaries", &source, &[]);
    let doc = terrane_rust_analysis::parse_rustdoc(
        "enum_boundaries",
        &fs::read(fixture.0.join("enum_boundaries.json")).unwrap(),
        terrane_rust_analysis::RUSTDOC_TOOLCHAIN,
    )
    .unwrap();
    let projection = project_rustdoc(&doc, "api").unwrap();
    let expected = read_terrane(
        r"namespace api
public enum Message
    @[doc; A stable unit case, not an integer exposed to the caller.]
    Stop
    Text(NativeText) from string into bytes
    Delay(string|none)
    public static function stop Self;
    public consuming function into-Text bytes|none;
    public function variant-name string;

public enum Record of (Z, A)
    Fields; first Z, second A as Record-Fields of (A, Z)
    public consuming function into-Fields (Record-Fields of (A, Z))|none;
    public function variant-name string;

public class Record-Fields of (A, Z)
    public first Z
    public second A
",
    )
    .unwrap();
    for (name, declaration) in &expected.namespaces["api"].declarations {
        assert_eq!(
            &projection.interface.namespaces["api"].declarations[name],
            declaration
        );
    }
}
