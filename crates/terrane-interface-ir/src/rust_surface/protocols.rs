//! Rustdoc-only protocol evidence, with explicit gaps where this interface
//! cannot carry the native operation's representation or lifetime.

use std::collections::{BTreeMap, BTreeSet};

use rustdoc_types::{
    Crate, GenericArg, GenericArgs, GenericParamDefKind, Id, ItemEnum, ItemKind, Path,
    Type as RustType,
};
use terrane_ir_interop::protocols::{
    DerefAccess, DerefCapability, DerefTrait, EndpointPromotion, EndpointResult, ReceiverMode,
    admits_weak_pointee, deref_targets, deref_trait, endpoint_promotion, is_endpoint_close,
    is_sync_weak, normalize_shared_owner_path, weak_is_thread_safe,
};

use super::{function_types, gap, member_path};
use crate::{Gap, Interface, Kind, Method, Owner, Receiver, Type};

fn mode(receiver: Receiver) -> Option<ReceiverMode> {
    match receiver {
        Receiver::Shared => Some(ReceiverMode::Shared),
        Receiver::Mutable => Some(ReceiverMode::Mutable),
        Receiver::Consuming => Some(ReceiverMode::Owned),
        Receiver::Free | Receiver::Static => None,
    }
}

pub(super) fn project_endpoint_adaptations(owner: &mut Owner, path: &str, gaps: &mut Vec<Gap>) {
    if !owner.methods.iter().any(|(name, method)| {
        is_endpoint_close(
            name,
            mode(method.function.receiver),
            method.function.params.len(),
        )
    }) {
        return;
    }
    for (name, method) in &mut owner.methods {
        let function = &mut method.function;
        let result = match &function.result {
            Some(Type::Optional(_)) => EndpointResult::Optional,
            Some(Type::Named(name)) if name == "bool" => EndpointResult::Boolean,
            _ => EndpointResult::Other,
        };
        match endpoint_promotion(
            name,
            mode(function.receiver),
            function.is_async,
            function.throws.is_some(),
            function.params.len(),
            result,
        ) {
            Some(EndpointPromotion::IterationStep) => {
                let Some(Type::Optional(item)) = function.result.take() else {
                    unreachable!("iteration promotion requires an optional result");
                };
                function.result = Some(Type::Apply("async-iteration-step".into(), vec![*item]));
            }
            Some(EndpointPromotion::SendOutcome) => gap(
                gaps,
                &member_path(path, name),
                "native async sink outcome facade is not preserved by the raw boolean signature",
            ),
            None => {}
        }
    }
}

