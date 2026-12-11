use super::*;
use rust::{Abi, GenericParamDefKind, TraitBoundModifier};

fn document() -> rust::Crate {
    rust::Crate {
        root: Id(0),
        crate_version: None,
        includes_private: false,
        index: std::collections::HashMap::new(),
        paths: std::collections::HashMap::new(),
        external_crates: std::collections::HashMap::new(),
        target: rust::Target {
            triple: "test".into(),
            target_features: Vec::new(),
        },
        format_version: rust::FORMAT_VERSION,
    }
}

fn callable(inputs: Vec<(String, rust::Type)>, output: rust::Type) -> rust::Function {
    rust::Function {
        sig: rust::FunctionSignature {
            inputs,
            output: Some(output),
            is_c_variadic: false,
        },
        generics: Generics {
            params: Vec::new(),
            where_predicates: Vec::new(),
        },
        header: rust::FunctionHeader {
            is_const: false,
            is_unsafe: false,
            is_async: false,
            abi: Abi::Rust,
        },
        has_body: true,
        default_unstable: None,
    }
}

#[test]
fn fixed_c_abi_does_not_admit_a_variadic_tail() {
    let doc = document();
    let names = BTreeMap::new();
    let converter = Converter::new(&doc, &names);
    let i32_type = rust::Type::Primitive("i32".into());
    let mut native = callable(vec![("value".into(), i32_type.clone())], i32_type);
    native.header.abi = Abi::C { unwind: false };
    let fixed = converter.function(&native, false).unwrap();
    assert_eq!(fixed.params[0].ty, Type::Named("int32".into()));
    assert_eq!(fixed.result, Some(Type::Named("int32".into())));

    native.sig.is_c_variadic = true;
    assert!(
        converter
            .function(&native, false)
            .unwrap_err()
            .contains("variadic")
    );
}

fn path(id: Id, name: &str, arguments: Vec<rust::Type>) -> rust::Type {
    rust::Type::ResolvedPath(Path {
        id,
        path: name.to_owned(),
        args: Some(Box::new(GenericArgs::AngleBracketed {
            args: arguments.into_iter().map(GenericArg::Type).collect(),
            constraints: Vec::new(),
        })),
    })
}

fn summary(path: [&str; 3], kind: ItemKind) -> rust::ItemSummary {
    rust::ItemSummary {
        crate_id: 1,
        path: path.map(str::to_owned).to_vec(),
        kind,
    }
}

#[test]
fn a_user_trait_named_fn_remains_an_ordinary_bound() {
    let mut doc = document();
    doc.paths.insert(
        Id(1),
        summary(["sample", "operations", "Fn"], ItemKind::Trait),
    );
    let names = BTreeMap::from([(Id(1), "/sample/Fn".to_owned())]);
    let converter = Converter::new(&doc, &names);
    let mut function = callable(
        vec![("value".to_owned(), rust::Type::Generic("F".to_owned()))],
        rust::Type::Primitive("bool".to_owned()),
    );
    function.generics.params.push(rust::GenericParamDef {
        name: "F".to_owned(),
        kind: GenericParamDefKind::Type {
            bounds: vec![GenericBound::TraitBound {
                trait_: Path {
                    path: "Fn".to_owned(),
                    id: Id(1),
                    args: None,
                },
                generic_params: Vec::new(),
                modifier: TraitBoundModifier::None,
            }],
            default: None,
            is_synthetic: false,
        },
    });
    let projected = converter.function(&function, false).unwrap();
    assert_eq!(projected.generics[0].bounds, vec![named("/sample/Fn")]);
}

#[test]
fn rustdoc_identity_separates_aliased_native_and_user_result() {
    let mut doc = document();
    doc.paths
        .insert(Id(1), summary(["core", "result", "Result"], ItemKind::Enum));
    doc.paths.insert(
        Id(2),
        summary(["sample", "result", "Result"], ItemKind::Enum),
    );
    doc.paths
        .insert(Id(3), summary(["alloc", "vec", "Vec"], ItemKind::Struct));
    let names = BTreeMap::from([(Id(2), "/sample/Result".to_owned())]);
    let converter = Converter::new(&doc, &names);
    let ok = path(
        Id(3),
        "Items",
        vec![rust::Type::Primitive("i64".to_owned())],
    );
    let args = vec![ok, rust::Type::Primitive("u32".to_owned())];

    let native = callable(Vec::new(), path(Id(1), "Outcome", args.clone()));
    let projected = converter.function(&native, false).unwrap();
    let list = Type::List(Box::new(named("int64")));
    assert_eq!(projected.result, Some(list.clone()));
    assert_eq!(projected.throws, Some(named("uint32")));

    let local = callable(Vec::new(), path(Id(2), "Result", args));
    let projected = converter.function(&local, false).unwrap();
    assert_eq!(
        projected.result,
        Some(Type::Apply(
            "/sample/Result".to_owned(),
            vec![list, named("uint32")]
        ))
    );
    assert_eq!(projected.throws, None);
}

