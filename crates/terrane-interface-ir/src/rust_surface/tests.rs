use super::*;
use rustdoc_types::{
    Abi, Function as RustFunction, FunctionHeader, FunctionSignature, GenericArg, GenericArgs,
    GenericParamDef, GenericParamDefKind, Generics, Path, Target,
};

fn item(id: u32, name: &str, visibility: Visibility, inner: ItemEnum) -> Item {
    Item {
        id: Id(id),
        crate_id: 0,
        name: Some(name.into()),
        span: None,
        visibility,
        docs: None,
        links: std::collections::HashMap::new(),
        attrs: Vec::new(),
        deprecation: None,
        const_stability: None,
        stability: None,
        inner,
    }
}

fn public_item(id: u32, name: &str, inner: ItemEnum) -> Item {
    item(id, name, Visibility::Public, inner)
}

fn module(id: u32, name: &str, visibility: Visibility, items: &[u32]) -> Item {
    let is_stripped = visibility == Visibility::Default;
    item(
        id,
        name,
        visibility,
        ItemEnum::Module(Module {
            is_crate: id == 0,
            items: items.iter().copied().map(Id).collect(),
            is_stripped,
        }),
    )
}

fn document(items: impl IntoIterator<Item = Item>) -> Crate {
    Crate {
        root: Id(0),
        crate_version: None,
        includes_private: true,
        index: items.into_iter().map(|item| (item.id, item)).collect(),
        paths: std::collections::HashMap::new(),
        external_crates: std::collections::HashMap::new(),
        target: Target {
            triple: "x86_64-unknown-linux-gnu".into(),
            target_features: Vec::new(),
        },
        format_version: rustdoc_types::FORMAT_VERSION,
    }
}

fn generics(name: Option<&str>) -> Generics {
    Generics {
        params: name
            .into_iter()
            .map(|name| GenericParamDef {
                name: name.into(),
                kind: GenericParamDefKind::Type {
                    bounds: Vec::new(),
                    default: None,
                    is_synthetic: false,
                },
            })
            .collect(),
        where_predicates: Vec::new(),
    }
}

fn named_type(id: u32, name: &str, arg: Option<RustType>) -> RustType {
    RustType::ResolvedPath(Path {
        path: name.into(),
        id: Id(id),
        args: arg.map(|ty| {
            Box::new(GenericArgs::AngleBracketed {
                args: vec![GenericArg::Type(ty)],
                constraints: Vec::new(),
            })
        }),
    })
}

fn function(output: Option<RustType>) -> ItemEnum {
    ItemEnum::Function(RustFunction {
        sig: FunctionSignature {
            inputs: Vec::new(),
            output,
            is_c_variadic: false,
        },
        generics: generics(None),
        header: FunctionHeader {
            is_const: false,
            is_unsafe: false,
            is_async: false,
            abi: Abi::Rust,
        },
        has_body: true,
        default_unstable: None,
    })
}

fn structure(parameter: Option<&str>, impls: &[u32]) -> ItemEnum {
    ItemEnum::Struct(Struct {
        kind: StructKind::Plain {
            fields: Vec::new(),
            has_stripped_fields: true,
        },
        generics: generics(parameter),
        impls: impls.iter().copied().map(Id).collect(),
    })
}

fn import(id: u32, name: &str, source: &str, target: u32, is_glob: bool) -> Item {
    public_item(
        id,
        name,
        ItemEnum::Use(Use {
            source: source.into(),
            name: name.into(),
            id: Some(Id(target)),
            is_glob,
        }),
    )
}

