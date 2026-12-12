use rustdoc_types::{Attribute, Crate, Generics, Id, Impl, Item, ItemEnum, ItemKind, Type};
use terrane_ir_interop::futures::{Awaitable, Boundary, is_definitely_inapplicable};
use terrane_ir_interop::public_bindings::is_documented_public;

use super::{gap, member_path};
use crate::Gap;
use crate::native::requirements::{
    BorrowedFutureMethodCandidate, CallableCandidate, Converter, IntoFutureCandidate,
    NativeRequirements, Unsupported, has_requirements, is_explicit_positive_impl,
};

pub(super) fn collect(
    document: &Crate,
    item: &Item,
    path: &str,
    requirements: &mut NativeRequirements,
    gaps: &mut Vec<Gap>,
) {
    if matches!(item.inner, ItemEnum::Function(_)) {
        match constructor(document, item) {
            Some(Ok(candidate)) => {
                requirements.constructors.insert(path.to_owned(), candidate);
            }
            Some(Err(reason)) => {
                requirement_gap(gaps, path, "constructor", reason);
            }
            None => {}
        }
        return;
    }
    let Some((generics, implementations)) = nominal_parts(item) else {
        return;
    };
    collect_owner(
        document,
        item.id,
        generics,
        implementations,
        path,
        requirements,
        gaps,
    );
}

fn constructor(document: &Crate, item: &Item) -> Option<Result<CallableCandidate, Unsupported>> {
    let ItemEnum::Function(function) = &item.inner else {
        return None;
    };
    if function.header.is_async
        || item
            .attrs
            .iter()
            .any(|attr| matches!(attr, Attribute::TargetFeature { .. }))
    {
        return None;
    }
    let Type::ResolvedPath(output) = function.sig.output.as_ref()? else {
        return None;
    };
    // A named nominal return is an owned value, not a reference or an opaque future.
    // An alias need not be owned; its spelling alone is not sufficient evidence.
    let output = document.paths.get(&output.id)?;
    if !matches!(
        output.kind,
        ItemKind::Struct | ItemKind::Enum | ItemKind::Union
    ) {
        return None;
    }
    if !has_requirements(&function.generics)
        && !matches!(
            Boundary::classify(function, &document.index, &document.paths, None).awaitable,
            Some(Awaitable::Unproven(_))
        )
    {
        return None;
    }
    Some(
        document
            .paths
            .get(&item.id)
            .ok_or(Unsupported::new("missing native function definition path"))
            .and_then(|definition| {
                Converter::new(&document.paths).callable(&definition.path, function)
            }),
    )
}

fn nominal_parts(item: &Item) -> Option<(&Generics, &[Id])> {
    match &item.inner {
        ItemEnum::Struct(owner) => Some((&owner.generics, &owner.impls)),
        ItemEnum::Enum(owner) => Some((&owner.generics, &owner.impls)),
        ItemEnum::Union(owner) => Some((&owner.generics, &owner.impls)),
        _ => None,
    }
}

fn implementation(document: &Crate, id: Id) -> Option<&Impl> {
    match &document.index.get(&id)?.inner {
        ItemEnum::Impl(implementation) => Some(implementation),
        _ => None,
    }
}

fn collect_owner(
    document: &Crate,
    owner: Id,
    generics: &Generics,
    implementations: &[Id],
    path: &str,
    requirements: &mut NativeRequirements,
    gaps: &mut Vec<Gap>,
) {
    let converter = Converter::new(&document.paths);
    let mut awaitable = Vec::new();
    let mut methods = Vec::new();
    for impl_ in implementations
        .iter()
        .filter_map(|id| implementation(document, *id))
    {
        if impl_.trait_.is_none() {
            collect_methods(document, owner, generics, impl_, path, &mut methods, gaps);
        } else {
            match await_candidate(document, &converter, owner, impl_) {
                Some(Ok(candidate)) => awaitable.push(candidate),
                Some(Err(reason)) => requirement_gap(gaps, path, "IntoFuture", reason),
                None => {}
            }
        }
    }
    if !awaitable.is_empty() {
        requirements.into_future.insert(path.to_owned(), awaitable);
    }
    if !methods.is_empty() {
        requirements
            .borrowed_future_methods
            .insert(path.to_owned(), methods);
    }
}

fn collect_methods(
    document: &Crate,
    owner: Id,
    owner_generics: &Generics,
    inherent: &Impl,
    path: &str,
    candidates: &mut Vec<BorrowedFutureMethodCandidate>,
    gaps: &mut Vec<Gap>,
) {
    if !is_explicit_positive_impl(inherent)
        || !matches!(&inherent.for_, Type::ResolvedPath(target) if target.id == owner)
    {
        return;
    }
    let Some(definition) = document.paths.get(&owner) else {
        return;
    };
    let converter = Converter::new(&document.paths);
    for id in &inherent.items {
        let Some(method) = document
            .index
            .get(id)
            .filter(|item| is_documented_public(item))
        else {
            continue;
        };
        let (ItemEnum::Function(function), Some(name)) = (&method.inner, &method.name) else {
            continue;
        };
        if method
            .attrs
            .iter()
            .any(|attr| matches!(attr, Attribute::TargetFeature { .. }))
        {
            continue;
        }
        let Some(returned) = converter.receiver_borrowed_future_return(function) else {
            continue;
        };
        let Some((_, future_impls)) = document.index.get(&returned.id).and_then(nominal_parts)
        else {
            continue;
        };
        let mut method_path = None;
        for future in future_impls
            .iter()
            .filter_map(|id| implementation(document, *id))
            .filter(|implementation| {
                converter.is_future(implementation)
                    && has_requirements(&implementation.generics)
                    && matches!(&implementation.for_, Type::ResolvedPath(target) if target.id == returned.id)
            })
        {
            // The requirements are still useful when obligations are unresolved,
            // but not when the documented impl cannot match this return.
            if is_definitely_inapplicable(
                future,
                returned,
                [Some(&function.generics), Some(&inherent.generics)],
                &document.index,
                &document.paths,
            ) {
                continue;
            }
            let method_path = method_path.get_or_insert_with(|| {
                let mut path = definition.path.clone();
                path.push(name.clone());
                path
            });
            let candidate = associated_output(document, future).and_then(|output| {
                converter.borrowed_future_method(
                    method_path,
                    owner_generics,
                    inherent,
                    function,
                    future,
                    output,
                )
            });
            match candidate {
                Ok(candidate) => candidates.push(candidate),
                Err(reason) => requirement_gap(
                    gaps,
                    &member_path(path, name),
                    "borrowed Future method",
                    reason,
                ),
            }
        }
    }
}

