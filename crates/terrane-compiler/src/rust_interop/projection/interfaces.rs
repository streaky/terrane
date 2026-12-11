//! Rustdoc interface projection decisions.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use rustdoc_types::{
    Crate as RustdocCrate, Function, GenericArg, GenericArgs, GenericParamDefKind, Generics, Id,
    Item, ItemEnum, ItemSummary, Type,
};
use terrane_ir_interop::associated::{self, SlotError};
use terrane_ir_interop::binders::{
    path_type_arguments, positional_binders, type_mentions_generic, type_parameters,
};
use terrane_ir_interop::futures::{Awaitable, Boundary};
use terrane_ir_interop::loans::contains_reference;
use terrane_ir_interop::traits::{
    self, Capability, InterfaceMethod, Member, MethodSource, Supertrait,
};

use super::methods::{disambiguate_static_method_owner_generics, project_operation_owner_generics};
use super::{
    DeclinedItem, ProjectedAssociatedType, ProjectedDependency, ProjectedInterface,
    ProjectedInterfaceMethod, ProjectedItem, ProjectedKind, ProjectedParameter,
    ProjectedSupertrait, ProjectedType, Receiver, RustDependency, project_function_with_generics,
    project_type, render_generic_bound, render_resolved_path,
};

pub(super) fn project_interface(
    declaration: &rustdoc_types::Trait,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    rust_path: &str,
) -> Result<ProjectedInterface, String> {
    project_interface_with_future_proofs(declaration, index, paths, rust_path, None)
}

