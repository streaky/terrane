use rustdoc_types::{GenericArgs, Impl, Trait};
use terrane_ir_interop::{
    associated::{SlotError, TraitEquations},
    traits::{self, InterfaceMethod, Member, MethodSource, Supertrait},
};

use super::{
    BTreeMap, BTreeSet, Converter, Crate, Gap, Id, ItemEnum, MethodScope, Owner, Visibility, gap,
    insert_method, is_hidden, item_kind, member_path, project_methods, public, valid_member_name,
};
use crate::rust_types::{native_path_label, native_type_label};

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
                || is_hidden(member)
            {
                continue;
            }
            let Some(name) = valid_member_name(member, path, gaps) else {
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
    report_trait_impl_gaps(doc, trait_, path, gaps);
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
                let applied = parent.args.as_deref().is_some_and(|args| {
                    !matches!(
                        args, GenericArgs::AngleBracketed { args, constraints }
                            if args.is_empty() && constraints.is_empty()
                    )
                });
                if applied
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

pub(super) fn report_concrete_trait_impl(
    doc: &Crate,
    implementation: &Impl,
    path: &str,
    gaps: &mut Vec<Gap>,
) {
    if !traits::is_explicit_impl(implementation)
        || !traits::has_nominal_self(implementation, &doc.index)
    {
        return;
    }
    let Some(trait_) = &implementation.trait_ else {
        return;
    };
    let Some(identity) = traits::implementation_trait(trait_, &doc.paths) else {
        return;
    };
    if doc.index.get(&trait_.id).is_some_and(|item| !public(item)) {
        return;
    }
    gap(
        gaps,
        path,
        format!("trait implementation {} is not represented", trait_.path),
    );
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
        return;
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
}

fn report_trait_impl_gaps(doc: &Crate, trait_: &Trait, path: &str, gaps: &mut Vec<Gap>) {
    let local_crate = doc.index[&doc.root].crate_id;
    for id in &trait_.implementations {
        let Some(item) = doc.index.get(id) else {
            continue;
        };
        if let Some((_, owner)) =
            traits::local_trait_for_foreign_owner(item, &doc.paths, local_crate)
        {
            gap(
                gaps,
                path,
                format!(
                    "trait implementation on foreign owner `{}` is not represented",
                    owner.path.join("::")
                ),
            );
        }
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