fn await_candidate(
    document: &Crate,
    converter: &Converter<'_>,
    owner: Id,
    implementation: &Impl,
) -> Option<Result<IntoFutureCandidate, Unsupported>> {
    if !converter.is_into_future(implementation) {
        return None;
    }
    let Type::ResolvedPath(self_type) = &implementation.for_ else {
        return None;
    };
    if self_type.id != owner {
        return None;
    }
    Some(
        associated_output(document, implementation)
            .and_then(|output| converter.await_candidate(implementation, output)),
    )
}

fn associated_output<'d>(
    document: &'d Crate,
    implementation: &Impl,
) -> Result<&'d Type, Unsupported> {
    implementation
        .items
        .iter()
        .find_map(|id| {
            let item = document.index.get(id)?;
            match &item.inner {
                ItemEnum::AssocType { type_, .. } if item.name.as_deref() == Some("Output") => {
                    type_.as_ref()
                }
                _ => None,
            }
        })
        .ok_or(Unsupported::new("missing native implementation Output"))
}

fn requirement_gap(gaps: &mut Vec<Gap>, path: &str, operation: &str, reason: Unsupported) {
    gap(
        gaps,
        path,
        format!("native {operation} requirements cannot be retained: {reason}"),
    );
}

#[cfg(test)]
mod tests {
    use rust::GenericParamDefKind;
    use rustdoc_types as rust;

    use super::*;
    use crate::native::requirements::{
        AssociatedRequirement, Bound, Execution, GenericParameter, NativeType, Predicate,
        TypeArgument, TypeArguments,
    };
    use crate::project_rustdoc;

    fn item(id: u32, name: Option<&str>, inner: ItemEnum) -> Item {
        Item {
            id: Id(id),
            crate_id: 0,
            name: name.map(str::to_owned),
            span: None,
            visibility: rust::Visibility::Public,
            docs: None,
            links: std::collections::HashMap::default(),
            attrs: Vec::new(),
            deprecation: None,
            const_stability: None,
            stability: None,
            inner,
        }
    }

    fn module(id: u32, name: &str, children: &[u32]) -> Item {
        item(
            id,
            Some(name),
            ItemEnum::Module(rust::Module {
                is_crate: id == 0,
                items: children.iter().copied().map(Id).collect(),
                is_stripped: false,
            }),
        )
    }

    fn path(id: u32, argument: Option<Type>) -> rust::Path {
        rust::Path {
            path: "use_site_spelling".into(),
            id: Id(id),
            args: argument.map(|type_| {
                Box::new(rust::GenericArgs::AngleBracketed {
                    args: vec![rust::GenericArg::Type(type_)],
                    constraints: Vec::new(),
                })
            }),
        }
    }

    fn binder(name: &str, constrained: bool) -> Generics {
        let type_ = Type::Generic(name.into());
        Generics {
            params: vec![rust::GenericParamDef {
                name: name.into(),
                kind: GenericParamDefKind::Type {
                    bounds: Vec::new(),
                    default: None,
                    is_synthetic: false,
                },
            }],
            where_predicates: if constrained {
                vec![rust::WherePredicate::BoundPredicate {
                    type_,
                    bounds: vec![rust::GenericBound::TraitBound {
                        trait_: path(100, None),
                        generic_params: Vec::new(),
                        modifier: rust::TraitBoundModifier::None,
                    }],
                    generic_params: Vec::new(),
                }]
            } else {
                Vec::new()
            },
        }
    }

    fn function(id: u32, name: &str, is_async: bool) -> Item {
        let parameter = Type::Generic("T".into());
        item(
            id,
            Some(name),
            ItemEnum::Function(rust::Function {
                sig: rust::FunctionSignature {
                    inputs: vec![
                        ("state".into(), parameter.clone()),
                        ("option".into(), Type::Primitive("bool".into())),
                    ],
                    output: Some(Type::ResolvedPath(path(4, Some(parameter)))),
                    is_c_variadic: false,
                },
                generics: binder("T", true),
                header: rust::FunctionHeader {
                    is_const: false,
                    is_unsafe: false,
                    is_async,
                    abi: rust::Abi::Rust,
                },
                has_body: true,
                default_unstable: None,
            }),
        )
    }