#[expect(
    clippy::too_many_lines,
    reason = "interface admission keeps inherited and member-level evidence together"
)]
pub(super) fn project_interface_with_future_proofs(
    declaration: &rustdoc_types::Trait,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    rust_path: &str,
    future_proofs: Option<&super::future_probes::DocumentProofs<'_>>,
) -> Result<ProjectedInterface, String> {
    if !declaration.generics.params.is_empty() {
        return Err("trait has generic or lifetime parameters".to_owned());
    }
    if !declaration.generics.where_predicates.is_empty() {
        return Err("trait has unsupported where predicates".to_owned());
    }
    let mut send = false;
    let mut sync = false;
    let mut requires_drop = false;
    let mut methods = Vec::new();
    let mut declined_methods = Vec::new();
    let mut associated_type = None;
    let mut supertraits = Vec::new();
    for supertrait in traits::supertraits(declaration, index, paths) {
        match supertrait? {
            Supertrait::Capability(Capability::Send, _) => send = true,
            Supertrait::Capability(Capability::Sync, _) => sync = true,
            Supertrait::Capability(Capability::Drop, _) => requires_drop = true,
            Supertrait::Declaration(trait_, supertrait) => {
                let supertrait_rust_path =
                    render_resolved_path(trait_, index, paths, &BTreeMap::new())?;
                let projected = project_interface_with_future_proofs(
                    supertrait,
                    index,
                    paths,
                    &supertrait_rust_path,
                    future_proofs,
                )?;
                send |= projected.send;
                sync |= projected.sync;
                requires_drop |= projected.requires_drop;
                if let Some(inherited_type) = projected.associated_type {
                    match &associated_type {
                        None => associated_type = Some(inherited_type),
                        Some(existing) if existing == &inherited_type => {}
                        Some(_) => {
                            return Err(
                                "trait closure contains more than one associated type".to_owned()
                            );
                        }
                    }
                }
                for method in projected.methods {
                    if !methods.contains(&method) {
                        methods.push(method);
                    }
                }
                for declined in projected.declined_methods {
                    if !declined_methods.contains(&declined) {
                        declined_methods.push(declined);
                    }
                }
                let direct = ProjectedSupertrait {
                    namespace: String::new(),
                    name: trait_
                        .path
                        .rsplit("::")
                        .next()
                        .unwrap_or(&trait_.path)
                        .to_owned(),
                    rust_path: supertrait_rust_path,
                };
                if !supertraits.contains(&direct) {
                    supertraits.push(direct);
                }
                for inherited in projected.supertraits {
                    if !supertraits.contains(&inherited) {
                        supertraits.push(inherited);
                    }
                }
            }
        }
    }
    for item in traits::members(declaration, index) {
        let Some(item) = item else {
            return Err("trait member is missing from rustdoc".to_owned());
        };
        let name = item
            .name
            .as_deref()
            .ok_or_else(|| "trait has an unnamed member".to_owned())?;
        let member = Member::of(item);
        if let Member::Associated(slot) = member {
            if associated_type.is_some() {
                return Err("trait closure contains more than one associated type".to_owned());
            }
            let bounds = slot
                .map_err(|error| match error {
                    SlotError::Generic => format!("associated type `{name}` is generic"),
                    SlotError::Default => format!("associated type `{name}` has a default"),
                })?
                .iter()
                .map(|bound| render_generic_bound(bound, &[], index, paths, &BTreeMap::new()))
                .collect::<Result<Vec<_>, _>>()?;
            associated_type = Some(ProjectedAssociatedType {
                name: name.to_owned(),
                rust_path: format!("{rust_path}::{name}"),
                bounds,
                docs: item.docs.clone(),
            });
            continue;
        }
        let Member::Method(function) = member else {
            return Err(format!("trait member `{name}` is not a receiver method"));
        };
        let method = InterfaceMethod::of(function);
        let provided = method.is_provided();
        let member_path = format!("trait::{name}");
        let decline = match method {
            InterfaceMethod::ProvidedWithWherePredicates => {
                Some("provided method has unsupported where predicates")
            }
            InterfaceMethod::ProvidedAssociatedFunction => {
                Some("provided associated function is not a receiver method")
            }
            InterfaceMethod::RequiredAssociatedFunction => {
                return Err(format!("trait member `{name}` is an associated function"));
            }
            InterfaceMethod::Required | InterfaceMethod::Provided => None,
        };
        if let Some(reason) = decline {
            declined_methods.push(DeclinedItem {
                rust_path: member_path,
                reason: reason.to_owned(),
            });
            continue;
        }
        let supplied = associated_type.as_ref().map_or_default(|associated| {
            BTreeMap::from([(
                format!("Self::{}", associated.name),
                ProjectedType::Associated(super::ProjectedAssociatedTypeRef {
                    owner: "Self".to_owned(),
                    owner_type: None,
                    owner_arguments: Vec::new(),
                    trait_rust_path: Some(rust_path.to_owned()),
                    trait_arguments: Vec::new(),
                    member: associated.name.clone(),
                }),
            )])
        });
        if let Some(parameter) = function.generics.params.first() {
            return Err(format!(
                "trait member `{name}`: open generic `{}`",
                parameter.name
            ));
        }
        let projected = match project_function_with_generics(
            function,
            index,
            paths,
            &BTreeMap::new(),
            Some(name),
            (&supplied, Some(&declaration.generics)),
            false,
            future_proofs,
        ) {
            Ok(projected) => projected,
            Err(reason) if provided => {
                declined_methods.push(DeclinedItem {
                    rust_path: member_path,
                    reason,
                });
                continue;
            }
            Err(reason) => return Err(format!("trait member `{name}`: {reason}")),
        };
        if !provided && function.sig.output.as_ref().is_some_and(contains_reference) {
            return Err(format!(
                "trait member `{name}`: required borrowed results cannot be implemented by an owned source result"
            ));
        }
        if !provided && projected.error.is_some() {
            return Err(format!(
                "trait member `{name}`: required Result-returning methods are deferred"
            ));
        }
        if !provided
            && projected
                .parameters
                .iter()
                .any(|parameter| parameter.borrowed && !parameter.ty.has_identity_representation())
        {
            return Err(format!(
                "trait member `{name}`: required borrowed parameters need an identity-preserving native representation"
            ));
        }
        debug_assert!(projected.receiver.is_some());
        methods.push(ProjectedInterfaceMethod {
            function: projected,
            provided,
            owner_rust_path: Some(rust_path.to_owned()),
            docs: item.docs.clone(),
        });
    }
    if methods.iter().any(|method| method.function.is_async) && !send {
        return Err(
            "asynchronous projected methods require a `Send` interface so cancellation cleanup can own and detach receiver state"
                .to_owned(),
        );
    }
    if methods.is_empty() {
        return Err("trait has no projectable receiver methods".to_owned());
    }
    Ok(ProjectedInterface {
        is_unsafe: declaration.is_unsafe,
        methods,
        associated_type,
        supertraits,
        send,
        sync,
        requires_drop,
        declined_methods,
    })
}
pub(super) fn projected_interface_impl_question(
    item: &ProjectedItem,
    interface: &ProjectedInterface,
) -> crate::rust_interop::ImplQuestion {
    let associated_bounds = interface.associated_type.as_ref().map(|associated| {
        let bounds = associated.bounds.join(" + ");
        if bounds.is_empty() {
            "'static".to_owned()
        } else {
            format!("'static + {bounds}")
        }
    });
    let generic = associated_bounds
        .as_ref()
        .map_or_else(String::new, |bounds| {
            format!("<TerraneAssociated: {bounds}>")
        });
    let implementation = if associated_bounds.is_some() {
        "TerraneProjectionImpl<TerraneAssociated>"
    } else {
        "TerraneProjectionImpl"
    };
    let mut source = if associated_bounds.is_some() {
        "struct TerraneProjectionImpl<T>(std::marker::PhantomData<fn() -> T>);\n".to_owned()
    } else {
        "struct TerraneProjectionImpl;\n".to_owned()
    };
    if interface.requires_drop {
        writeln!(
            source,
            "impl{generic} Drop for {implementation} {{ fn drop(&mut self) {{}} }}"
        )
        .expect("writing to a string cannot fail");
    }
    let mut traits = interface
        .supertraits
        .iter()
        .map(|supertrait| supertrait.rust_path.as_str())
        .collect::<Vec<_>>();
    traits.push(&item.rust_path);
    for trait_path in traits {
        writeln!(source, "impl{generic} {trait_path} for {implementation} {{")
            .expect("writing to a string cannot fail");
        if let Some(associated) = &interface.associated_type
            && associated
                .rust_path
                .strip_suffix(&format!("::{}", associated.name))
                == Some(trait_path)
        {
            writeln!(source, "type {} = TerraneAssociated;", associated.name)
                .expect("writing to a string cannot fail");
        }
        for method in interface.methods.iter().filter(|method| {
            !method.provided && method.owner_rust_path.as_deref() == Some(trait_path)
        }) {
            let function = &method.function;
            if function.is_async {
                source.push_str("async ");
            }
            write!(source, "fn {}(", function.name).expect("writing to a string cannot fail");
            source.push_str(match function.receiver {
                Some(Receiver::Borrow) => "&self",
                Some(Receiver::MutableBorrow) => "&mut self",
                Some(Receiver::Move | Receiver::DerefMove(_)) => "self",
                Some(Receiver::BoxedMove) => "self: Box<Self>",
                None => "",
            });
            for parameter in &function.parameters {
                let mut ty = parameter.ty.rust_type();
                if parameter.borrowed {
                    ty = format!(
                        "&{}{}",
                        if parameter.mutable_borrow { "mut " } else { "" },
                        ty
                    );
                }
                write!(source, ", {}: {ty}", parameter.name)
                    .expect("writing to a string cannot fail");
            }
            source.push(')');
            let result = function.error.as_ref().map_or_else(
                || function.result.rust_type(),
                |error| format!("Result<{}, {error}>", function.result.rust_type()),
            );
            if result != "()" {
                write!(source, " -> {result}").expect("writing to a string cannot fail");
            }
            source.push_str(" { todo!() }\n");
        }
        source.push_str("}\n");
    }
    source.push_str("fn main() {}\n");
    crate::rust_interop::ImplQuestion {
        label: item.rust_path.clone(),
        source,
    }
}