#[test]
fn foreign_glob_visibility_shadowing_and_local_ids() {
    use rustdoc_types::{ExternalCrate, ItemKind, ItemSummary};

    let mut facade = document([
        module(0, "facade", Visibility::Public, &[1, 2, 3, 4]),
        import(1, "left", "left", 21, true),
        import(2, "right", "right", 22, true),
        item(3, "Blocked", Visibility::Default, structure(None, &[])),
        import(4, "Renamed", "left::Original", 23, false),
    ]);
    let graph = [(1, "left"), (2, "right")].map(|(crate_id, name)| {
        facade.external_crates.insert(
            crate_id,
            ExternalCrate {
                name: name.into(),
                html_root_url: None,
                path: format!("{name}.rlib").into(),
            },
        );
        facade.paths.insert(
            Id(20 + crate_id),
            ItemSummary {
                crate_id,
                path: vec![name.into()],
                kind: ItemKind::Module,
            },
        );
        let mut dependency = document([
            module(0, name, Visibility::Public, &[1, 2, 3, 4]),
            public_item(1, "Clash", structure(None, &[])),
            public_item(2, "Blocked", structure(None, &[])),
            item(3, "Private", Visibility::Default, structure(None, &[])),
            public_item(
                4,
                if name == "left" {
                    "Original"
                } else {
                    "Visible"
                },
                structure(None, &[]),
            ),
        ]);
        dependency.paths.insert(
            Id(0),
            ItemSummary {
                crate_id: 0,
                path: vec![name.into()],
                kind: ItemKind::Module,
            },
        );
        if name == "left" {
            let definition = ItemSummary {
                crate_id: 0,
                path: vec![name.into(), "Original".into()],
                kind: ItemKind::Struct,
            };
            dependency.paths.insert(Id(4), definition.clone());
            facade.paths.insert(
                Id(23),
                ItemSummary {
                    crate_id,
                    ..definition
                },
            );
        }
        RustdocDependency {
            crate_id,
            document: dependency,
            namespace: None,
        }
    });

    let without_documents = project_rustdoc(&facade, "api").unwrap();
    assert!(
        without_documents.interface.namespaces["api"]
            .declarations
            .is_empty()
    );
    assert!(
        without_documents.gaps.iter().any(|gap| {
            gap.path == "/api/*" && gap.reason.contains("defining document required")
        })
    );

    let projected = project_rustdoc_with_dependencies(&facade, "api", &graph).unwrap();
    let root = &projected.interface.namespaces["api"];
    assert_eq!(
        root.declarations
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["Original", "Visible"],
    );
    assert_eq!(
        projected
            .gaps
            .iter()
            .map(|gap| (gap.path.as_str(), gap.reason.as_str()))
            .collect::<Vec<_>>(),
        [
            (
                "/api/Clash",
                "multiple Rust exports collide at this Terrane name"
            ),
            (
                "/api/Renamed",
                "public type re-export alias of /api/Original has no interface representation"
            ),
        ],
    );
}

#[test]
fn public_paths_preserve_identity_and_glob_shadowing() {
    let doc = document([
        module(0, "native", Visibility::Public, &[1, 2, 3, 4, 5, 6, 7]),
        module(1, "schema", Visibility::Public, &[8]),
        module(2, "hidden", Visibility::Default, &[9, 10, 11]),
        import(3, "Renamed", "schema::Record", 8, false),
        import(4, "hidden", "hidden", 2, true),
        item(5, "blocked", Visibility::Default, function(None)),
        public_item(6, "read", function(Some(named_type(8, "Renamed", None)))),
        public_item(7, "Collision", function(None)),
        public_item(8, "Record", structure(None, &[])),
        public_item(9, "Revealed", structure(None, &[])),
        public_item(10, "blocked", function(None)),
        public_item(11, "Collision", structure(None, &[])),
    ]);
    let projected = project_rustdoc(&doc, "api").unwrap();
    assert_eq!(
        projected
            .interface
            .namespaces
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["api", "api/schema"]
    );
    let root = &projected.interface.namespaces["api"];
    assert_eq!(
        root.declarations
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["Revealed", "read"]
    );
    let Kind::Function(read) = &root.declarations["read"].kind else {
        panic!("expected function")
    };
    assert_eq!(read.result, Some(Type::Named("/api/schema/Record".into())));
    assert_eq!(
        projected
            .gaps
            .iter()
            .map(|gap| gap.path.as_str())
            .collect::<Vec<_>>(),
        ["/api/Collision", "/api/Renamed"]
    );
}