/// An unconditional, concrete local implementation proves its exact target and
/// borrowed access. We lack native call probes, so do not infer moves through
/// the owner or fabricate an owned pointer/guard declaration.
pub(super) fn project_deref_receivers(
    doc: &Crate,
    names: &BTreeMap<Id, String>,
    interface: &mut Interface,
) {
    let mut additions = Vec::new();
    for (&id, owner_path) in names {
        let Some(ItemEnum::Struct(structure)) = doc.index.get(&id).map(|item| &item.inner) else {
            continue;
        };
        if !structure.generics.params.is_empty() {
            continue;
        }
        let implementations = || {
            structure.impls.iter().filter_map(|impl_id| {
                let ItemEnum::Impl(implementation) = &doc.index.get(impl_id)?.inner else {
                    return None;
                };
                (!implementation.is_synthetic
                    && !implementation.is_negative
                    && implementation.blanket_impl.is_none()
                    && implementation.generics.params.is_empty()
                    && implementation.generics.where_predicates.is_empty()
                    && matches!(&implementation.for_, RustType::ResolvedPath(owner) if owner.id == id && has_no_args(owner)))
                .then_some(implementation)
            })
        };
        let mut targets =
            implementations().flat_map(|implementation| deref_targets(doc, implementation));
        let Some(RustType::ResolvedPath(target)) = targets.next() else {
            continue;
        };
        if target.id == id || !has_no_args(target) || targets.next().is_some() {
            continue;
        }
        let Some(target) = names
            .get(&target.id)
            .and_then(|path| class_at(interface, path))
        else {
            continue;
        };
        if !target.generics.is_empty() {
            continue;
        }
        let mutable = implementations()
            .any(|implementation| deref_trait(doc, implementation) == Some(DerefTrait::Mutable));
        let access = DerefAccess::from_evidence(true, |capability| {
            capability == DerefCapability::Mutable && mutable
        })
        .expect("exact target was documented by the concrete impl");
        let Some(owner) = class_at(interface, owner_path) else {
            continue;
        };
        let (owner_namespace, owner_name) = split_owner(owner_path);
        for (name, method) in &target.methods {
            if !owner.methods.contains_key(name)
                && forwards(access, method)
                && !structure.impls.iter().any(|id| {
                    let Some(ItemEnum::Impl(implementation)) =
                        doc.index.get(id).map(|item| &item.inner)
                    else {
                        return false;
                    };
                    implementation.trait_.is_none()
                        && implementation.items.iter().any(|id| {
                            doc.index
                                .get(id)
                                .is_some_and(|item| item.name.as_ref() == Some(name))
                        })
                })
            {
                additions.push((owner_namespace, owner_name, name.clone(), method.clone()));
            }
        }
    }
    // Only add proven direct hops. Reading and writing separate snapshots
    // avoids propagating borrowed methods based on incidental Rustdoc ID order.
    for (namespace, owner, name, method) in additions {
        let Some(Kind::Class(owner)) = interface
            .namespaces
            .get_mut(namespace)
            .and_then(|namespace| namespace.declarations.get_mut(owner))
            .map(|decl| &mut decl.kind)
        else {
            unreachable!("forwarded methods have a projected owner");
        };
        owner.methods.insert(name, method);
    }
}

fn has_no_args(path: &Path) -> bool {
    angle(path.args.as_deref()).is_some_and(<[_]>::is_empty)
}

fn class_at<'a>(interface: &'a Interface, path: &str) -> Option<&'a Owner> {
    let (namespace, name) = split_owner(path);
    let Kind::Class(owner) = &interface
        .namespaces
        .get(namespace)?
        .declarations
        .get(name)?
        .kind
    else {
        return None;
    };
    Some(owner)
}

fn split_owner(path: &str) -> (&str, &str) {
    path[1..].rsplit_once('/').expect("qualified native owner")
}

fn forwards(access: DerefAccess, method: &Method) -> bool {
    fn mentions_self(ty: &Type) -> bool {
        match ty {
            Type::Named(name) => name == "Self",
            Type::Apply(name, args) => name == "Self" || args.iter().any(mentions_self),
            Type::Associated(base, _)
            | Type::Ref(base)
            | Type::MutRef(base)
            | Type::Optional(base)
            | Type::List(base) => mentions_self(base),
            Type::Callable(callable) => super::callable_types(callable).any(mentions_self),
        }
    }

    // The interface has no way to qualify an owner-relative Self from the
    // target declaration. Ordinary explicit class names remain unambiguous.
    mode(method.function.receiver)
        .is_some_and(|receiver| access.forward(receiver) == Some(receiver))
        && !function_types(&method.function).any(mentions_self)
}

fn external_path<'a>(doc: &'a Crate, path: &Path, kind: ItemKind) -> Option<&'a [String]> {
    let summary = doc.paths.get(&path.id)?;
    let root = doc.index.get(&doc.root)?;
    (summary.crate_id != root.crate_id && summary.kind == kind).then_some(summary.path.as_slice())
}

fn carrier(doc: &Crate, path: &Path) -> Option<String> {
    let path = external_path(doc, path, ItemKind::Struct)?;
    if !matches!(
        path.last()?.as_str(),
        "Weak" | "Arc" | "Rc" | "Box" | "MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard"
    ) {
        return None;
    }
    let mut native = path.join("::");
    normalize_shared_owner_path(&mut native);
    Some(native)
}