pub(super) struct ProjectedTraitOperation {
    pub(super) item: ProjectedItem,
    pub(super) fallback_namespace: String,
}

pub(super) fn owner_trait_namespace(owner_namespace: &str, owner_name: &str) -> String {
    format!(
        "{owner_namespace}/{}",
        owner_name.to_lowercase().replace('_', "-")
    )
}

pub(super) fn trait_fallback_namespace(owner_namespace: &str, trait_path: &str) -> String {
    let segments = trait_path
        .split("::")
        .map(|segment| {
            let mut normalized = String::new();
            let mut separator = false;
            for character in segment.chars() {
                if character.is_ascii_alphanumeric() {
                    normalized.push(character.to_ascii_lowercase());
                    separator = false;
                } else if !normalized.is_empty() && !separator {
                    normalized.push('-');
                    separator = true;
                }
            }
            normalized.trim_end_matches('-').to_owned()
        })
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>()
        .join("/");
    format!("{owner_namespace}/trait/{segments}")
}

pub(super) fn trait_operation_docs(rust_path: &str, docs: Option<&str>) -> String {
    let provenance =
        format!("Projected Rust trait operation `{rust_path}` for this concrete owner.");
    docs.map_or(provenance.clone(), |docs| format!("{provenance}\n\n{docs}"))
}