    fn owner(id: u32, name: &str, impls: &[u32]) -> Item {
        item(
            id,
            Some(name),
            ItemEnum::Struct(rust::Struct {
                kind: rust::StructKind::Plain {
                    fields: Vec::new(),
                    has_stripped_fields: true,
                },
                generics: binder("State", false),
                impls: impls.iter().copied().map(Id).collect(),
            }),
        )
    }

    fn implementation(id: u32, target: u32, trait_: u32, blanket: bool) -> Item {
        let parameter = Type::Generic("I".into());
        item(
            id,
            None,
            ItemEnum::Impl(Impl {
                is_unsafe: false,
                generics: binder("I", true),
                provided_trait_methods: Vec::new(),
                trait_: Some(path(trait_, None)),
                for_: Type::ResolvedPath(path(target, Some(parameter.clone()))),
                items: vec![Id(10)],
                is_negative: false,
                is_synthetic: false,
                blanket_impl: blanket.then_some(parameter),
            }),
        )
    }

    fn reexport(id: u32, name: &str) -> Item {
        item(
            id,
            Some(name),
            ItemEnum::Use(rust::Use {
                source: "transport::construct".into(),
                name: name.into(),
                id: Some(Id(2)),
                is_glob: false,
            }),
        )
    }

    fn document() -> Crate {
        let output = item(
            10,
            Some("Output"),
            ItemEnum::AssocType {
                default_unstable: None,
                generics: Generics {
                    params: Vec::new(),
                    where_predicates: Vec::new(),
                },
                bounds: Vec::new(),
                type_: Some(Type::ResolvedPath(path(103, Some(Type::Tuple(Vec::new()))))),
            },
        );
        let index = [
            module(0, "native", &[1, 3, 12]),
            module(1, "transport", &[2, 4, 5, 11]),
            function(2, "construct", false),
            reexport(3, "construct"),
            owner(4, "Server", &[6, 7, 8, 9]),
            owner(5, "Graceful", &[9]),
            implementation(6, 4, 101, false),
            implementation(7, 4, 102, false),
            implementation(8, 4, 101, true),
            implementation(9, 5, 101, false),
            output,
            function(11, "construct_async", true),
            reexport(12, "from"),
        ];
        let paths = [
            (2, ItemKind::Function, "native::transport::construct"),
            (4, ItemKind::Struct, "native::transport::Server"),
            (5, ItemKind::Struct, "native::transport::Graceful"),
            (11, ItemKind::Function, "native::transport::construct_async"),
            (100, ItemKind::Trait, "native::Allowed"),
            (
                101,
                ItemKind::Trait,
                "core::future::into_future::IntoFuture",
            ),
            (102, ItemKind::Trait, "native::IntoFuture"),
            (103, ItemKind::TypeAlias, "std::io::error::Result"),
        ];
        Crate {
            root: Id(0),
            crate_version: None,
            includes_private: false,
            index: index.into_iter().map(|item| (item.id, item)).collect(),
            paths: paths
                .into_iter()
                .map(|(id, kind, path)| {
                    (
                        Id(id),
                        rust::ItemSummary {
                            crate_id: u32::from(
                                path.starts_with("core::") || path.starts_with("std::"),
                            ),
                            path: path.split("::").map(str::to_owned).collect(),
                            kind,
                        },
                    )
                })
                .collect(),
            external_crates: std::collections::HashMap::default(),
            target: rust::Target {
                triple: "x86_64-unknown-linux-gnu".into(),
                target_features: Vec::new(),
            },
            format_version: rust::FORMAT_VERSION,
        }
    }

    fn borrowed_method_document() -> Crate {
        let mut document = document();
        let ItemEnum::Struct(server) = &mut document.index.get_mut(&Id(4)).unwrap().inner else {
            unreachable!();
        };
        server.impls.push(Id(13));
        let ItemEnum::Module(module) = &mut document.index.get_mut(&Id(1)).unwrap().inner else {
            unreachable!();
        };
        module.items.push(Id(15));

        let mut inherent = implementation(13, 4, 100, false);
        let ItemEnum::Impl(impl_) = &mut inherent.inner else {
            unreachable!();
        };
        impl_.trait_ = None;
        impl_.items = vec![Id(14)];

        let mut method = function(14, "run", false);
        let ItemEnum::Function(function) = &mut method.inner else {
            unreachable!();
        };
        function.sig.inputs.insert(
            0,
            (
                "self".into(),
                Type::BorrowedRef {
                    lifetime: None,
                    is_mutable: false,
                    type_: Box::new(Type::Generic("Self".into())),
                },
            ),
        );
        function.sig.output = Some(Type::ResolvedPath(borrowed_path(Type::Generic("T".into()))));
        let rust::WherePredicate::BoundPredicate { bounds, .. } =
            &mut function.generics.where_predicates[0]
        else {
            unreachable!();
        };
        let rust::GenericBound::TraitBound { trait_, .. } = &mut bounds[0] else {
            unreachable!();
        };
        trait_.args = Some(Box::new(rust::GenericArgs::AngleBracketed {
            args: Vec::new(),
            constraints: vec![rust::AssocItemConstraint {
                name: "Response".into(),
                args: None,
                binding: rust::AssocItemConstraintKind::Equality(rust::Term::Type(
                    Type::Primitive("bool".into()),
                )),
            }],
        }));
        function
            .generics
            .where_predicates
            .push(rust::WherePredicate::BoundPredicate {
                type_: associated_response("T"),
                bounds: vec![rust::GenericBound::Outlives("'static".into())],
                generic_params: Vec::new(),
            });

        let mut carrier = owner(15, "Borrowed", &[16]);
        let ItemEnum::Struct(carrier_data) = &mut carrier.inner else {
            unreachable!();
        };
        carrier_data.generics.params.insert(0, lifetime("'loan"));
        let mut future = implementation(16, 15, 104, false);
        let ItemEnum::Impl(impl_) = &mut future.inner else {
            unreachable!();
        };
        impl_.generics = binder("Task", true);
        impl_.for_ = Type::ResolvedPath(borrowed_path(Type::Generic("Task".into())));
        impl_.items = vec![Id(17)];

        let mut output = document.index[&Id(10)].clone();
        output.id = Id(17);
        let ItemEnum::AssocType { type_, .. } = &mut output.inner else {
            unreachable!();
        };
        *type_ = Some(associated_response("Task"));

        for item in [inherent, method, carrier, future, output] {
            document.index.insert(item.id, item);
        }
        for (id, kind, path) in [
            (15, ItemKind::Struct, "native::transport::Borrowed"),
            (104, ItemKind::Trait, "core::future::future::Future"),
            (105, ItemKind::Trait, "native::Future"),
        ] {
            document.paths.insert(
                Id(id),
                rust::ItemSummary {
                    crate_id: u32::from(id == 104),
                    path: path.split("::").map(str::to_owned).collect(),
                    kind,
                },
            );
        }
        document
    }