pub(crate) fn native_type_gap(doc: &Crate, path: &Path) -> Option<String> {
    let native = carrier(doc, path);
    if native.as_deref().is_some_and(is_sync_weak)
        || matches!(
            doc.index.get(&path.id).map(|item| &item.inner),
            Some(ItemEnum::TypeAlias(_))
        )
    {
        let dynamic = weak_pointee(doc, path)?;
        let thread_safe = weak_is_thread_safe(|path| {
            dynamic.traits.iter().any(|bound| {
                external_path(doc, &bound.trait_, ItemKind::Trait)
                    .is_some_and(|segments| segments.iter().map(String::as_str).eq(path))
            })
        });
        let capability = if thread_safe {
            "cloneable Send + Sync"
        } else {
            "cloneable"
        };
        return Some(format!(
            "native {capability} Weak allocation identity has no interface representation"
        ));
    }
    let native = native?;
    let (owner, access) = match native.as_str() {
        "std::sync::MutexGuard"
        | "std::sync::mutex::MutexGuard"
        | "std::sync::poison::mutex::MutexGuard" => ("MutexGuard", "mutable"),
        "std::sync::RwLockReadGuard"
        | "std::sync::rwlock::RwLockReadGuard"
        | "std::sync::poison::rwlock::RwLockReadGuard" => ("RwLockReadGuard", "shared-only"),
        "std::sync::RwLockWriteGuard"
        | "std::sync::rwlock::RwLockWriteGuard"
        | "std::sync::poison::rwlock::RwLockWriteGuard" => ("RwLockWriteGuard", "mutable"),
        "std::sync::Arc" | "alloc::sync::Arc" | "std::rc::Rc" | "alloc::rc::Rc"
        | "std::boxed::Box" | "alloc::boxed::Box" => {
            let (_, owner) = native.rsplit_once("::")?;
            return Some(format!(
                "native {owner} owner is distinct from its dereference target and has no projected declaration"
            ));
        }
        _ => return None,
    };
    Some(format!(
        "native {owner} guard retains its loan and release on drop; {access} dereference cannot replace the guard owner"
    ))
}

fn angle(args: Option<&GenericArgs>) -> Option<&[GenericArg]> {
    match args {
        None => Some(&[]),
        Some(GenericArgs::AngleBracketed { args, constraints }) if constraints.is_empty() => {
            Some(args)
        }
        _ => None,
    }
}

/// Follow only aliases whose type arguments are closed at the call site. The
/// gap needs the weak carrier and explicit dyn markers, not substituted types
/// for the principal trait's arguments; no alias is projected as a new type.
fn weak_pointee<'a>(doc: &'a Crate, path: &'a Path) -> Option<&'a rustdoc_types::DynTrait> {
    fn closed(ty: &RustType, binders: &[rustdoc_types::GenericParamDef]) -> bool {
        match ty {
            RustType::Generic(name) => binders.iter().any(|binder| binder.name == *name),
            RustType::Primitive(_) => true,
            RustType::ResolvedPath(path) => angle(path.args.as_deref()).is_some_and(|args| {
                args.iter()
                    .all(|arg| matches!(arg, GenericArg::Type(ty) if closed(ty, binders)))
            }),
            _ => false,
        }
    }

    let mut current = path;
    let mut type_parameters = &[][..];
    let mut seen = BTreeSet::new();
    let mut in_weak = false;
    loop {
        let args = angle(current.args.as_deref())?;
        let target = if let Some(ItemEnum::TypeAlias(alias)) =
            doc.index.get(&current.id).map(|item| &item.inner)
        {
            if !seen.insert(current.id)
                || !alias.generics.where_predicates.is_empty()
                || alias.generics.params.len() != args.len()
                || !alias.generics.params.iter().zip(args).all(|(param, arg)| {
                    matches!(param.kind, GenericParamDefKind::Type { .. })
                        && matches!(arg, GenericArg::Type(ty) if closed(ty, type_parameters))
                })
            {
                return None;
            }
            type_parameters = &alias.generics.params;
            &alias.type_
        } else {
            if in_weak || !is_sync_weak(&carrier(doc, current)?) {
                return None;
            }
            let [GenericArg::Type(ty)] = args else {
                return None;
            };
            in_weak = true;
            ty
        };
        match target {
            RustType::DynTrait(dynamic) if in_weak => {
                return admits_weak_pointee(false, false, dynamic.lifetime.as_deref())
                    .then_some(dynamic);
            }
            RustType::ResolvedPath(target) => current = target,
            _ => return None,
        }
    }
}