fn attach_unique_trait_operation(
    items: &mut [ProjectedItem],
    operation: &ProjectedTraitOperation,
    primary_counts: &BTreeMap<(String, String), usize>,
) -> bool {
    let key = (
        operation.item.namespace.clone(),
        operation.item.name.clone(),
    );
    if primary_counts.get(&key).copied().unwrap_or_default() != 1 {
        return false;
    }
    let ProjectedKind::Function(function) = &operation.item.kind else {
        return false;
    };
    let Some((methods, static_methods)) = items.iter_mut().find_map(|item| {
        if owner_trait_namespace(&item.namespace, &item.name) != operation.item.namespace {
            return None;
        }
        match &mut item.kind {
            ProjectedKind::ForeignType {
                methods,
                static_methods,
                ..
            }
            | ProjectedKind::Enum {
                methods,
                static_methods,
                ..
            } => Some((methods, static_methods)),
            _ => None,
        }
    }) else {
        return false;
    };
    let instance = function.receiver.is_some();
    let candidates = if instance {
        &mut *methods
    } else {
        &mut *static_methods
    };
    if candidates
        .iter()
        .any(|candidate| candidate.name == function.name)
    {
        return false;
    }
    let mut function = function.clone();
    if function.native_path.is_none() {
        function.native_path = Some(operation.item.rust_path.clone());
    }
    // Borrowed trait operations historically also have an explicit-receiver
    // associated form, e.g. Row::try_get(row, column). Keep both contracts;
    // neither is an authored-class terrane_static_* shim.
    if let Some(receiver @ (Receiver::Borrow | Receiver::MutableBorrow)) = function.receiver
        && !static_methods
            .iter()
            .any(|candidate| candidate.name == function.name)
        && let Some(owner) = function.native_owner.as_deref()
    {
        let mut associated = function.clone();
        let receiver_lifetime = function.receiver_lifetime.clone();
        let base = owner.split_once('<').map_or(owner, |(base, _)| base);
        associated.receiver = None;
        associated.receiver_lifetime = None;
        associated.parameters.insert(
            0,
            ProjectedParameter {
                borrowed_str: false,
                name: "receiver".to_owned(),
                ty: ProjectedType::Foreign {
                    rust_path: owner.to_owned(),
                    base_rust_path: base.to_owned(),
                    name: base.rsplit("::").next().unwrap_or(base).to_owned(),
                    arguments: Vec::new(),
                },
                borrowed: true,
                mutable_borrow: receiver == Receiver::MutableBorrow,
                borrow_lifetime: receiver_lifetime,
                generic_parameter: None,
                generic_bounds: Vec::new(),
                generic_interface: None,
                associated_type: None,
            },
        );
        static_methods.push(associated);
    }
    if instance {
        methods.push(function);
    } else {
        static_methods.push(function);
    }
    true
}