#[test]
fn nested_option_cannot_lose_a_distinct_absence_state() {
    let mut doc = document();
    doc.paths
        .insert(Id(1), summary(["core", "option", "Option"], ItemKind::Enum));
    let names = BTreeMap::new();
    let converter = Converter::new(&doc, &names);
    let inner = path(
        Id(1),
        "Option",
        vec![rust::Type::Primitive("bool".to_owned())],
    );
    let signature = callable(Vec::new(), path(Id(1), "Maybe", vec![inner]));
    assert!(
        converter
            .function(&signature, false)
            .unwrap_err()
            .contains("absence states")
    );
}

#[test]
fn optional_success_and_option_of_result_are_distinct() {
    let mut doc = document();
    doc.paths
        .insert(Id(1), summary(["std", "option", "Option"], ItemKind::Enum));
    doc.paths
        .insert(Id(2), summary(["std", "result", "Result"], ItemKind::Enum));
    doc.paths.insert(
        Id(3),
        summary(["std", "string", "String"], ItemKind::Struct),
    );
    let names = BTreeMap::new();
    let converter = Converter::new(&doc, &names);
    let optional = |value| path(Id(1), "Maybe", vec![value]);
    let result = |value| {
        path(
            Id(2),
            "Outcome",
            vec![value, rust::Type::Primitive("u32".to_owned())],
        )
    };
    let text = path(Id(3), "OwnedText", Vec::new());
    let direct = callable(Vec::new(), result(optional(text.clone())));
    let projected = converter.function(&direct, false).unwrap();
    assert_eq!(
        projected.result,
        Some(Type::Optional(Box::new(named("string"))))
    );
    assert_eq!(projected.throws, Some(named("uint32")));

    let nested = callable(Vec::new(), optional(result(text.clone())));
    let nested = converter.function(&nested, false).unwrap();
    assert_eq!(nested.result, projected.result);
    assert_eq!(nested.throws, projected.throws);

    let borrowed = optional(result(borrow("'a", false, text.clone())));
    let two_absences = optional(result(optional(text.clone())));
    for (output, reason) in [
        (borrowed, "borrowed nested result"),
        (two_absences, "two absence states"),
    ] {
        let function = callable(Vec::new(), output);
        assert!(
            converter
                .function(&function, false)
                .unwrap_err()
                .contains(reason)
        );
    }
    for nested in [
        optional(optional(result(text.clone()))),
        result(result(text)),
    ] {
        let nested = callable(Vec::new(), nested);
        assert!(
            converter
                .function(&nested, false)
                .unwrap_err()
                .contains(INTERFACE_RESULT_VALUE_GAP)
        );
    }
}

#[test]
fn pointer_width_adaptation_does_not_retype_storage() {
    let mut doc = document();
    doc.paths
        .insert(Id(1), summary(["alloc", "vec", "Vec"], ItemKind::Struct));
    let names = BTreeMap::new();
    let converter = Converter::new(&doc, &names);
    for scalar in ["usize", "isize"] {
        let width = rust::Type::Primitive(scalar.into());
        let signature = |input| callable(vec![("value".into(), input)], width.clone());
        let adapted = converter
            .function(&signature(width.clone()), false)
            .unwrap();
        assert_eq!(adapted.params[0].ty, named("int"));
        assert_eq!(adapted.result, Some(named("int")));
        for storage in [
            borrow("'_", true, width.clone()),
            path(Id(1), "Vec", vec![width.clone()]),
        ] {
            assert!(
                converter
                    .function(&signature(storage), false)
                    .unwrap_err()
                    .contains("native width")
            );
        }
    }
}