fn inherent(id: u32, parameter: Option<&str>, target: RustType, members: &[u32]) -> Item {
    item(
        id,
        "",
        Visibility::Default,
        ItemEnum::Impl(Impl {
            is_unsafe: false,
            generics: generics(parameter),
            provided_trait_methods: Vec::new(),
            trait_: None,
            for_: target,
            items: members.iter().copied().map(Id).collect(),
            is_negative: false,
            is_synthetic: false,
            blanket_impl: None,
        }),
    )
}

#[test]
fn uniform_impl_renaming_skips_private_and_specialized() {
    let doc = document([
        module(0, "native", Visibility::Public, &[1]),
        public_item(1, "Handle", structure(Some("T"), &[2, 3])),
        inherent(
            2,
            Some("U"),
            named_type(1, "Handle", Some(RustType::Generic("U".into()))),
            &[4, 5],
        ),
        inherent(
            3,
            None,
            named_type(1, "Handle", Some(RustType::Primitive("u32".into()))),
            &[6],
        ),
        public_item(4, "value", function(Some(RustType::Generic("U".into())))),
        item(5, "secret", Visibility::Default, function(None)),
        public_item(6, "only_u32", function(None)),
    ]);
    let projected = project_rustdoc(&doc, "api").unwrap();
    let Kind::Class(owner) = &projected.interface.namespaces["api"].declarations["Handle"].kind
    else {
        panic!("expected opaque class");
    };
    assert_eq!(
        owner.methods.keys().map(String::as_str).collect::<Vec<_>>(),
        ["value"]
    );
    assert_eq!(
        owner.methods["value"].function.result,
        Some(Type::Named("T".into()))
    );
    assert_eq!(projected.gaps.len(), 1);
    assert_eq!(projected.gaps[0].path, "/api/Handle::only_u32");
}

#[test]
fn inherited_result_uses_declaring_trait_slot() {
    let base = Path {
        path: "Base".into(),
        id: Id(1),
        args: None,
    };
    let trait_ = |items, bounds| {
        ItemEnum::Trait(rustdoc_types::Trait {
            is_auto: false,
            is_unsafe: false,
            is_dyn_compatible: false,
            items,
            generics: generics(None),
            bounds,
            implementations: Vec::new(),
        })
    };
    let mut get = function(Some(RustType::QualifiedPath {
        name: "Output".into(),
        args: None,
        self_type: Box::new(RustType::Generic("Self".into())),
        trait_: Some(base.clone()),
    }));
    let ItemEnum::Function(method) = &mut get else {
        unreachable!()
    };
    method
        .sig
        .inputs
        .push(("self".into(), RustType::Generic("Self".into())));
    let mut doc = document([
        module(0, "native", Visibility::Public, &[1, 2]),
        public_item(1, "Base", trait_(vec![Id(3), Id(4)], Vec::new())),
        public_item(
            2,
            "Derived",
            trait_(
                Vec::new(),
                vec![rustdoc_types::GenericBound::TraitBound {
                    trait_: base,
                    generic_params: Vec::new(),
                    modifier: rustdoc_types::TraitBoundModifier::None,
                }],
            ),
        ),
        item(3, "get", Visibility::Default, get),
        item(
            4,
            "Output",
            Visibility::Default,
            ItemEnum::AssocType {
                generics: generics(None),
                bounds: Vec::new(),
                type_: None,
                default_unstable: None,
            },
        ),
    ]);
    doc.paths.insert(
        Id(1),
        rustdoc_types::ItemSummary {
            crate_id: 0,
            path: vec!["native".into(), "Base".into()],
            kind: rustdoc_types::ItemKind::Trait,
        },
    );
    let projected = project_rustdoc(&doc, "api").unwrap();
    let Kind::Interface(derived) =
        &projected.interface.namespaces["api"].declarations["Derived"].kind
    else {
        panic!("expected Derived interface")
    };
    assert_eq!(derived.associated, BTreeSet::from(["Output".into()]));
    assert_eq!(
        derived.methods["get"].function.result,
        Some(Type::Associated(
            Box::new(Type::Named("Self".into())),
            "Output".into()
        ))
    );
}