pub(super) fn merge_projected_trait_operations(
    items: &mut Vec<ProjectedItem>,
    declined: &mut Vec<DeclinedItem>,
    operations: Vec<ProjectedTraitOperation>,
) {
    let mut occupied = items
        .iter()
        .map(|item| (item.namespace.clone(), item.name.clone()))
        .collect::<BTreeSet<_>>();
    let mut primary_counts = BTreeMap::new();
    for operation in &operations {
        *primary_counts
            .entry((
                operation.item.namespace.clone(),
                operation.item.name.clone(),
            ))
            .or_insert(0usize) += 1;
    }
    let mut remaining = Vec::new();
    for operation in operations {
        if attach_unique_trait_operation(items, &operation, &primary_counts) {
            continue;
        }
        remaining.push(operation);
    }
    let operations = remaining;
    let (primary, mut fallback): (Vec<_>, Vec<_>) = operations.into_iter().partition(|operation| {
        let key = (
            operation.item.namespace.clone(),
            operation.item.name.clone(),
        );
        primary_counts.get(&key).copied().unwrap_or_default() == 1 && !occupied.contains(&key)
    });
    for operation in primary {
        occupied.insert((
            operation.item.namespace.clone(),
            operation.item.name.clone(),
        ));
        items.push(operation.item);
    }
    for operation in &mut fallback {
        if let ProjectedKind::Function(function) = &mut operation.item.kind
            && let Some(receiver) = function.receiver.take()
            && let Some(owner) = function.native_owner.as_deref()
        {
            let base_rust_path = owner.split_once('<').map_or(owner, |(base, _)| base);
            let receiver_lifetime = function.receiver_lifetime.take();
            function.receiver_lifetime = None;
            function.parameters.insert(
                0,
                ProjectedParameter {
                    borrowed_str: false,
                    name: "receiver".to_owned(),
                    ty: ProjectedType::Foreign {
                        rust_path: owner.to_owned(),
                        name: base_rust_path
                            .rsplit("::")
                            .next()
                            .unwrap_or(base_rust_path)
                            .to_owned(),
                        base_rust_path: base_rust_path.to_owned(),
                        arguments: Vec::new(),
                    },
                    generic_parameter: None,
                    generic_interface: None,
                    generic_bounds: Vec::new(),
                    associated_type: None,
                    borrowed: !receiver.consumes(),
                    mutable_borrow: receiver == Receiver::MutableBorrow,
                    borrow_lifetime: receiver_lifetime,
                },
            );
        }
        operation
            .item
            .namespace
            .clone_from(&operation.fallback_namespace);
    }
    let mut fallback_counts = BTreeMap::new();
    for operation in &fallback {
        *fallback_counts
            .entry((
                operation.item.namespace.clone(),
                operation.item.name.clone(),
            ))
            .or_insert(0usize) += 1;
    }
    for operation in fallback {
        let key = (
            operation.item.namespace.clone(),
            operation.item.name.clone(),
        );
        if fallback_counts.get(&key).copied().unwrap_or_default() == 1 && !occupied.contains(&key) {
            occupied.insert(key);
            items.push(operation.item);
        } else {
            declined.push(DeclinedItem {
                rust_path: operation.item.rust_path,
                reason:
                    "trait method conflicts within its concrete owner and trait-qualified namespace"
                        .to_owned(),
            });
        }
    }
}
fn defining_traits(
    rustdocs: &[(&RustDependency, RustdocCrate, BTreeMap<Id, String>)],
) -> BTreeMap<String, Option<(usize, Id)>> {
    let mut traits = BTreeMap::new();
    for (dependency_index, (_, document, public_paths)) in rustdocs.iter().enumerate() {
        for (id, summary) in &document.paths {
            if summary.crate_id != 0 || traits::declaration(&document.index, *id).is_none() {
                continue;
            }
            let source = summary.path.join("::");
            for alias in public_paths.get(id).cloned().into_iter().chain([source]) {
                let identity = Some((dependency_index, *id));
                traits
                    .entry(alias)
                    .and_modify(|existing| {
                        if *existing != identity {
                            *existing = None;
                        }
                    })
                    .or_insert(identity);
            }
        }
    }
    traits
}

fn qualify_external_owner(owner: &mut ProjectedType, constructor: &str, name: &str) {
    if let ProjectedType::Foreign {
        name: owner_name,
        rust_path,
        base_rust_path,
        ..
    } = owner
    {
        let arguments = rust_path.find('<').map_or("", |start| &rust_path[start..]);
        *rust_path = format!("{constructor}{arguments}");
        name.clone_into(owner_name);
        constructor.clone_into(base_rust_path);
    }
}

/// Walk the structural types used by concrete future impl matching. Types
/// with independent binders or associated constraints stay declaration-site.
fn visit_future_type(ty: &mut Type, visit: &mut impl FnMut(&mut Type) -> bool) -> bool {
    if !visit(ty) {
        return false;
    }
    match ty {
        Type::ResolvedPath(path) => match path.args.as_deref_mut() {
            None => true,
            Some(GenericArgs::AngleBracketed { args, constraints }) if constraints.is_empty() => {
                args.iter_mut().all(|arg| match arg {
                    GenericArg::Type(ty) => visit_future_type(ty, visit),
                    GenericArg::Lifetime(lifetime) => lifetime == "'static",
                    GenericArg::Const(_) | GenericArg::Infer => false,
                })
            }
            Some(_) => false,
        },
        Type::Tuple(items) => items.iter_mut().all(|item| visit_future_type(item, visit)),
        Type::Slice(inner) | Type::RawPointer { type_: inner, .. } => {
            visit_future_type(inner, visit)
        }
        Type::BorrowedRef {
            type_, lifetime, ..
        } if lifetime.as_deref() == Some("'static") => visit_future_type(type_, visit),
        Type::Generic(_) | Type::Primitive(_) => true,
        _ => false,
    }
}

