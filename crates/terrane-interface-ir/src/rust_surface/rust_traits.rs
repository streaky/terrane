use std::collections::btree_map::Entry;

use rustdoc_types::{GenericArgs, GenericBound, Impl, Path, Trait};
use terrane_ir_interop::{
    associated::{SlotError, TraitEquations},
    public_bindings::{is_doc_hidden, is_documented_public},
    traits::{self, InterfaceMethod, Member, MethodSource, Supertrait},
};

use super::{
    BTreeMap, BTreeSet, Converter, Crate, Gap, Id, ItemEnum, Kind, MethodScope, Owner, Projection,
    RustType, Type, Visibility,
    documents::{Documents, ItemKey},
    gap, insert_method, item_kind, member_path, project_methods, valid_descriptor_member_name,
};
use crate::rust_types::{native_path_label, native_type_label};
use crate::terrane::function_name;

pub(super) fn project_trait(
    doc: &Crate,
    converter: &Converter<'_>,
    id: Id,
    trait_: &Trait,
    path: &str,
    gaps: &mut Vec<Gap>,
) -> Result<Owner, String> {
    report_trait_recipes(doc, converter, trait_, path, gaps);
    let mut declarations = vec![(id, trait_)];
    let mut seen = BTreeSet::from([id]);
    collect_supertraits(doc, trait_, path, gaps, &mut declarations, &mut seen)?;
    let converter = converter.with_owner(id);
    let mut owner = Owner {
        generics: converter.generics(&trait_.generics)?,
        ..Owner::default()
    };
    let mut methods = BTreeMap::new();
    for (declaring, trait_) in declarations {
        for member in traits::members(trait_, &doc.index) {
            let Some(member) = member else {
                gap(
                    gaps,
                    path,
                    "associated item is missing from the Rustdoc index",
                );
                continue;
            };
            if !matches!(member.visibility, Visibility::Default | Visibility::Public)
                || is_doc_hidden(member)
            {
                continue;
            }
            let Some(name) = valid_descriptor_member_name(member, path, gaps) else {
                continue;
            };
            match Member::of(member) {
                Member::Associated(Ok([])) => {
                    if !owner.associated.insert(name.to_owned()) {
                        return Err(format!(
                            "multiple declaring traits contribute associated type `{name}`"
                        ));
                    }
                }
                Member::Associated(Ok(_)) => {
                    return Err(format!(
                        "associated type `{name}` has unrepresentable bounds"
                    ));
                }
                Member::Associated(Err(SlotError::Generic)) => {
                    return Err(format!(
                        "generic associated type `{name}` cannot be represented"
                    ));
                }
                Member::Associated(Err(SlotError::Default)) => {
                    return Err(format!(
                        "associated type `{name}` has an unrepresentable default"
                    ));
                }
                Member::Method(_) => {
                    insert_method(&mut methods, name, member, MethodScope::Trait(declaring));
                }
                Member::Other => gap(
                    gaps,
                    &member_path(path, name),
                    format!("unsupported trait-associated Rust {}", item_kind(member)),
                ),
            }
        }
    }
    owner.methods = project_methods(&converter, methods, &[], &owner, path, gaps);
    Ok(owner)
}

fn collect_supertraits<'a>(
    doc: &'a Crate,
    trait_: &'a Trait,
    path: &str,
    gaps: &mut Vec<Gap>,
    declarations: &mut Vec<(Id, &'a Trait)>,
    seen: &mut BTreeSet<Id>,
) -> Result<(), String> {
    if trait_.is_auto || trait_.is_unsafe {
        return Err("auto and unsafe traits have no interface representation".into());
    }
    for edge in traits::supertraits(trait_, &doc.index, &doc.paths) {
        match edge? {
            Supertrait::Capability(_, summary) => gap(
                gaps,
                path,
                format!(
                    "native trait obligation `{}` is not represented",
                    summary.path.join("::")
                ),
            ),
            Supertrait::Declaration(parent, declaration) => {
                let native = &doc.paths[&parent.id].path;
                if !unapplied(parent)
                    || !declaration.generics.params.is_empty()
                    || !declaration.generics.where_predicates.is_empty()
                {
                    return Err(format!(
                        "applied or conditional supertrait `{}` has no interface representation",
                        native.join("::")
                    ));
                }
                gap(
                    gaps,
                    path,
                    format!(
                        "native supertrait edge to `{}` is not represented",
                        native.join("::")
                    ),
                );
                if seen.insert(parent.id) {
                    declarations.push((parent.id, declaration));
                    collect_supertraits(doc, declaration, path, gaps, declarations, seen)?;
                }
            }
        }
    }
    Ok(())
}

