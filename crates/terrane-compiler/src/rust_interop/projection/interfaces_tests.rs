use super::interfaces::project_external_provided_trait_methods;
use super::test_support::{dependency, projected_foreign_type_item};
use super::{DeclinedItem, ProjectedDependency, ProjectedKind, RustDependency};
use rustdoc_types::{
    Abi, Crate as RustdocCrate, ExternalCrate, Function, FunctionHeader, FunctionSignature,
    Generics, Id, Impl, Item, ItemEnum, ItemKind, ItemSummary, Path, Struct, StructKind, Target,
    Trait, Type, Visibility,
};
use std::collections::{BTreeMap, HashMap};

fn generics() -> Generics {
    Generics {
        params: Vec::new(),
        where_predicates: Vec::new(),
    }
}

fn item(id: Id, name: Option<&str>, inner: ItemEnum) -> (Id, Item) {
    (
        id,
        Item {
            id,
            crate_id: 0,
            name: name.map(str::to_owned),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            const_stability: None,
            stability: None,
            inner,
        },
    )
}

fn document(
    index: impl IntoIterator<Item = (Id, Item)>,
    paths: impl IntoIterator<Item = (Id, ItemSummary)>,
) -> RustdocCrate {
    RustdocCrate {
        root: Id(0),
        crate_version: None,
        includes_private: false,
        index: index.into_iter().collect(),
        paths: paths.into_iter().collect(),
        external_crates: HashMap::new(),
        target: Target {
            triple: "x86_64-unknown-linux-gnu".to_owned(),
            target_features: Vec::new(),
        },
        format_version: rustdoc_types::FORMAT_VERSION,
    }
}

fn summary(crate_id: u32, root: &str, name: &str, kind: ItemKind) -> ItemSummary {
    ItemSummary {
        crate_id,
        path: vec![root.to_owned(), name.to_owned()],
        kind,
    }
}

fn action(id: Id) -> (Id, Item) {
    item(
        id,
        Some("act"),
        ItemEnum::Function(Function {
            sig: FunctionSignature {
                inputs: Vec::new(),
                output: Some(Type::Primitive("i64".to_owned())),
                is_c_variadic: false,
            },
            generics: generics(),
            header: FunctionHeader {
                is_const: false,
                is_unsafe: false,
                is_async: false,
                abi: Abi::Rust,
            },
            has_body: true,
            default_unstable: None,
        }),
    )
}

fn owner_document(traits: &[&str], explicit: bool) -> RustdocCrate {
    let owner = Id(1);
    let mut paths = vec![(owner, summary(0, "owner", "Owner", ItemKind::Struct))];
    let mut entries = Vec::new();
    let mut impls = Vec::new();
    for (index, name) in (0u32..).zip(traits) {
        let trait_id = Id(2 + index * 3);
        let impl_id = Id(trait_id.0 + 1);
        let method = Id(trait_id.0 + 2);
        paths.push((trait_id, summary(1, "traits", name, ItemKind::Trait)));
        impls.push(impl_id);
        entries.push(action(method));
        entries.push(item(
            impl_id,
            None,
            ItemEnum::Impl(Impl {
                is_unsafe: false,
                generics: generics(),
                provided_trait_methods: if explicit {
                    Vec::new()
                } else {
                    vec!["act".to_owned()]
                },
                trait_: Some(Path {
                    path: format!("traits::{name}"),
                    id: trait_id,
                    args: None,
                }),
                for_: Type::ResolvedPath(Path {
                    path: "Owner".to_owned(),
                    id: owner,
                    args: None,
                }),
                items: if explicit { vec![method] } else { Vec::new() },
                is_negative: false,
                is_synthetic: false,
                blanket_impl: None,
            }),
        ));
    }
    entries.push(item(
        owner,
        Some("Owner"),
        ItemEnum::Struct(Struct {
            kind: StructKind::Unit,
            generics: generics(),
            impls,
        }),
    ));
    let mut document = document(entries, paths);
    document.external_crates.insert(
        1,
        ExternalCrate {
            name: "traits".to_owned(),
            html_root_url: None,
            path: "/traits.rmeta".into(),
        },
    );
    document
}

