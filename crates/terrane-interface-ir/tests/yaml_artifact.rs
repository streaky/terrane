use terrane_interface_ir::{Declaration, Interface, Kind, Owner, read_artifact, write_artifact};

fn class(docs: Option<&str>) -> Declaration {
    Declaration {
        docs: docs.map(str::to_owned),
        kind: Kind::Class(Owner::default()),
    }
}

#[test]
fn docs_and_ambiguous_public_names_keep_their_meanings() {
    let mut ir = Interface::default();
    let ns = ir.namespaces.entry("example".into()).or_default();
    for (name, docs) in [
        ("Absent", None),
        ("Empty", Some("")),
        ("true", Some("null")),
        ("on", Some("2026-12-10")),
        ("null", Some("false")),
        ("Lines", Some("  leading indentation\nsecond: line\n")),
        ("Blank", Some("\n\n")),
        ("Tabs", Some("\tfirst\n \nlast\n\n")),
        ("Escaped", Some("a\rb\u{85}c\u{2028}d\u{2029}e")),
    ] {
        ns.declarations.insert(name.into(), class(docs));
    }
    let text = write_artifact(&ir).unwrap();
    assert_eq!(read_artifact(&text).unwrap(), ir, "{text}");
    assert!(
        text.contains("\"true\":") || text.contains("'true':"),
        "ambiguous declaration name must be quoted: {text}"
    );
}

#[test]
fn text_and_flags_are_typed_by_field_and_not_yaml_resolution() {
    let input = "format: terrane-interface/2\nnamespaces:\n  api:\n    declarations:\n      null:\n        kind: function\n        receiver: free\n        async: true\n        docs: null\n";
    let ir = read_artifact(input).unwrap();
    let decl = &ir.namespaces["api"].declarations["null"];
    assert_eq!(decl.docs.as_deref(), Some("null"));
    let Kind::Function(f) = &decl.kind else {
        panic!("must be a function")
    };
    assert!(f.is_async);
    for invalid in ["yes", "on", "True", "1", "null"] {
        assert!(
            read_artifact(&input.replace("async: true", &format!("async: {invalid}"))).is_err(),
            "{invalid}"
        );
    }
    for extra in ["docs: overwritten", "unknown: surprise", "<<: {}"] {
        assert!(
            read_artifact(&format!("{input}        {extra}\n")).is_err(),
            "{extra}"
        );
    }
}