#[test]
fn renderer_name_rules_match_projection_contexts() {
    let with_param = |name: &str| {
        let mut item = function(None);
        let ItemEnum::Function(function) = &mut item else {
            unreachable!()
        };
        function
            .sig
            .inputs
            .push((name.into(), RustType::Primitive("bool".into())));
        item
    };
    let with_generic = |name: &str, output| {
        let mut item = function(output);
        let ItemEnum::Function(function) = &mut item else {
            unreachable!()
        };
        function.generics = generics(Some(name));
        item
    };
    let doc = document([
        module(
            0,
            "native",
            Visibility::Public,
            &[1, 2, 3, 4, 5, 6, 12, 13, 14],
        ),
        public_item(1, "from", function(None)),
        module(2, "from", Visibility::Public, &[7, 11]),
        public_item(3, "instance", structure(None, &[])),
        public_item(4, "bad_parameter", with_param("this")),
        public_item(5, "accepted", with_param("from")),
        public_item(6, "Owner", structure(None, &[8])),
        public_item(7, "read", function(Some(named_type(11, "async", None)))),
        inherent(8, None, named_type(6, "Owner", None), &[9, 10]),
        public_item(9, "to", function(None)),
        public_item(10, "get", function(None)),
        public_item(11, "async", structure(None, &[])),
        public_item(12, "marker", with_generic("mutable", None)),
        public_item(
            13,
            "bad_reference",
            with_generic("mutable", Some(RustType::Generic("mutable".into()))),
        ),
        public_item(14, "bad_binder", with_generic("this", None)),
    ]);
    let projection = project_rustdoc(&doc, "api").unwrap();
    assert_eq!(
        projection
            .gaps
            .iter()
            .map(|gap| gap.path.as_str())
            .collect::<Vec<_>>(),
        [
            "/api/Owner::to",
            "/api/bad_binder",
            "/api/bad_parameter",
            "/api/bad_reference",
            "/api/from",
            "/api/instance"
        ],
    );
    assert!(projection.gaps.iter().any(|gap| {
        gap.path == "/api/bad_reference"
            && gap
                .reason
                .contains("`mutable` cannot be referenced as a Terrane type")
    }));
    let source = crate::render_terrane(&projection.interface).unwrap();
    assert!(source.contains("public function accepted; from bool"));
    assert!(source.contains("public function read /api/from/async;"));
    assert!(source.contains("public function marker of (mutable);"));
    assert!(source.contains("public static function get;"));
    assert_eq!(crate::read_terrane(&source).unwrap(), projection.interface);
}

#[test]
fn macro_function_path_collisions_omit_both_exports() {
    let doc = document([
        module(0, "surface", Visibility::Public, &[1, 2, 3, 4]),
        public_item(1, "alpha", ItemEnum::Macro(String::new())),
        public_item(2, "zeta", ItemEnum::Macro(String::new())),
        public_item(3, "identity", ItemEnum::Macro(String::new())),
        module(4, "macros", Visibility::Public, &[5, 6, 7]),
        public_item(5, "alpha", function(None)),
        public_item(6, "zeta", function(None)),
        public_item(7, "helper", function(None)),
    ]);

    // `alpha` is visited before the module and `zeta` is visited after it.
    let projected = project_rustdoc(&doc, "surface").unwrap();
    let declarations = &projected.interface.namespaces["surface/macros"].declarations;
    assert_eq!(
        declarations.keys().map(String::as_str).collect::<Vec<_>>(),
        ["helper", "identity"],
    );
    assert_eq!(
        projected.gaps,
        ["alpha", "zeta"].map(|name| Gap {
            path: format!("/surface/macros/{name}"),
            reason: "multiple Rust exports collide at this Terrane name".into(),
        }),
    );
    let bindings = project_rustdoc_macro_bindings(
        &doc,
        "surface",
        &[],
        "surface",
        &ResolvedBuildId::new("build"),
    )
    .unwrap();
    assert_eq!(
        bindings.keys().map(String::as_str).collect::<Vec<_>>(),
        ["/surface/macros/identity"],
    );
}