    fn borrowed_path(argument: Type) -> rust::Path {
        rust::Path {
            args: Some(Box::new(rust::GenericArgs::AngleBracketed {
                args: vec![
                    rust::GenericArg::Lifetime("'_".into()),
                    rust::GenericArg::Type(argument),
                ],
                constraints: Vec::new(),
            })),
            ..path(15, None)
        }
    }

    fn associated_response(parameter: &str) -> Type {
        Type::QualifiedPath {
            name: "Response".into(),
            args: None,
            self_type: Box::new(Type::Generic(parameter.into())),
            trait_: Some(path(100, None)),
        }
    }

    fn lifetime(name: &str) -> rust::GenericParamDef {
        rust::GenericParamDef {
            name: name.into(),
            kind: GenericParamDefKind::Lifetime {
                outlives: Vec::new(),
            },
        }
    }

    fn function_mut(document: &mut Crate, id: u32) -> &mut rust::Function {
        let ItemEnum::Function(function) = &mut document.index.get_mut(&Id(id)).unwrap().inner
        else {
            unreachable!();
        };
        function
    }

    fn borrowed_method(document: &mut Crate) -> &mut rust::Function {
        function_mut(document, 14)
    }

    fn borrowed_return_region(function: &mut rust::Function) -> &mut String {
        let Some(Type::ResolvedPath(path)) = &mut function.sig.output else {
            unreachable!();
        };
        let Some(rust::GenericArgs::AngleBracketed { args, .. }) = path.args.as_deref_mut() else {
            unreachable!();
        };
        let rust::GenericArg::Lifetime(region) = &mut args[0] else {
            unreachable!();
        };
        region
    }

    fn borrowed_method_impl(document: &mut Crate, id: u32) -> &mut Impl {
        let ItemEnum::Impl(impl_) = &mut document.index.get_mut(&Id(id)).unwrap().inner else {
            unreachable!();
        };
        impl_
    }

    #[test]
    fn borrowed_method_retains_native_contract() {
        let projection = project_rustdoc(&borrowed_method_document(), "api").unwrap();
        let requirements = &projection.requirements;
        let [candidate] = requirements.borrowed_future_methods["/api/transport/Server"].as_slice()
        else {
            panic!("expected a single borrowed Future method");
        };
        assert_eq!(
            candidate.method.path,
            ["native", "transport", "Server", "run"]
        );
        assert_eq!(candidate.method.execution, Execution::Sync);
        assert_eq!(candidate.receiver_lifetime, None);
        for (scope, binder) in [
            (&candidate.owner_generics, "State"),
            (&candidate.impl_generics, "I"),
            (&candidate.method.generics, "T"),
            (&candidate.future.generics, "Task"),
        ] {
            assert!(matches!(
                scope.parameters.as_slice(),
                [GenericParameter::Type { name, .. }] if name == binder
            ));
        }
        let [
            Predicate::Bound { bounds, .. },
            Predicate::Bound {
                subject: associated,
                ..
            },
        ] = candidate.method.generics.predicates.as_slice()
        else {
            panic!("expected both method predicates");
        };
        let [Bound::Trait { trait_, .. }] = bounds.as_slice() else {
            panic!("expected the method trait bound");
        };
        assert!(matches!(
            &trait_.arguments,
            Some(TypeArguments::AngleBracketed { bindings, .. })
                if matches!(bindings.as_slice(), [binding] if binding.name == "Response"
                    && matches!(&binding.requirement, AssociatedRequirement::Equality {
                        type_: NativeType::Primitive { name }
                    } if name == "bool"))
        ));
        assert!(matches!(
            associated,
            NativeType::Associated { name, self_type, trait_: Some(trait_), .. }
                if name == "Response" && trait_.path == ["native", "Allowed"]
                    && matches!(&**self_type, NativeType::Parameter { name } if name == "T")
        ));
        let NativeType::Path { path } = candidate.method.output.as_ref().unwrap() else {
            panic!("expected a nominal physical return");
        };
        assert_eq!(path.path, ["native", "transport", "Borrowed"]);
        assert_eq!(
            candidate.future.trait_.path,
            ["core", "future", "future", "Future"]
        );
        assert!(matches!(
            &candidate.future.output,
            NativeType::Associated { name, self_type, trait_: Some(trait_), .. }
                if name == "Response" && trait_.path == ["native", "Allowed"]
                    && matches!(&**self_type, NativeType::Parameter { name } if name == "Task")
        ));
        let yaml = crate::write_native_requirements(requirements).unwrap();
        assert_eq!(
            crate::read_native_requirements(&yaml).unwrap(),
            *requirements
        );
    }

