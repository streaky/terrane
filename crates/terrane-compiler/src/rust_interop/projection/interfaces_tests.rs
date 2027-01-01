use super::interfaces::project_external_provided_trait_methods;
use super::test_support::{dependency, projected_foreign_type_item};
use super::{DeclinedItem, ProjectedDependency, ProjectedKind, RustDependency};
use rustdoc_types::{
    Abi, Crate as RustdocCrate, DynTrait, ExternalCrate, Function, FunctionHeader,
    FunctionSignature, GenericArg, GenericArgs, GenericBound, GenericParamDef, GenericParamDefKind,
    Generics, Id, Impl, Item, ItemEnum, ItemKind, ItemSummary, Path, PolyTrait, Struct, StructKind,
    Target, Trait, TraitBoundModifier, Type, Visibility,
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

fn dynamic(id: u32, name: &str) -> Type {
    Type::DynTrait(DynTrait {
        traits: vec![PolyTrait {
            trait_: Path {
                path: name.into(),
                id: Id(id),
                args: None,
            },
            generic_params: Vec::new(),
        }],
        lifetime: None,
    })
}

fn boxed(ty: Type) -> Type {
    Type::ResolvedPath(Path {
        path: "Box".into(),
        id: Id(30),
        args: Some(Box::new(GenericArgs::AngleBracketed {
            args: vec![GenericArg::Type(ty)],
            constraints: Vec::new(),
        })),
    })
}

fn borrowed(ty: Type) -> Type {
    Type::BorrowedRef {
        lifetime: None,
        is_mutable: false,
        type_: Box::new(ty),
    }
}

fn method(doc: &mut RustdocCrate, id: u32) -> &mut Function {
    let ItemEnum::Function(method) = &mut doc.index.get_mut(&Id(id)).unwrap().inner else {
        unreachable!()
    };
    method
}

fn factory_document() -> RustdocCrate {
    let mut doc = defining_document(&["Factory", "Product"]);
    doc.paths.insert(
        Id(30),
        ItemSummary {
            crate_id: 1,
            path: ["alloc", "boxed", "Box"].map(str::to_owned).to_vec(),
            kind: ItemKind::Struct,
        },
    );
    for id in [21, 23] {
        let method = method(&mut doc, id);
        method.has_body = false;
        method
            .sig
            .inputs
            .push(("self".into(), borrowed(Type::Generic("Self".into()))));
    }
    doc
}

fn project_factory(doc: &RustdocCrate) -> Result<super::ProjectedInterface, String> {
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
}

#[test]
fn recursive_dyn_results() {
    let mut doc = factory_document();
    method(&mut doc, 23).sig.output = Some(boxed(dynamic(20, "Factory")));
    for target in [(20, "Factory"), (22, "Product")] {
        method(&mut doc, 21).sig.output = Some(boxed(dynamic(target.0, target.1)));
        let error = project_factory(&doc).unwrap_err();
        assert!(
            error.contains("recursive interface `traits::Factory`"),
            "{error}"
        );
    }
    // Without a cycle, the ordinary owning-result restriction still applies.
    method(&mut doc, 23).sig.output = Some(Type::Primitive("i64".into()));
    let error = project_factory(&doc).unwrap_err();
    assert!(
        error.contains("owning trait-object carrier results"),
        "{error}"
    );
    method(&mut doc, 21).sig.output = Some(Type::Primitive("i64".into()));
    assert_eq!(project_factory(&doc).unwrap().methods.len(), 1);
}

#[test]
fn recursive_dyn_inputs() {
    let mut doc = factory_document();
    let ItemEnum::Trait(factory) = &mut doc.index.get_mut(&Id(20)).unwrap().inner else {
        unreachable!()
    };
    factory.items.push(Id(24));
    let (id, mut visit) = action(Id(24));
    visit.name = Some("visit".into());
    doc.index.insert(id, visit);
    method(&mut doc, 24).sig.inputs = vec![
        ("self".into(), borrowed(Type::Generic("Self".into()))),
        ("other".into(), boxed(dynamic(20, "Factory"))),
    ];

    let projected = project_factory(&doc).unwrap();
    assert_eq!(projected.methods.len(), 1);
    assert_eq!(projected.methods[0].function.name, "act");
    let [declined] = projected.declined_methods.as_slice() else {
        panic!("expected only the recursive default to decline: {projected:?}");
    };
    assert_eq!(declined.rust_path, "trait::visit");
    assert!(
        declined
            .reason
            .contains("recursive interface `traits::Factory`"),
        "{declined:?}"
    );

    // The same owning input is admissible when the other trait is independent.
    method(&mut doc, 24).sig.inputs[1].1 = boxed(dynamic(22, "Product"));
    let projected = project_factory(&doc).unwrap();
    assert_eq!(projected.declined_methods, &[]);
    assert!(
        projected
            .methods
            .iter()
            .any(|method| method.provided && method.function.name == "visit")
    );

    // A direct borrowed object fails the ownership rule before admission.
    method(&mut doc, 24).has_body = false;
    method(&mut doc, 24).sig.inputs[1].1 = borrowed(dynamic(20, "Factory"));
    let error = project_factory(&doc).unwrap_err();
    assert!(
        error.contains("trait member `visit`: parameter `other`: trait objects require an owning"),
        "{error}"
    );
}

#[test]
fn recursive_generic_bound() {
    let mut doc = factory_document();
    method(&mut doc, 21)
        .sig
        .inputs
        .push(("other".into(), boxed(dynamic(20, "Factory"))));
    let ItemEnum::Function(mut function) = action(Id(31)).1.inner else {
        unreachable!()
    };
    function.generics.params.push(GenericParamDef {
        name: "T".into(),
        kind: GenericParamDefKind::Type {
            bounds: vec![GenericBound::TraitBound {
                trait_: Path {
                    path: "Factory".into(),
                    id: Id(20),
                    args: None,
                },
                generic_params: Vec::new(),
                modifier: TraitBoundModifier::None,
            }],
            default: None,
            is_synthetic: false,
        },
    });
    let input = Type::Generic("T".into());
    function.sig.inputs.push((
        "value".into(),
        Type::BorrowedRef {
            lifetime: None,
            is_mutable: true,
            type_: Box::new(input.clone()),
        },
    ));
    let project = |function: &Function| {
        super::project_function(
            function,
            &doc.index,
            &doc.paths,
            &BTreeMap::new(),
            Some("consume"),
            false,
        )
    };
    let error = project(&function).unwrap_err();
    assert!(
        error.contains("generic input bound `traits::Factory`"),
        "{error}"
    );
    assert!(
        error.contains("recursive interface `traits::Factory`"),
        "{error}"
    );

    // An owned generic still has its concrete native crossing without an adapter.
    function.sig.inputs[0].1 = input;
    let projected = project(&function).unwrap();
    assert!(projected.parameters[0].generic_interface.is_none());
    assert_eq!(projected.parameters[0].generic_bounds, ["traits::Factory"]);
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
    let artifacts = std::cell::RefCell::new(artifacts);
    let packages = super::package_identities::Packages::new(&graph, &artifacts);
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
