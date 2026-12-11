use super::*;
use rustdoc_types::{ItemKind, Trait};

#[test]
fn builtin_traits_use_canonical_identity() {
    let fn_id = Id(1);
    let spoofed_fn_id = Id(2);
    let send_id = Id(5);
    let spoofed_send_id = Id(6);
    let sync_id = Id(7);
    let clone_id = Id(8);
    let paths = HashMap::from([
        (
            fn_id,
            ItemSummary {
                crate_id: 0,
                path: vec![
                    "core".to_owned(),
                    "ops".to_owned(),
                    "function".to_owned(),
                    "Fn".to_owned(),
                ],
                kind: ItemKind::Trait,
            },
        ),
        (
            spoofed_fn_id,
            ItemSummary {
                crate_id: 1,
                path: vec!["witness".to_owned(), "Fn".to_owned()],
                kind: ItemKind::Trait,
            },
        ),
        (
            send_id,
            ItemSummary {
                crate_id: 0,
                path: vec!["core".to_owned(), "marker".to_owned(), "Send".to_owned()],
                kind: ItemKind::Trait,
            },
        ),
        (
            spoofed_send_id,
            ItemSummary {
                crate_id: 1,
                path: vec!["witness".to_owned(), "Send".to_owned()],
                kind: ItemKind::Trait,
            },
        ),
        (
            sync_id,
            ItemSummary {
                crate_id: 0,
                path: vec!["core".to_owned(), "marker".to_owned(), "Sync".to_owned()],
                kind: ItemKind::Trait,
            },
        ),
        (
            clone_id,
            ItemSummary {
                crate_id: 0,
                path: vec!["core".to_owned(), "clone".to_owned(), "Clone".to_owned()],
                kind: ItemKind::Trait,
            },
        ),
    ]);
    let path = |id, display: &str| RustdocPath {
        path: display.to_owned(),
        id,
        args: None,
    };

    assert_eq!(
        builtin_callable_mode(&path(fn_id, "renamed::Anything"), &paths),
        Some(InvocationMode::Shared)
    );
    assert_eq!(
        builtin_callable_mode(&path(spoofed_fn_id, "Fn"), &paths),
        None
    );
    assert!(is_builtin_marker_trait(
        &path(send_id, "renamed::Anything"),
        &paths,
        "Send"
    ));
    assert!(!is_builtin_marker_trait(
        &path(spoofed_send_id, "Send"),
        &paths,
        "Send"
    ));
    assert!(is_builtin_marker_trait(
        &path(sync_id, "renamed::Anything"),
        &paths,
        "Sync"
    ));
    assert!(is_builtin_clone(
        &path(clone_id, "renamed::Anything"),
        &paths
    ));
    assert!(!is_builtin_clone(&path(spoofed_fn_id, "Clone"), &paths));
}

#[test]
fn restrictive_custom_traits_decline() {
    let base = Trait {
        is_auto: false,
        is_unsafe: false,
        is_dyn_compatible: true,
        items: vec![Id(1)],
        generics: Generics {
            params: Vec::new(),
            where_predicates: Vec::new(),
        },
        bounds: Vec::new(),
        implementations: Vec::new(),
    };
    let index = HashMap::new();

    for declaration in [
        Trait {
            is_auto: true,
            ..base.clone()
        },
        Trait {
            is_unsafe: true,
            ..base.clone()
        },
        Trait {
            bounds: vec![GenericBound::Outlives("'static".to_owned())],
            ..base.clone()
        },
        Trait {
            items: vec![Id(1), Id(2)],
            ..base
        },
    ] {
        assert!(!has_supported_callable_trait_shape(
            &declaration,
            &index,
            &HashMap::new()
        ));
    }
}

#[test]
fn owning_interface_callback_input_rejects_mutable_receiver() {
    let generics = || Generics {
        params: Vec::new(),
        where_predicates: Vec::new(),
    };
    let path = |id, name: &str| RustdocPath {
        path: name.to_owned(),
        id: Id(id),
        args: None,
    };
    let item = |id, name: &str, inner| Item {
        id: Id(id),
        crate_id: 0,
        name: Some(name.to_owned()),
        span: None,
        visibility: rustdoc_types::Visibility::Public,
        docs: None,
        links: HashMap::new(),
        attrs: Vec::new(),
        deprecation: None,
        const_stability: None,
        stability: None,
        inner,
    };
    let service = item(
        1,
        "Service",
        ItemEnum::Trait(Trait {
            is_auto: false,
            is_unsafe: false,
            is_dyn_compatible: true,
            items: vec![Id(2)],
            generics: generics(),
            bounds: vec![GenericBound::TraitBound {
                trait_: path(3, "Send"),
                generic_params: Vec::new(),
                modifier: rustdoc_types::TraitBoundModifier::None,
            }],
            implementations: Vec::new(),
        }),
    );
    let update = item(
        2,
        "update",
        ItemEnum::Function(Function {
            sig: rustdoc_types::FunctionSignature {
                inputs: vec![(
                    "self".to_owned(),
                    Type::BorrowedRef {
                        lifetime: None,
                        is_mutable: true,
                        type_: Box::new(Type::Generic("Self".to_owned())),
                    },
                )],
                output: None,
                is_c_variadic: false,
            },
            generics: generics(),
            header: rustdoc_types::FunctionHeader {
                is_const: false,
                is_unsafe: false,
                is_async: false,
                abi: rustdoc_types::Abi::Rust,
            },
            has_body: false,
            default_unstable: None,
        }),
    );
    let summary = |name: &str, kind| ItemSummary {
        crate_id: 0,
        path: name.split("::").map(str::to_owned).collect(),
        kind,
    };
    let index = HashMap::from([(service.id, service), (update.id, update)]);
    let paths = HashMap::from([
        (Id(1), summary("witness::Service", ItemKind::Trait)),
        (Id(3), summary("core::marker::Send", ItemKind::Trait)),
        (Id(4), summary("alloc::boxed::Box", ItemKind::Struct)),
    ]);
    let input = Type::ResolvedPath(RustdocPath {
        args: Some(Box::new(rustdoc_types::GenericArgs::AngleBracketed {
            args: vec![rustdoc_types::GenericArg::Type(Type::DynTrait(
                rustdoc_types::DynTrait {
                    traits: vec![rustdoc_types::PolyTrait {
                        trait_: path(1, "Service"),
                        generic_params: Vec::new(),
                    }],
                    lifetime: None,
                },
            ))],
            constraints: Vec::new(),
        })),
        ..path(4, "Box")
    });
    let error = project_native_callback_input(&input, &index, &paths, &BTreeMap::new(), None)
        .expect_err("a mutable native receiver cannot share the callback's owned interface");
    assert!(
        error.contains("native callback interface method `update`"),
        "{error}"
    );
}