    #[test]
    fn named_receiver_region_must_match_output() {
        let mut document = borrowed_method_document();
        let function = borrowed_method(&mut document);
        let Type::BorrowedRef {
            lifetime: region, ..
        } = &mut function.sig.inputs[0].1
        else {
            unreachable!();
        };
        *region = Some("'loan".into());
        function.generics.params.insert(0, lifetime("'loan"));
        function.generics.params.insert(1, lifetime("'other"));
        for region in ["'loan", "'_"] {
            *borrowed_return_region(borrowed_method(&mut document)) = region.into();
            let projection = project_rustdoc(&document, "api").unwrap();
            assert_eq!(
                projection.requirements.borrowed_future_methods["/api/transport/Server"][0]
                    .receiver_lifetime
                    .as_deref(),
                Some("'loan")
            );
        }
        for region in ["'static", "'other"] {
            *borrowed_return_region(borrowed_method(&mut document)) = region.into();
            let projection = project_rustdoc(&document, "api").unwrap();
            assert!(
                projection.requirements.borrowed_future_methods.is_empty(),
                "{region}"
            );
            assert!(!projection_has_borrowed_future_gap(
                &projection.gaps,
                "/api/transport/Server::run"
            ));
        }
    }

    fn projection_has_borrowed_future_gap(gaps: &[Gap], path: &str) -> bool {
        gaps.iter().any(|gap| {
            gap.path == path
                && gap
                    .reason
                    .starts_with("native borrowed Future method requirements")
        })
    }

    #[test]
    fn owned_build_omits_borrowed_future_gap() {
        let mut document = borrowed_method_document();
        document.index.get_mut(&Id(14)).unwrap().name = Some("build".into());
        let method = borrowed_method(&mut document);
        method.generics.params.clear();
        method.generics.where_predicates.clear();
        method.sig.inputs.truncate(1);
        method.sig.output = Some(Type::ResolvedPath(path(
            15,
            Some(Type::Primitive("bool".into())),
        )));
        let ItemEnum::Struct(carrier) = &mut document.index.get_mut(&Id(15)).unwrap().inner else {
            unreachable!();
        };
        carrier.generics.params.remove(0);
        borrowed_method_impl(&mut document, 13)
            .generics
            .where_predicates
            .clear();
        borrowed_method_impl(&mut document, 16).for_ = Type::ResolvedPath(path(
            15,
            Some(Type::Tuple(vec![Type::Generic("Task".into())])),
        ));

        let projection = project_rustdoc(&document, "api").unwrap();
        let crate::Kind::Class(owner) =
            &projection.interface.namespaces["api/transport"].declarations["Server"].kind
        else {
            panic!("expected the builder class");
        };
        let build = &owner.methods["build"].function;
        assert_eq!(build.receiver, crate::Receiver::Shared);
        assert!(!build.is_async);
        assert_eq!(
            build.result,
            Some(crate::Type::Apply(
                "Borrowed".into(),
                vec![crate::Type::Named("bool".into())]
            ))
        );
        assert!(projection.requirements.borrowed_future_methods.is_empty());
        assert!(!projection_has_borrowed_future_gap(
            &projection.gaps,
            "/api/transport/Server::build"
        ));
    }

    #[test]
    fn specialized_future_gap_needs_match() {
        let mut document = borrowed_method_document();
        let tuple = |argument| Type::Tuple(vec![argument]);
        borrowed_method_impl(&mut document, 16).for_ =
            Type::ResolvedPath(borrowed_path(tuple(Type::Generic("Task".into()))));
        let ItemEnum::AssocType { type_, .. } = &mut document.index.get_mut(&Id(17)).unwrap().inner
        else {
            unreachable!();
        };
        *type_ = Some(Type::Array {
            type_: Box::new(Type::Primitive("u8".into())),
            len: "2".into(),
        });
        let method_path = "/api/transport/Server::run";

        borrowed_method(&mut document).sig.output = Some(Type::ResolvedPath(borrowed_path(
            Type::Primitive("bool".into()),
        )));
        let mismatch = project_rustdoc(&document, "api").unwrap();
        assert!(mismatch.requirements.borrowed_future_methods.is_empty());
        assert!(!projection_has_borrowed_future_gap(
            &mismatch.gaps,
            method_path
        ));

        borrowed_method(&mut document).sig.output = Some(Type::ResolvedPath(borrowed_path(tuple(
            Type::Generic("T".into()),
        ))));
        let unsupported = project_rustdoc(&document, "api").unwrap();
        assert!(unsupported.requirements.borrowed_future_methods.is_empty());
        assert!(unsupported.gaps.contains(&Gap {
            path: method_path.into(),
            reason: "native borrowed Future method requirements cannot be retained: unsupported native type".into(),
        }));
    }