#[test]
fn visible_dependencies_cannot_share_another_types_path() {
    use rustdoc_types::{ExternalCrate, ItemKind, ItemSummary};

    let mut facade = document([
        module(0, "facade", Visibility::Public, &[1, 2]),
        public_item(1, "Token", structure(None, &[])),
        public_item(2, "fetch", function(Some(named_type(3, "Token", None)))),
    ]);
    facade.external_crates.insert(
        1,
        ExternalCrate {
            name: "dep".into(),
            html_root_url: None,
            path: "dep.rlib".into(),
        },
    );
    let summary = ItemSummary {
        crate_id: 0,
        path: vec!["dep".into(), "Token".into()],
        kind: ItemKind::Struct,
    };
    facade.paths.insert(
        Id(3),
        ItemSummary {
            crate_id: 1,
            ..summary.clone()
        },
    );
    let mut dependency = document([
        module(0, "dep", Visibility::Public, &[1]),
        public_item(1, "Token", structure(None, &[])),
    ]);
    dependency.paths.insert(Id(1), summary);
    let mut graph = [RustdocDependency {
        crate_id: 1,
        document: dependency,
        namespace: Some("/api".into()),
    }];

    let error = project_rustdoc_with_dependencies(&facade, "api", &graph).unwrap_err();
    assert!(error.contains("distinct Rustdoc identities share Terrane path `/api/Token`"));

    graph[0].namespace = Some("/dependency".into());
    let projection = project_rustdoc_with_dependencies(&facade, "api", &graph).unwrap();
    let Kind::Function(fetch) = &projection.interface.namespaces["api"].declarations["fetch"].kind
    else {
        panic!("expected fetch")
    };
    assert_eq!(fetch.result, Some(Type::Named("/dependency/Token".into())));

    // A facade may project the very same identity at its dependency path.
    facade
        .index
        .insert(Id(1), import(1, "Token", "dep::Token", 3, false));
    graph[0].namespace = Some("/api".into());
    let projection = project_rustdoc_with_dependencies(&facade, "api", &graph).unwrap();
    let Kind::Function(fetch) = &projection.interface.namespaces["api"].declarations["fetch"].kind
    else {
        panic!("expected fetch")
    };
    assert_eq!(fetch.result, Some(Type::Named("Token".into())));
}

#[test]
fn visible_dependency_functions_cannot_share_another_path() {
    use rustdoc_types::{ExternalCrate, ItemKind, ItemSummary};

    let mut facade = document([
        module(0, "facade", Visibility::Public, &[1, 2]),
        module(1, "nested", Visibility::Public, &[3]),
        public_item(2, "nested", function(None)),
        public_item(3, "run", function(None)),
    ]);
    facade.external_crates.insert(
        1,
        ExternalCrate {
            name: "dep".into(),
            html_root_url: None,
            path: "dep.rlib".into(),
        },
    );
    let summary = ItemSummary {
        crate_id: 0,
        path: vec!["dep".into(), "original".into()],
        kind: ItemKind::Function,
    };
    facade.paths.insert(
        Id(4),
        ItemSummary {
            crate_id: 1,
            ..summary.clone()
        },
    );
    let mut dependency = document([
        module(0, "dep", Visibility::Public, &[1, 2]),
        public_item(1, "original", function(None)),
        import(2, "run", "dep::original", 1, false),
    ]);
    dependency.paths.insert(Id(1), summary);
    let graph = [RustdocDependency {
        crate_id: 1,
        document: dependency,
        namespace: Some("/api/nested".into()),
    }];

    let error = project_rustdoc_with_dependencies(&facade, "api", &graph).unwrap_err();
    assert!(error.contains("distinct Rustdoc identities share Terrane path `/api/nested/run`"));

    // The nested namespace can coexist with the outer function, and the
    // declarations at the shared path can both refer to the same function.
    facade
        .index
        .insert(Id(3), import(3, "run", "dep::original", 4, false));
    let projection = project_rustdoc_with_dependencies(&facade, "api", &graph).unwrap();
    assert!(projection.gaps.is_empty(), "{:?}", projection.gaps);
    let source = crate::render_terrane(&projection.interface).unwrap();
    assert!(source.contains("public function nested;"));
    assert!(source.contains("namespace api/nested\n\npublic function run;"));
    assert!(!source.contains("public function original;"));
}