fn unapplied(path: &Path) -> bool {
    path.args.as_deref().is_none_or(|args| {
        matches!(
            args, GenericArgs::AngleBracketed { args, constraints }
                if args.is_empty() && constraints.is_empty()
        )
    })
}

pub(super) fn project_class_impl(
    doc: &Crate,
    converter: &Converter<'_>,
    (owner_id, owner): (Id, &mut Owner),
    implementation: &Impl,
    path: &str,
    gaps: &mut Vec<Gap>,
    impl_gap: Entry<'_, ItemKey, Gap>,
) {
    if owner.generics.is_empty()
        && let Some(name) = ordinary_impl_name(doc, converter, owner_id, implementation)
    {
        owner.implements.push(Type::Named(name));
    } else if let Entry::Vacant(entry) = impl_gap
        && let Some(reason) = report_concrete_trait_impl(doc, owner_id, implementation, path, gaps)
    {
        entry.insert(Gap {
            path: path.to_owned(),
            reason,
        });
    }
}

fn ordinary_impl_name(
    doc: &Crate,
    converter: &Converter<'_>,
    owner: Id,
    implementation: &Impl,
) -> Option<String> {
    // Only an unconditional impl of an unapplied interface on this concrete
    // class is a named edge. A borrowed or specialized Self is not this class.
    let RustType::ResolvedPath(target) = &implementation.for_ else {
        return None;
    };
    let trait_path = implementation.trait_.as_ref()?;
    if target.id != owner
        || !unapplied(target)
        || !unapplied(trait_path)
        || !traits::is_explicit_impl(implementation)
        || implementation.is_unsafe
        || implementation.blanket_impl.is_some()
        || !implementation.generics.params.is_empty()
        || !implementation.generics.where_predicates.is_empty()
    {
        return None;
    }
    let (trait_doc, item) = converter.external_item(trait_path.id)?;
    let ItemEnum::Trait(declaration) = &item.inner else {
        return None;
    };
    let external = !std::ptr::eq(doc, trait_doc);
    if !is_documented_public(item)
        || declaration.is_auto
        || declaration.is_unsafe
        || !declaration.generics.params.is_empty()
        || !declaration.generics.where_predicates.is_empty()
        || declaration.bounds.iter().any(|bound| {
            // The concrete Rust impl has already discharged the outlives
            // obligation. This does not project it as an interface supertrait.
            !external || !matches!(bound, GenericBound::Outlives(lifetime) if lifetime == "'static")
        })
    {
        return None;
    }

    let names = BTreeMap::new();
    let foreign_converter = external.then(|| {
        converter
            .for_document(trait_doc, &names)
            .with_owner(item.id)
    });
    for member in traits::members(declaration, &trait_doc.index) {
        let member = member?;
        let Member::Method(method) = Member::of(member) else {
            return None;
        };
        if !matches!(member.visibility, Visibility::Default | Visibility::Public)
            || is_doc_hidden(member)
            || !member.name.as_deref().is_some_and(function_name)
            || member.name.as_deref() == Some("construct")
            || InterfaceMethod::of(method) != InterfaceMethod::Required
            || foreign_converter
                .as_ref()
                .is_some_and(|converter| converter.function(method, true).is_err())
        {
            return None;
        }
    }
    if external {
        converter.imported_trait_reference(trait_path).ok()
    } else {
        converter.trait_reference(trait_path.id).ok()
    }
}