fn concrete_external_default<'a>(
    function: &'a Function,
    trait_reference: &rustdoc_types::Path,
    trait_generics: &Generics,
    impl_paths: &HashMap<Id, ItemSummary>,
    trait_document: &RustdocCrate,
) -> Cow<'a, Function> {
    let Some(output @ Type::ResolvedPath(_)) = function.sig.output.as_ref() else {
        return Cow::Borrowed(function);
    };
    let mut arguments = type_parameters(trait_generics)
        .zip(path_type_arguments(trait_reference))
        .filter(|(parameter, _)| type_mentions_generic(output, parameter.name))
        .peekable();
    if arguments.peek().is_none()
        || !matches!(
            Boundary::classify(
                function,
                &trait_document.index,
                &trait_document.paths,
                Some(trait_generics),
            )
            .awaitable,
            Some(Awaitable::Unproven(_))
        )
    {
        // An established declaration-site relation also holds after
        // instantiation, even without the concrete types' graph edges.
        return Cow::Borrowed(function);
    }
    let mut concrete = BTreeMap::new();
    for (parameter, argument) in arguments {
        let mut argument = argument.clone();
        // A Rustdoc ID is meaningful only in its source document. Rebase
        // closed arguments by their defining paths, never by spelling or ID;
        // an open impl binder must not enter the declaration's scope either.
        let rebased = visit_future_type(&mut argument, &mut |ty| match ty {
            Type::Generic(_) => false,
            Type::ResolvedPath(path) => {
                let Some(origin) = impl_paths.get(&path.id) else {
                    return false;
                };
                let mut candidates = trait_document.paths.iter().filter(|(_, summary)| {
                    summary.path == origin.path && summary.kind == origin.kind
                });
                let Some((id, _)) = candidates.next() else {
                    return false;
                };
                if candidates.next().is_some() {
                    return false;
                }
                path.id = *id;
                true
            }
            _ => true,
        });
        if rebased {
            concrete.insert(parameter.name, argument);
        }
    }
    if concrete.is_empty() {
        return Cow::Borrowed(function);
    }
    let mut output = output.clone();
    if !visit_future_type(&mut output, &mut |ty| {
        if let Type::Generic(name) = ty
            && let Some(argument) = concrete.get(name.as_str())
        {
            *ty = argument.clone();
        }
        true
    }) {
        return Cow::Borrowed(function);
    }
    let mut instantiated = function.clone();
    instantiated.sig.output = Some(output);
    Cow::Owned(instantiated)
}