fn defining_document(traits: &[&str]) -> RustdocCrate {
    let mut entries = Vec::new();
    let mut paths = Vec::new();
    for (index, name) in (0u32..).zip(traits) {
        // Defining documents use their own IDs, not the references' IDs.
        let trait_id = Id(20 + index * 2);
        let method = Id(trait_id.0 + 1);
        paths.push((trait_id, summary(0, "traits", name, ItemKind::Trait)));
        entries.push(action(method));
        entries.push(item(
            trait_id,
            Some(name),
            ItemEnum::Trait(Trait {
                is_auto: false,
                is_unsafe: false,
                is_dyn_compatible: true,
                items: vec![method],
                generics: generics(),
                bounds: Vec::new(),
                implementations: Vec::new(),
            }),
        ));
    }
    document(entries, paths)
}

#[test]
fn recursive_dyn_results() {
    use rustdoc_types::{DynTrait, GenericArg, GenericArgs, PolyTrait};

    let mut doc = defining_document(&["Factory", "Product"]);
    doc.paths.insert(
        Id(30),
        ItemSummary {
            crate_id: 1,
            path: ["alloc", "boxed", "Box"].map(str::to_owned).to_vec(),
            kind: ItemKind::Struct,
        },
    );
    let boxed = |id, name: &str| {
        Type::ResolvedPath(Path {
            path: "Box".into(),
            id: Id(30),
            args: Some(Box::new(GenericArgs::AngleBracketed {
                args: vec![GenericArg::Type(Type::DynTrait(DynTrait {
                    traits: vec![PolyTrait {
                        trait_: Path {
                            path: name.into(),
                            id: Id(id),
                            args: None,
                        },
                        generic_params: Vec::new(),
                    }],
                    lifetime: None,
                }))],
                constraints: Vec::new(),
            })),
        })
    };
    let project = |doc: &RustdocCrate| {
        let ItemEnum::Trait(trait_) = &doc.index[&Id(20)].inner else {
            unreachable!()
        };
        super::interfaces::project_interface_with_future_proofs(
            trait_,
            &doc.index,
            &doc.paths,
            "facade::Factory",
            None,
        )
    };
    for id in [Id(21), Id(23)] {
        let ItemEnum::Function(method) = &mut doc.index.get_mut(&id).unwrap().inner else {
            unreachable!()
        };
        method.has_body = false;
        method.sig.inputs.push((
            "self".into(),
            Type::BorrowedRef {
                lifetime: None,
                is_mutable: false,
                type_: Box::new(Type::Generic("Self".into())),
            },
        ));
        method.sig.output = Some(boxed(20, "Factory"));
    }
    for target in [(20, "Factory"), (22, "Product")] {
        let ItemEnum::Function(method) = &mut doc.index.get_mut(&Id(21)).unwrap().inner else {
            unreachable!()
        };
        method.sig.output = Some(boxed(target.0, target.1));
        let error = project(&doc).unwrap_err();
        assert!(
            error.contains("recursive interface `traits::Factory`"),
            "{error}"
        );
    }
    // Without a cycle, the ordinary owning-result restriction still applies.
    let ItemEnum::Function(method) = &mut doc.index.get_mut(&Id(23)).unwrap().inner else {
        unreachable!()
    };
    method.sig.output = Some(Type::Primitive("i64".into()));
    let error = project(&doc).unwrap_err();
    assert!(
        error.contains("owning trait-object carrier results"),
        "{error}"
    );
    let ItemEnum::Function(method) = &mut doc.index.get_mut(&Id(21)).unwrap().inner else {
        unreachable!()
    };
    method.sig.output = Some(Type::Primitive("i64".into()));
    assert_eq!(project(&doc).unwrap().methods.len(), 1);
}