pub(super) fn finish_impl_edges(
    documents: &Documents<'_>,
    canonical: &BTreeMap<ItemKey, String>,
    projected_interfaces: &BTreeSet<ItemKey>,
    impl_gaps: &mut BTreeMap<ItemKey, Gap>,
    projection: &mut Projection,
) {
    // A local declaration can survive with some members omitted. That is
    // useful as a partial signature, but it cannot anchor these class edges.
    let interface = &projection.interface;
    let projected_kind = |path: &str| {
        let (namespace, name) = path[1..].rsplit_once('/')?;
        let module = interface.namespaces.get(namespace)?;
        Some(&module.declarations.get(name)?.kind)
    };
    let unavailable: BTreeSet<_> = canonical
        .iter()
        .filter_map(|(&(slot, id), path)| {
            let doc = documents.document(slot);
            let declaration = traits::declaration(&doc.index, id)?;
            // A pruned class can still have reported an impl before pruning.
            // Conversely, a previously named edge on that class needs a gap.
            if projected_interfaces.contains(&(slot, id)) {
                report_trait_impl_gaps(slot, doc, declaration, path, impl_gaps, |id| {
                    canonical
                        .get(&(slot, id))
                        .is_some_and(|path| matches!(projected_kind(path), Some(Kind::Class(_))))
                });
            }
            let complete = matches!(projected_kind(path), Some(Kind::Interface(owner))
                if owner.methods.len() == declaration.items.len());
            (!complete).then_some(path.as_str())
        })
        .collect();
    for (namespace, module) in &mut projection.interface.namespaces {
        for (name, declaration) in &mut module.declarations {
            let Kind::Class(owner) = &mut declaration.kind else {
                continue;
            };
            owner.implements.retain(|edge| {
                let Type::Named(trait_name) = edge else {
                    return true;
                };
                if !unavailable.contains(trait_name.as_str()) {
                    return true;
                }
                gap(
                    &mut projection.gaps,
                    &format!("/{namespace}/{name}"),
                    format!(
                        "trait implementation {trait_name} is not represented: interface was not fully projected"
                    ),
                );
                false
            });
            owner.implements.sort_unstable_by(|a, b| {
                let (Type::Named(a), Type::Named(b)) = (a, b) else {
                    unreachable!("only named implementations are projected")
                };
                a.cmp(b)
            });
            owner.implements.dedup();
        }
    }
}

fn report_concrete_trait_impl(
    doc: &Crate,
    owner_id: Id,
    implementation: &Impl,
    path: &str,
    gaps: &mut Vec<Gap>,
) -> Option<String> {
    if !traits::is_explicit_impl(implementation)
        || !traits::has_nominal_self(implementation, &doc.index)
    {
        return None;
    }
    let trait_ = implementation.trait_.as_ref()?;
    let identity = traits::implementation_trait(trait_, &doc.paths)?;
    if doc
        .index
        .get(&trait_.id)
        .is_some_and(|item| !is_documented_public(item))
    {
        return None;
    }
    let mut reason = if unapplied(trait_) {
        format!("trait implementation {} is not represented", trait_.path)
    } else {
        format!(
            "trait implementation {} is not represented",
            impl_path_label(doc, trait_)
        )
    };
    if !matches!(&implementation.for_, RustType::ResolvedPath(owner) if owner.id == owner_id && unapplied(owner))
    {
        use std::fmt::Write as _;
        write!(
            reason,
            " on owner `{}`",
            impl_owner_label(doc, &implementation.for_)
        )
        .expect("writing cannot fail");
    }
    if let Some(equations) =
        TraitEquations::of(implementation).filter(TraitEquations::requires_native_selection)
    {
        let name = native_path_label(doc, trait_);
        let owner = native_type_label(doc, equations.written_owner());
        gap(
            gaps,
            path,
            format!(
                "conditional trait implementation `{name}` for `{owner}` requires native selection"
            ),
        );
    }
    let Some(declaration) = traits::declaration(&doc.index, trait_.id) else {
        return Some(reason);
    };
    for (name, source) in traits::impl_method_sources(implementation, &doc.index, true) {
        if !traits::named_member(declaration, &doc.index, name).is_some_and(|item| {
            matches!(Member::of(item), Member::Method(function) if InterfaceMethod::of(function).is_provided())
        }) {
            continue;
        }
        let selection = match source {
            MethodSource::Default => "default",
            MethodSource::Explicit => "override",
        };
        gap(
            gaps,
            path,
            format!(
                "selected {selection} of `{}::{name}` is not represented",
                identity.path.join("::")
            ),
        );
    }
    Some(reason)
}

fn report_trait_impl_gaps(
    slot: usize,
    doc: &Crate,
    trait_: &Trait,
    path: &str,
    impl_gaps: &mut BTreeMap<ItemKey, Gap>,
    class_published: impl Fn(Id) -> bool,
) {
    let local_crate = doc.index[&doc.root].crate_id;
    for id in &trait_.implementations {
        let Some(item) = doc
            .index
            .get(id)
            .filter(|item| item.crate_id == local_crate)
        else {
            continue;
        };
        let ItemEnum::Impl(implementation) = &item.inner else {
            continue;
        };
        if !traits::is_explicit_impl(implementation) || implementation.blanket_impl.is_some() {
            continue;
        }
        let owner_kind = if let RustType::ResolvedPath(owner) = &implementation.for_ {
            if doc
                .paths
                .get(&owner.id)
                .is_some_and(|summary| summary.crate_id != local_crate)
            {
                "foreign owner"
            } else if class_published(owner.id)
                && doc.index.get(&owner.id).is_some_and(
                    |item| matches!(&item.inner, ItemEnum::Struct(owner) if owner.impls.contains(id)),
                )
            {
                // Published classes already handle their own recorded impls.
                continue;
            } else {
                "owner"
            }
        } else {
            "owner"
        };
        let Entry::Vacant(entry) = impl_gaps.entry((slot, *id)) else {
            continue;
        };
        let owner = impl_owner_label(doc, &implementation.for_);
        let reason = match implementation
            .trait_
            .as_ref()
            .filter(|path| !unapplied(path))
        {
            Some(trait_) => format!(
                "trait implementation of `{}` on {owner_kind} `{owner}` is not represented",
                impl_path_label(doc, trait_)
            ),
            None => format!("trait implementation on {owner_kind} `{owner}` is not represented"),
        };
        entry.insert(Gap {
            path: path.to_owned(),
            reason,
        });
    }
}