    fn nested_future_document(output_lifetime: Option<&str>) -> Crate {
        let mut document = borrowed_method_document();
        let method = borrowed_method(&mut document);
        method.generics.params = vec![lifetime("'loan"), lifetime("'other")];
        method.generics.where_predicates.clear();
        method.sig.inputs.truncate(1);
        let Type::BorrowedRef { lifetime, .. } = &mut method.sig.inputs[0].1 else {
            unreachable!();
        };
        *lifetime = Some("'loan".into());
        method.sig.output = Some(Type::ResolvedPath(path(
            15,
            Some(Type::Tuple(vec![Type::BorrowedRef {
                lifetime: output_lifetime.map(str::to_owned),
                is_mutable: false,
                type_: Box::new(Type::Primitive("u8".into())),
            }])),
        )));

        let ItemEnum::Struct(carrier) = &mut document.index.get_mut(&Id(15)).unwrap().inner else {
            unreachable!();
        };
        carrier.generics.params.remove(0);
        borrowed_method_impl(&mut document, 16).for_ = Type::ResolvedPath(path(
            15,
            Some(Type::Tuple(vec![Type::Generic("Task".into())])),
        ));
        document
    }

    fn repeated_future_document(names: [&str; 2], aliases: bool, nested: bool) -> Crate {
        let mut document = if nested {
            nested_future_document(Some("'loan"))
        } else {
            borrowed_method_document()
        };
        // Alias<T> = <T as Allowed>::Response can give the same type for
        // different inputs. The use sites retain their alias spellings.
        document.index.insert(
            Id(18),
            item(
                18,
                Some("Alias"),
                ItemEnum::TypeAlias(rust::TypeAlias {
                    type_: associated_response("T"),
                    generics: binder("T", true),
                }),
            ),
        );
        for (id, kind, segments) in [
            (18, ItemKind::TypeAlias, ["native", "transport", "Alias"]),
            (106, ItemKind::Trait, ["core", "marker", "Copy"]),
        ] {
            document.paths.insert(
                Id(id),
                rust::ItemSummary {
                    crate_id: u32::from(id == 106),
                    path: segments.map(str::to_owned).into(),
                    kind,
                },
            );
        }
        let ItemEnum::Struct(carrier) = &mut document.index.get_mut(&Id(15)).unwrap().inner else {
            unreachable!();
        };
        carrier
            .generics
            .params
            .extend(binder("Other", false).params);

        let applied = |[left, right]: [Type; 2]| {
            let mut path = if nested {
                path(15, Some(left))
            } else {
                borrowed_path(left)
            };
            let Some(rust::GenericArgs::AngleBracketed { args, .. }) = path.args.as_deref_mut()
            else {
                unreachable!();
            };
            args.push(rust::GenericArg::Type(right));
            Type::ResolvedPath(path)
        };
        borrowed_method(&mut document).sig.output = Some(applied(names.map(|name| {
            let primitive = Type::Primitive(name.into());
            let argument = if aliases {
                Type::ResolvedPath(path(18, Some(primitive)))
            } else {
                primitive
            };
            if nested {
                Type::Tuple(vec![
                    Type::BorrowedRef {
                        lifetime: Some("'loan".into()),
                        is_mutable: false,
                        type_: Box::new(Type::Primitive("u8".into())),
                    },
                    argument,
                ])
            } else {
                argument
            }
        })));
        let future = borrowed_method_impl(&mut document, 16);
        let [rust::WherePredicate::BoundPredicate { bounds, .. }] =
            future.generics.where_predicates.as_mut_slice()
        else {
            unreachable!();
        };
        let [rust::GenericBound::TraitBound { trait_, .. }] = bounds.as_mut_slice() else {
            unreachable!();
        };
        *trait_ = path(106, None);
        future.for_ = applied(["Task", "Task"].map(|name| Type::Generic(name.into())));
        let ItemEnum::AssocType { type_, .. } = &mut document.index.get_mut(&Id(17)).unwrap().inner
        else {
            unreachable!();
        };
        *type_ = Some(Type::Primitive("bool".into()));
        document
    }

    #[test]
    fn alias_method_keeps_requirement() {
        let document = repeated_future_document(["u8", "u16"], true, false);
        let projection = project_rustdoc(&document, "api").unwrap();
        let [candidate] =
            projection.requirements.borrowed_future_methods["/api/transport/Server"].as_slice()
        else {
            panic!("expected the borrowed Future method");
        };
        assert_eq!(
            candidate.method.path,
            ["native", "transport", "Server", "run"]
        );
        assert!(!projection_has_borrowed_future_gap(
            &projection.gaps,
            "/api/transport/Server::run"
        ));

        let document = repeated_future_document(["u8", "u16"], false, false);
        let mismatch = project_rustdoc(&document, "api").unwrap();
        assert!(mismatch.requirements.borrowed_future_methods.is_empty());
        assert!(!projection_has_borrowed_future_gap(
            &mismatch.gaps,
            "/api/transport/Server::run"
        ));
    }

    #[test]
    fn alias_nested_loan_keeps_gap() {
        let document = repeated_future_document(["u8", "u16"], true, true);
        let projection = project_rustdoc(&document, "api").unwrap();
        assert!(projection.requirements.borrowed_future_methods.is_empty());
        assert!(projection.gaps.contains(&Gap {
            path: "/api/transport/Server::run".into(),
            reason: "native borrowed Future method requirements cannot be retained: future return needs a direct receiver lifetime".into(),
        }));
    }

    #[test]
    fn nested_receiver_loan_reports_gap() {
        for lifetime in [None, Some("'_"), Some("'loan")] {
            let projection = project_rustdoc(&nested_future_document(lifetime), "api").unwrap();
            assert!(projection.requirements.borrowed_future_methods.is_empty());
            assert!(
                projection.gaps.contains(&Gap {
                    path: "/api/transport/Server::run".into(),
                    reason: "native borrowed Future method requirements cannot be retained: future return needs a direct receiver lifetime".into(),
                }),
                "{lifetime:?}"
            );
        }
    }