fn recover(
    traits: &[&str],
    defining: &[(&str, &[&str])],
    trait_artifact_package: Option<&str>,
    explicit: bool,
    include_defaults: bool,
) -> ProjectedDependency {
    let mut dependencies = vec![dependency("owner", "owner", &[])];
    dependencies.extend(
        defining
            .iter()
            .map(|(name, _)| dependency(name, "traits", &[])),
    );
    let mut documents = vec![owner_document(traits, explicit)];
    documents.extend(defining.iter().map(|(_, traits)| defining_document(traits)));
    let rustdocs = dependencies
        .iter()
        .zip(documents)
        .map(|(dependency, document): (&RustDependency, _)| (dependency, document, BTreeMap::new()))
        .collect::<Vec<_>>();
    let mut projected = dependencies
        .iter()
        .map(|dependency| ProjectedDependency {
            name: dependency.name.clone(),
            package: dependency.package.clone(),
            version: dependency.version.clone(),
            items: Vec::new(),
            declined: Vec::new(),
            native_alias_identities: BTreeMap::new(),
            associated_implementations: Vec::new(),
            partial_declines: Vec::new(),
        })
        .collect::<Vec<_>>();
    projected[0].items.push(projected_foreign_type_item(
        "/deps/owner",
        "Owner",
        "owner::Owner",
        "unrelated",
    ));
    projected[0].declined.push(DeclinedItem {
        rust_path: "owner::Owner::act".to_owned(),
        reason: "not initially projectable".to_owned(),
    });
    let aliases = vec![BTreeMap::new(); rustdocs.len()];
    let mut cargo_packages = Vec::new();
    let mut edges = Vec::new();
    for dependency in &dependencies {
        let name = dependency.name.as_str();
        cargo_packages.push((name, name, "1.0.0", name));
        edges.push(("root", name, name));
    }
    let metadata = super::test_support::cargo_metadata(&cargo_packages, &edges);
    let graph = metadata.graph();
    let artifacts = trait_artifact_package
        .into_iter()
        .map(|package| ("/traits.rmeta".into(), package.to_owned()))
        .collect();
    let packages = super::package_identities::Packages::new(&graph, artifacts);
    project_external_provided_trait_methods(
        &mut projected,
        &rustdocs,
        (&aliases, &[]),
        include_defaults,
        None,
        &packages,
    );
    projected.remove(0)
}

#[test]
fn keeps_both_explicit_trait_operations() {
    let projected = recover(
        &["First", "Second"],
        &[("traits", &["First", "Second"])],
        Some("traits"),
        true,
        false,
    );
    let mut recovered = projected
        .items
        .iter()
        .filter(|item| item.name == "act")
        .map(|item| item.rust_path.as_str())
        .collect::<Vec<_>>();
    recovered.sort_unstable();
    assert_eq!(
        recovered,
        [
            "<owner::Owner as traits::First>::act",
            "<owner::Owner as traits::Second>::act",
        ]
    );
    assert!(
        !projected
            .declined
            .iter()
            .any(|item| item.rust_path == "owner::Owner::act")
    );
}

#[test]
fn default_only_operations_gated() {
    for include_defaults in [true, false] {
        let projected = recover(
            &["First"],
            &[("traits", &["First"])],
            Some("traits"),
            false,
            include_defaults,
        );
        assert_eq!(
            projected.items.iter().any(|item| matches!(&item.kind,
                ProjectedKind::ForeignType { static_methods, .. } if static_methods.iter().any(
                    |method| method.native_path.as_deref() == Some("<owner::Owner as traits::First>::act")
                )
            )),
            include_defaults
        );
    }
}

#[test]
fn requires_package_evidence() {
    let first = ("first", &["Shared"][..]);
    let second = ("second", &["Shared"][..]);
    for definitions in [&[first][..], &[first, second]] {
        let projected = recover(&["Shared"], definitions, None, true, false);
        let [owner] = projected.items.as_slice() else {
            panic!("unverified trait unexpectedly recovered a qualified operation");
        };
        let ProjectedKind::ForeignType { static_methods, .. } = &owner.kind else {
            panic!("expected a native owner");
        };
        assert_eq!(static_methods.as_slice(), []);
        assert_eq!(projected.declined[0].rust_path, "owner::Owner::act");
    }
}