// Use the defining path and all applied arguments so distinct native impls
// cannot collapse into one diagnostic.
fn impl_path_label(doc: &Crate, path: &Path) -> String {
    use rustdoc_types::GenericArg;
    use std::fmt::Write as _;

    let mut name = doc
        .paths
        .get(&path.id)
        .map_or_else(|| path.path.clone(), |summary| summary.path.join("::"));
    match path.args.as_deref() {
        None => {}
        Some(GenericArgs::AngleBracketed { args, constraints }) if constraints.is_empty() => {
            if !args.is_empty() {
                let args = args
                    .iter()
                    .map(|arg| match arg {
                        GenericArg::Type(ty) => impl_owner_label(doc, ty),
                        GenericArg::Lifetime(lifetime) => lifetime.clone(),
                        GenericArg::Const(constant) => {
                            constant.value.as_ref().unwrap_or(&constant.expr).clone()
                        }
                        GenericArg::Infer => "_".to_owned(),
                    })
                    .collect::<Vec<_>>();
                name.push('<');
                name.push_str(&args.join(", "));
                name.push('>');
            }
        }
        Some(args) => {
            write!(name, "<{args:?}>").expect("writing cannot fail");
        }
    }
    name
}

fn impl_owner_label(doc: &Crate, ty: &RustType) -> String {
    let nested = |ty| impl_owner_label(doc, ty);
    match ty {
        RustType::Generic(name) | RustType::Primitive(name) => name.clone(),
        RustType::ResolvedPath(path) => impl_path_label(doc, path),
        RustType::BorrowedRef {
            lifetime,
            is_mutable,
            type_,
        } => {
            let lifetime = lifetime.as_deref().unwrap_or("");
            let separator = if lifetime.is_empty() { "" } else { " " };
            let mutability = if *is_mutable { "mut " } else { "" };
            format!("&{lifetime}{separator}{mutability}{}", nested(type_))
        }
        RustType::Tuple(items) => {
            let suffix = if items.len() == 1 { "," } else { "" };
            format!(
                "({}{suffix})",
                items.iter().map(nested).collect::<Vec<_>>().join(", ")
            )
        }
        RustType::Slice(item) => format!("[{}]", nested(item)),
        RustType::Array { type_, len } => format!("[{}; {len}]", nested(type_)),
        RustType::RawPointer { is_mutable, type_ } => {
            let mutability = if *is_mutable { "mut" } else { "const" };
            format!("*{mutability} {}", nested(type_))
        }
        _ => format!("{ty:?}"),
    }
}

fn report_trait_recipes(
    doc: &Crate,
    converter: &Converter<'_>,
    trait_: &Trait,
    path: &str,
    gaps: &mut Vec<Gap>,
) {
    for implementation in
        trait_
            .implementations
            .iter()
            .filter_map(|id| match &doc.index.get(id)?.inner {
                ItemEnum::Impl(implementation) => Some(implementation),
                _ => None,
            })
    {
        if let Some(reason) = converter.callable_blanket_gap(implementation, trait_) {
            gap(gaps, path, reason);
        }
        let Some(equations) = TraitEquations::of(implementation) else {
            continue;
        };
        let mut bindings = equations.bindings(&doc.index).peekable();
        if bindings.peek().is_none() {
            continue;
        }
        let owner = native_type_label(doc, equations.written_owner());
        let condition = if equations.requires_native_selection() {
            " (requires native selection)"
        } else {
            ""
        };
        for (name, ty) in bindings {
            let rhs = native_type_label(doc, ty);
            gap(
                gaps,
                &member_path(path, name),
                format!(
                    "associated type equation `{owner}::{name} = {rhs}`{condition} is not represented"
                ),
            );
        }
    }
}