#[test]
fn char_adaptation_is_limited_to_owned_success_values() {
    let mut doc = document();
    doc.paths
        .insert(Id(1), summary(["core", "option", "Option"], ItemKind::Enum));
    doc.paths
        .insert(Id(2), summary(["core", "result", "Result"], ItemKind::Enum));
    doc.paths.insert(
        Id(3),
        summary(["sample", "option", "Option"], ItemKind::Struct),
    );
    let names = BTreeMap::from([(Id(3), "/sample/Option".to_owned())]);
    let converter = Converter::new(&doc, &names);
    let char_ = rust::Type::Primitive("char".to_owned());
    let optional = path(Id(1), "Maybe", vec![char_.clone()]);
    let bool_ = rust::Type::Primitive("bool".to_owned());
    let result = path(Id(2), "Outcome", vec![optional.clone(), bool_.clone()]);
    for (output, expected) in [
        (char_.clone(), named("string")),
        (optional.clone(), Type::Optional(Box::new(named("string")))),
        (result, Type::Optional(Box::new(named("string")))),
    ] {
        let projected = converter
            .function(&callable(Vec::new(), output), false)
            .unwrap();
        assert_eq!(projected.result, Some(expected));
    }

    for input in [char_.clone(), optional] {
        let signature = callable(vec![("value".to_owned(), input)], char_.clone());
        assert!(
            converter
                .function(&signature, false)
                .unwrap_err()
                .contains("primitive `char`")
        );
    }

    let lender = vec![("value".to_owned(), borrow("'_", true, bool_.clone()))];
    for output in [
        path(Id(2), "Outcome", vec![bool_, char_.clone()]),
        path(Id(3), "Option", vec![char_.clone()]),
        borrow("'_", false, char_.clone()),
        borrow("'_", true, char_),
    ] {
        let signature = callable(lender.clone(), output);
        assert!(
            converter
                .function(&signature, false)
                .unwrap_err()
                .contains("primitive `char`")
        );
    }
}

fn borrow(lifetime: &str, is_mutable: bool, pointee: rust::Type) -> rust::Type {
    rust::Type::BorrowedRef {
        lifetime: Some(lifetime.to_owned()),
        is_mutable,
        type_: Box::new(pointee),
    }
}

#[test]
fn only_a_unique_matching_loan_can_escape_the_signature() {
    let doc = document();
    let names = BTreeMap::new();
    let converter = Converter::new(&doc, &names);
    let scalar = rust::Type::Primitive("u8".to_owned());
    let output = borrow("'a", true, scalar.clone());
    let inputs = vec![("lender".to_owned(), output.clone())];
    let mut signature = callable(inputs, output);
    signature.generics.params.push(rust::GenericParamDef {
        name: "'a".to_owned(),
        kind: GenericParamDefKind::Lifetime {
            outlives: Vec::new(),
        },
    });
    let projected = converter.function(&signature, false).unwrap();
    assert_eq!(
        projected.result,
        Some(Type::MutRef(Box::new(named("uint8"))))
    );

    signature
        .sig
        .inputs
        .push(("other".to_owned(), borrow("'_", false, scalar.clone())));
    assert!(
        converter
            .function(&signature, false)
            .unwrap_err()
            .contains("lender")
    );

    signature.sig.inputs.pop();
    signature.sig.inputs[0].1 = borrow("'a", false, scalar.clone());
    assert!(
        converter
            .function(&signature, false)
            .unwrap_err()
            .contains("matching input or receiver lender")
    );

    signature.sig.output = Some(borrow("'static", false, scalar));
    assert!(
        converter
            .function(&signature, false)
            .unwrap_err()
            .contains("static borrowed Rust results")
    );
}

#[test]
fn self_placeholder_lifetime_is_elided_without_losing_mutability() {
    let doc = document();
    let names = BTreeMap::new();
    let converter = Converter::new(&doc, &names);
    let signature = callable(
        vec![(
            "self".to_owned(),
            borrow("'_", true, rust::Type::Generic("Self".to_owned())),
        )],
        borrow("'_", false, rust::Type::Primitive("str".to_owned())),
    );
    let projected = converter.function(&signature, true).unwrap();
    assert_eq!(projected.receiver, Receiver::Mutable);
    assert_eq!(projected.result, Some(Type::Ref(Box::new(named("string")))));
}

#[test]
fn async_completion_does_not_export_a_receiver_loan() {
    let doc = document();
    let names = BTreeMap::new();
    let converter = Converter::new(&doc, &names);
    let mut signature = callable(
        vec![(
            "self".to_owned(),
            borrow("'_", false, rust::Type::Generic("Self".to_owned())),
        )],
        borrow("'_", false, rust::Type::Primitive("str".to_owned())),
    );
    let sync = converter.function(&signature, true).unwrap();
    assert_eq!(sync.result, Some(Type::Ref(Box::new(named("string")))));

    signature.header.is_async = true;
    assert_eq!(
        converter.function(&signature, true).unwrap_err(),
        "borrowed result values cannot cross a projected boundary",
    );
}