#[expect(
    clippy::too_many_lines,
    reason = "one pass must classify every concrete provided-method candidate before resolving collisions"
)]
pub(super) fn project_external_provided_trait_methods(
    projected: &mut [ProjectedDependency],
    rustdocs: &[(&RustDependency, RustdocCrate, BTreeMap<Id, String>)],
    canonical_public_paths: &[BTreeMap<String, String>],
    include_defaults: bool,
    future_probes: Option<&super::future_probes::FutureProbes<'_>>,
) {
    let traits = defining_traits(rustdocs);
    let signature_maps = rustdocs
        .iter()
        .map(|_| std::cell::OnceCell::new())
        .collect::<Vec<_>>();
    for (dependency_index, (dependency, document, _)) in rustdocs.iter().enumerate() {
        let paths = std::cell::OnceCell::new();
        let mut recovered_declines = BTreeSet::new();
        let mut additions = Vec::new();
        let ProjectedDependency {
            items, declined, ..
        } = &mut projected[dependency_index];
        let owner_items = std::cell::OnceCell::new();
        // Match the first projected item for each constructor, as the linear scan did.
        let item_paths = std::cell::OnceCell::new();
        for item in document.index.values() {
            let ItemEnum::Impl(implementation) = &item.inner else {
                continue;
            };
            let Some(trait_reference) = implementation.trait_.as_ref() else {
                continue;
            };
            let Some(trait_summary) = document.paths.get(&trait_reference.id) else {
                continue;
            };
            if trait_summary.crate_id == 0 || !include_defaults && implementation.items.is_empty() {
                continue;
            }
            let trait_path = trait_summary.path.join("::");
            let Some(Some((trait_dependency_index, trait_id))) = traits.get(&trait_path).copied()
            else {
                continue;
            };
            let method_candidates =
                traits::impl_method_sources(implementation, &document.index, include_defaults);
            if method_candidates.is_empty() {
                continue;
            }
            let (trait_dependency, trait_document, trait_public_paths) =
                &rustdocs[trait_dependency_index];
            let ItemEnum::Trait(trait_declaration) = &trait_document.index[&trait_id].inner else {
                unreachable!("trait index only contains defining traits");
            };
            let mut implementation_generics = type_parameters(&implementation.generics)
                .map(|parameter| {
                    let name = parameter.name.to_owned();
                    (name.clone(), ProjectedType::Generic(name))
                })
                .collect::<BTreeMap<_, _>>();
            if let Type::ResolvedPath(path) = &implementation.for_
                && let Some(declaration) = super::nominal_generics(document.index.get(&path.id))
            {
                let owner_slots = type_parameters(declaration).map(|parameter| parameter.name);
                for (binder, slot) in positional_binders(owner_slots, path_type_arguments(path)) {
                    if let Some(binding) = implementation_generics.get_mut(binder) {
                        *binding = ProjectedType::Generic(slot.to_owned());
                    }
                }
            }
            let paths = paths.get_or_init(|| {
                let aliases = &canonical_public_paths[dependency_index];
                super::rustdoc_support::facade_projection_paths(&document.paths, aliases)
            });
            let Ok(mut owner) = project_type(
                &implementation.for_,
                &document.index,
                paths,
                &implementation_generics,
            ) else {
                continue;
            };
            let ProjectedType::Foreign { rust_path, .. } = &owner else {
                continue;
            };
            let owner_constructor = crate::rust_ir::rust_type_constructor(rust_path)
                .unwrap_or_else(|| rust_path.clone());
            let owner_constructor = super::extern_rust_path(dependency, &owner_constructor);
            let owner_items = owner_items.get_or_init(|| {
                let mut index = HashMap::new();
                for item in &*items {
                    if let Some(constructor) =
                        crate::rust_ir::rust_type_constructor(&item.rust_path)
                    {
                        index.entry(constructor).or_insert(item);
                    }
                }
                index
            });
            let Some(owner_item) = owner_items.get(&owner_constructor) else {
                continue;
            };
            qualify_external_owner(&mut owner, &owner_constructor, &owner_item.name);
            implementation_generics.insert("Self".to_owned(), owner);
            let namespace = owner_trait_namespace(&owner_item.namespace, &owner_item.name);
            let (trait_paths, trait_signature_public_paths, future_proofs) =
                signature_maps[trait_dependency_index].get_or_init(|| {
                    let aliases = &canonical_public_paths[trait_dependency_index];
                    let paths = super::rustdoc_support::facade_projection_paths(
                        &trait_document.paths,
                        aliases,
                    );
                    let mut public_paths = trait_public_paths.clone();
                    for (id, public) in &mut public_paths {
                        if let Some(summary) = trait_document.paths.get(id)
                            && let Some(canonical) = aliases.get(&summary.path.join("::"))
                        {
                            public.clone_from(canonical);
                        }
                    }
                    let future_proofs = future_probes
                        .and_then(|proofs| proofs.document(trait_document, Some(trait_dependency)));
                    (paths, public_paths, future_proofs)
                });
            for (method_name, source) in method_candidates {
                let Some(Item {
                    inner: ItemEnum::Function(function),
                    docs,
                    ..
                }) = traits::named_member(trait_declaration, &trait_document.index, method_name)
                else {
                    if source != MethodSource::Explicit {
                        let public_trait = trait_public_paths.get(&trait_id).unwrap_or(&trait_path);
                        declined.push(DeclinedItem {
                            rust_path: format!(
                                "<{owner_constructor} as {public_trait}>::{method_name}"
                            ),
                            reason: "provided trait method declaration is unavailable".to_owned(),
                        });
                    }
                    continue;
                };
                let has_owner_collision = function.generics.params.iter().any(|parameter| {
                    implementation_generics.values().any(|value| {
                        matches!(value, ProjectedType::Generic(name) if *name == parameter.name)
                    })
                });
                let impl_scope = if has_owner_collision {
                    let mut renamed = disambiguate_static_method_owner_generics(
                        implementation,
                        function,
                        implementation_generics.clone(),
                        &document.index,
                        paths,
                    );
                    qualify_external_owner(
                        renamed.get_mut("Self").expect("owner scope has Self"),
                        &owner_constructor,
                        &owner_item.name,
                    );
                    Cow::Owned(renamed)
                } else {
                    Cow::Borrowed(&implementation_generics)
                };
                let owner = &impl_scope["Self"];
                let owner_rust_path = owner.rust_type();
                let rendered_trait =
                    render_resolved_path(trait_reference, &document.index, paths, &impl_scope);
                let trait_arguments = rendered_trait
                    .as_deref()
                    .ok()
                    .and_then(|path| path.find('<').map(|start| &path[start..]))
                    .unwrap_or_default();
                let public_trait_path = format!(
                    "{}{trait_arguments}",
                    trait_public_paths
                        .get(&trait_id)
                        .unwrap_or(&trait_path)
                        .replace('-', "_")
                );
                let is_explicit = source == MethodSource::Explicit;
                let method_rust_path =
                    format!("<{owner_rust_path} as {public_trait_path}>::{method_name}");
                if is_explicit
                    && item_paths
                        .get_or_init(|| {
                            items
                                .iter()
                                .map(|item| item.rust_path.as_str())
                                .collect::<std::collections::HashSet<_>>()
                        })
                        .contains(method_rust_path.as_str())
                {
                    continue;
                }
                let failed_item_path =
                    is_explicit.then(|| format!("{}::{method_name}", owner_item.rust_path));
                if failed_item_path.as_ref().is_some_and(|path| {
                    !declined.iter().any(|declined| declined.rust_path == *path)
                }) {
                    continue;
                }

                // The signature belongs to the trait's graph. Evaluate each
                // impl argument and associated value in its own scope before
                // binding the declaration's names; never insert impl binders
                // or where predicates into the trait method's scope.
                let mut supplied = BTreeMap::from([("Self".to_owned(), owner.clone())]);
                let trait_arguments = trait_declaration
                    .generics
                    .params
                    .iter()
                    .filter(|parameter| matches!(parameter.kind, GenericParamDefKind::Type { .. }))
                    .zip(super::callable::resolved_path_type_arguments(
                        trait_reference,
                    ));
                for (parameter, argument) in trait_arguments {
                    if let Ok(ty) = project_type(argument, &document.index, paths, &impl_scope) {
                        supplied.insert(parameter.name.clone(), ty);
                    }
                }
                for (name, type_) in associated::bindings(&implementation.items, &document.index) {
                    if let Ok(ty) = project_type(type_, &document.index, paths, &impl_scope) {
                        supplied.insert(format!("Self::{name}"), ty);
                    }
                }
                supplied.insert(
                    "__terrane_external_associated_bounds".to_owned(),
                    ProjectedType::None,
                );
                let declaration = concrete_external_default(
                    function,
                    trait_reference,
                    &trait_declaration.generics,
                    &document.paths,
                    trait_document,
                );
                let mut method = match project_function_with_generics(
                    &declaration,
                    &trait_document.index,
                    trait_paths,
                    trait_signature_public_paths,
                    Some(method_name),
                    (&supplied, Some(&trait_declaration.generics)),
                    false,
                    future_proofs.as_ref(),
                ) {
                    Ok(method) => method,
                    Err(reason) => {
                        if !is_explicit {
                            declined.push(DeclinedItem {
                                rust_path: method_rust_path,
                                reason,
                            });
                        }
                        continue;
                    }
                };
                method.native_owner = Some(owner_rust_path);
                match project_operation_owner_generics(
                    implementation,
                    &document.index,
                    paths,
                    &impl_scope,
                    true,
                ) {
                    Ok(owner_generics) => method.operation_owner_generics = owner_generics,
                    Err(reason) if has_owner_collision => {
                        if !is_explicit {
                            declined.push(DeclinedItem {
                                rust_path: method_rust_path,
                                reason,
                            });
                        }
                        continue;
                    }
                    Err(_) => {}
                }
                recovered_declines.extend(failed_item_path);
                additions.push(ProjectedTraitOperation {
                    fallback_namespace: trait_fallback_namespace(&namespace, &trait_path),
                    item: ProjectedItem {
                        namespace: namespace.clone(),
                        name: method_name.to_owned(),
                        rust_path: method_rust_path.clone(),
                        docs: Some(trait_operation_docs(&method_rust_path, docs.as_deref())),
                        kind: ProjectedKind::Function(method),
                    },
                });
            }
        }
        drop(owner_items);
        drop(item_paths);
        // Don't consume a decline before every candidate has had a chance to
        // enter collision resolution.
        declined.retain(|decline| !recovered_declines.contains(&decline.rust_path));
        merge_projected_trait_operations(items, declined, additions);
    }
}