    #[test]
    fn unrelated_nested_loan_omits_gap() {
        for lifetime in ["'other", "'static"] {
            let projection =
                project_rustdoc(&nested_future_document(Some(lifetime)), "api").unwrap();
            assert!(projection.requirements.borrowed_future_methods.is_empty());
            assert!(
                !projection_has_borrowed_future_gap(&projection.gaps, "/api/transport/Server::run"),
                "{lifetime}"
            );
        }
    }

    #[test]
    fn unsupported_method_evidence_is_not_published() {
        type Case = (&'static str, fn(&mut Crate));
        let cases: &[Case] = &[
            ("native async", |doc| {
                borrowed_method(doc).header.is_async = true;
            }),
            ("mutable self", |doc| {
                let Type::BorrowedRef { is_mutable, .. } =
                    &mut borrowed_method(doc).sig.inputs[0].1
                else {
                    unreachable!();
                };
                *is_mutable = true;
            }),
            ("static receiver lifetime", |doc| {
                let Type::BorrowedRef { lifetime, .. } = &mut borrowed_method(doc).sig.inputs[0].1
                else {
                    unreachable!();
                };
                *lifetime = Some("'static".into());
            }),
            ("ordinary input loan", |doc| {
                let receiver = &mut borrowed_method(doc).sig.inputs[0];
                *receiver = (
                    "context".into(),
                    Type::BorrowedRef {
                        lifetime: None,
                        is_mutable: false,
                        type_: Box::new(Type::Primitive("str".into())),
                    },
                );
            }),
            ("non-public", |doc| {
                doc.index.get_mut(&Id(14)).unwrap().visibility = rust::Visibility::Default;
            }),
            ("other loan", |doc| {
                borrowed_method(doc).sig.inputs[1].1 = Type::BorrowedRef {
                    lifetime: None,
                    is_mutable: false,
                    type_: Box::new(Type::Primitive("str".into())),
                };
            }),
            ("nested return loan", |doc| {
                let function = borrowed_method(doc);
                function.generics.params.insert(0, lifetime("'other"));
                let Some(Type::ResolvedPath(returned)) = &mut function.sig.output else {
                    unreachable!();
                };
                let Some(rust::GenericArgs::AngleBracketed { args, .. }) =
                    returned.args.as_deref_mut()
                else {
                    unreachable!();
                };
                args[1] = rust::GenericArg::Type(Type::ResolvedPath(path(
                    4,
                    Some(Type::BorrowedRef {
                        lifetime: Some("'other".into()),
                        is_mutable: false,
                        type_: Box::new(Type::Primitive("str".into())),
                    }),
                )));
            }),
            ("trait method", |doc| {
                borrowed_method_impl(doc, 13).trait_ = Some(path(100, None));
            }),
            ("IntoFuture only", |doc| {
                borrowed_method_impl(doc, 16).trait_ = Some(path(101, None));
            }),
            ("same-named trait", |doc| {
                borrowed_method_impl(doc, 16).trait_ = Some(path(105, None));
            }),
            ("different nominal owner", |doc| {
                borrowed_method_impl(doc, 16).for_ = Type::ResolvedPath(path(5, None));
            }),
            ("no completion", |doc| {
                borrowed_method_impl(doc, 16).items.clear();
            }),
            ("blanket impl", |doc| {
                borrowed_method_impl(doc, 16).blanket_impl = Some(Type::Generic("Task".into()));
            }),
            ("unconditional impl", |doc| {
                borrowed_method_impl(doc, 16)
                    .generics
                    .where_predicates
                    .clear();
            }),
        ];
        for (name, mutate) in cases {
            let mut document = borrowed_method_document();
            mutate(&mut document);
            let projection = project_rustdoc(&document, "api").unwrap();
            assert!(
                projection.requirements.borrowed_future_methods.is_empty(),
                "{name}"
            );
            assert_eq!(
                projection_has_borrowed_future_gap(&projection.gaps, "/api/transport/Server::run"),
                matches!(*name, "other loan" | "nested return loan" | "no completion"),
                "{name}"
            );
        }
    }

    #[test]
    fn sync_constructor_keeps_both_public_paths() {
        let projection = project_rustdoc(&document(), "api").unwrap();
        let constructors = &projection.requirements.constructors;
        let candidate = &constructors["/api/construct"];
        assert_eq!(constructors["/api/from"], *candidate);
        assert_eq!(constructors["/api/transport/construct"], *candidate);
        assert!(!constructors.contains_key("/api/transport/construct_async"));
        assert_eq!(candidate.path, ["native", "transport", "construct"]);
        assert_eq!(candidate.execution, Execution::Sync);
        let [state, option] = candidate.inputs.as_slice() else {
            panic!("expected both parameters");
        };
        assert_eq!(state.name, "state");
        assert_eq!(state.type_, NativeType::Parameter { name: "T".into() });
        assert_eq!(option.name, "option");
        assert_eq!(
            option.type_,
            NativeType::Primitive {
                name: "bool".into()
            }
        );
        let Some(NativeType::Path { path }) = &candidate.output else {
            panic!("expected a named return");
        };
        assert_eq!(path.path, ["native", "transport", "Server"]);
        assert!(matches!(
            candidate.generics.predicates.as_slice(),
            [Predicate::Bound { subject: NativeType::Parameter { name },
                bounds, .. }]
                if name == "T" && matches!(bounds.as_slice(),
                    [Bound::Trait { trait_, .. }]
                        if trait_.path == ["native", "Allowed"])
        ));
        for namespace in ["api", "api/transport"] {
            assert!(
                !projection.interface.namespaces[namespace]
                    .declarations
                    .contains_key("construct")
            );
        }
        assert!(
            !projection.interface.namespaces["api"]
                .declarations
                .contains_key("from")
        );
    }

    #[test]
    fn bound_free_factory_publishes_owned_return() {
        let mut document = document();
        function_mut(&mut document, 2)
            .generics
            .where_predicates
            .clear();
        let projection = project_rustdoc(&document, "api").unwrap();
        let generic = crate::Type::Named("T".into());
        for (namespace, owner) in [
            ("api", "/api/transport/Server"),
            ("api/transport", "Server"),
        ] {
            let crate::Kind::Function(function) =
                &projection.interface.namespaces[namespace].declarations["construct"].kind
            else {
                panic!("the owned nominal factory must remain callable at /{namespace}/construct");
            };
            assert!(!function.is_async);
            assert_eq!(function.throws, None);
            assert_eq!(function.params[0].ty, generic);
            assert_eq!(
                function.result,
                Some(crate::Type::Apply(owner.into(), vec![generic.clone()]))
            );
            let constructor =
                &projection.requirements.constructors[&format!("/{namespace}/construct")];
            assert_eq!(constructor.execution, Execution::Sync);
            assert_eq!(constructor.generics.predicates, []);
        }
        assert!(matches!(
            projection.requirements.into_future["/api/transport/Server"].as_slice(),
            [candidate] if !candidate.generics.predicates.is_empty()
        ));

        // An impl that always applies still has an Output relationship
        // the standalone interface cannot represent.
        borrowed_method_impl(&mut document, 6)
            .generics
            .where_predicates
            .clear();
        let known_awaitable = project_rustdoc(&document, "api").unwrap();
        assert!(
            !known_awaitable.interface.namespaces["api/transport"]
                .declarations
                .contains_key("construct")
        );
        assert!(known_awaitable.gaps.contains(&Gap {
            path: "/api/transport/construct".into(),
            reason: "Rust IntoFuture return has no interface representation for its Output relationship"
                .into(),
        }));
    }

    #[test]
    fn unsupported_requirements_report_all_paths() {
        let mut document = borrowed_method_document();
        let baseline = project_rustdoc(&document, "api").unwrap();
        let unsupported = rust::WherePredicate::BoundPredicate {
            type_: Type::Array {
                type_: Box::new(Type::Primitive("u8".into())),
                len: "2".into(),
            },
            bounds: vec![rust::GenericBound::TraitBound {
                trait_: path(100, None),
                generic_params: Vec::new(),
                modifier: rust::TraitBoundModifier::None,
            }],
            generic_params: Vec::new(),
        };
        function_mut(&mut document, 2)
            .generics
            .where_predicates
            .push(unsupported.clone());
        borrowed_method_impl(&mut document, 6)
            .generics
            .where_predicates
            .push(unsupported.clone());
        borrowed_method(&mut document)
            .generics
            .where_predicates
            .push(unsupported);

        let projection = project_rustdoc(&document, "api").unwrap();
        assert_eq!(projection.interface, baseline.interface);
        for (path, operation) in [
            ("/api/construct", "constructor"),
            ("/api/from", "constructor"),
            ("/api/transport/construct", "constructor"),
            ("/api/transport/Server", "IntoFuture"),
            ("/api/transport/Server::run", "borrowed Future method"),
        ] {
            assert!(
                projection.gaps.contains(&Gap {
                    path: path.into(),
                    reason: format!(
                        "native {operation} requirements cannot be retained: unsupported native type"
                    ),
                }),
                "missing diagnostic at {path}"
            );
        }
        assert!(projection.requirements.constructors.is_empty());
        let awaitability = &projection.requirements.into_future;
        assert!(!awaitability.contains_key("/api/transport/Server"));
        assert!(awaitability.contains_key("/api/transport/Graceful"));
        assert!(projection.requirements.borrowed_future_methods.is_empty());
    }

    #[test]
    fn keeps_only_explicit_std_impl_per_owner() {
        let projection = project_rustdoc(&document(), "api").unwrap();
        let into_future = &projection.requirements.into_future;
        for owner in ["Server", "Graceful"] {
            let [candidate] = into_future[&format!("/api/transport/{owner}")].as_slice() else {
                panic!("expected exactly one explicit impl for {owner}");
            };
            let NativeType::Path { path } = &candidate.self_type else {
                panic!("expected a nominal impl pattern");
            };
            assert_eq!(path.path, ["native", "transport", owner]);
            let Some(TypeArguments::AngleBracketed { arguments, .. }) = &path.arguments else {
                panic!("expected the impl's owner argument");
            };
            assert_eq!(
                arguments,
                &[TypeArgument::Type {
                    type_: NativeType::Parameter { name: "I".into() },
                }],
            );
            assert!(matches!(
                candidate.generics.parameters.as_slice(),
                [GenericParameter::Type { name, .. }] if name == "I"
            ));
            let NativeType::Path { path } = &candidate.output else {
                panic!("expected the await's fallible output");
            };
            assert_eq!(path.path, ["std", "io", "error", "Result"]);
        }
    }
}
