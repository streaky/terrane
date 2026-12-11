//! Native declaration predicates, before compiler or interface type conversion.

use std::collections::HashMap;
use std::hash::BuildHasher;

use rustdoc_types::{
    FunctionSignature, GenericArg, GenericArgs, GenericBound, GenericParamDef, GenericParamDefKind,
    Generics, Id, ItemKind, ItemSummary, Path, TraitBoundModifier, Type, WherePredicate,
};

use crate::binders::{TypeParameter, parameter_bounds, parameter_predicate, type_mentions_generic};

struct TraitPredicate<'a> {
    path: &'a Path,
    local: &'a [GenericParamDef],
    modifier: &'a TraitBoundModifier,
}

impl<'a> TraitPredicate<'a> {
    fn of(bound: &'a GenericBound) -> Option<Self> {
        let GenericBound::TraitBound {
            trait_,
            generic_params,
            modifier,
        } = bound
        else {
            return None;
        };
        Some(Self {
            path: trait_,
            local: generic_params,
            modifier,
        })
    }
}

#[must_use]
pub fn trait_bound(bound: &GenericBound) -> Option<(&Path, &[GenericParamDef])> {
    TraitPredicate::of(bound).map(|predicate| (predicate.path, predicate.local))
}

/// A source interface adapter needs one principal. Only the canonical Rustdoc
/// Send and Sync identities may be skipped here, never a same-spelled local trait.
/// Resolving and validating the selected trait's members is the caller's job.
///
/// # Errors
/// Returns an error for higher-ranked bounds or if there is not exactly one
/// principal trait.
pub fn interface_principal<'a, S: BuildHasher>(
    bounds: &'a [GenericBound],
    paths: &HashMap<Id, ItemSummary, S>,
) -> Result<&'a Path, &'static str> {
    let mut principal = None;
    let mut multiple = false;
    for (trait_, local) in bounds.iter().filter_map(trait_bound) {
        if !local.is_empty() {
            return Err("higher-ranked interface bound is not projectable");
        }
        if paths.get(&trait_.id).is_some_and(|summary| {
            matches!(summary.path.as_slice(), [root, module, name]
                if root == "core" && module == "marker" && matches!(name.as_str(), "Send" | "Sync"))
        }) {
            continue;
        }
        multiple |= principal.replace(trait_).is_some();
    }
    principal
        .filter(|_| !multiple)
        .ok_or("generic input requires one projectable interface bound")
}

/// Direct argument-position `impl Trait` may be owned or behind one borrow.
#[must_use]
pub fn anonymous_argument(ty: &Type) -> Option<&[GenericBound]> {
    let target = match ty {
        Type::BorrowedRef { type_, .. } => type_.as_ref(),
        _ => ty,
    };
    match target {
        Type::ImplTrait(bounds) => Some(bounds),
        _ => None,
    }
}

/// Only `AsRef<str>` and `AsRef<std::path::Path>` have a structural text
/// adapter. Conversion obligations such as `Into<T>` keep their exact native
/// binder. Unlike interface-principal selection, this adapter historically
/// accepts Rustdoc's path spelling when it has no canonical summary.
#[must_use]
pub fn structural_text_argument<S: BuildHasher>(
    bounds: &[GenericBound],
    paths: &HashMap<Id, ItemSummary, S>,
) -> bool {
    let path_is = |path: &Path, expected: &str| {
        paths.get(&path.id).map_or_else(
            || path.path == expected,
            |summary| {
                summary
                    .path
                    .iter()
                    .map(String::as_str)
                    .eq(expected.split("::"))
            },
        )
    };
    let mut candidates = bounds.iter().filter_map(|bound| {
        let (trait_, local) = trait_bound(bound)?;
        (local.is_empty()
            && !path_is(trait_, "core::marker::Send")
            && !path_is(trait_, "core::marker::Sync"))
        .then_some(trait_)
    });
    let Some(trait_) = candidates.next() else {
        return false;
    };
    if candidates.next().is_some()
        || !(path_is(trait_, "core::convert::AsRef") || path_is(trait_, "std::convert::AsRef"))
    {
        return false;
    }
    let Some(GenericArgs::AngleBracketed { args, constraints }) = trait_.args.as_deref() else {
        return false;
    };
    if !constraints.is_empty() {
        return false;
    }
    match args.as_slice() {
        [GenericArg::Type(Type::Primitive(name))] => name == "str",
        [GenericArg::Type(Type::ResolvedPath(path))] => path_is(path, "std::path::Path"),
        _ => false,
    }
}

/// The native result may contain the selected type inside another application.
/// Any occurrence in an input (including an input's elements) prevents
/// destination-only selection, as does an anonymous type parameter.
#[must_use]
pub fn destination_selected(parameter: &GenericParamDef, signature: &FunctionSignature) -> bool {
    TypeParameter::from_parameter(parameter).is_some_and(|ty| !ty.is_synthetic)
        && signature
            .output
            .as_ref()
            .is_some_and(|output| type_mentions_generic(output, &parameter.name))
        && !signature
            .inputs
            .iter()
            .any(|(_, ty)| type_mentions_generic(ty, &parameter.name))
}

/// Preserve native predicate syntax. The caller resolves the path with the
/// correct substitutions; this layer combines predicate- and bound-local
/// quantifiers with the compiler's chosen declaration scope.
///
/// # Errors
/// Returns an error for a precise-capturing bound or if `render_path` fails.
pub fn render_native_bound(
    bound: &GenericBound,
    outer: &[GenericParamDef],
    local: &[GenericParamDef],
    render_path: impl FnOnce(&Path) -> Result<String, String>,
) -> Result<String, String> {
    match bound {
        GenericBound::TraitBound {
            trait_,
            generic_params,
            modifier,
        } => {
            let mut quantified = outer
                .iter()
                .chain(local)
                .chain(generic_params)
                .filter_map(|parameter| {
                    matches!(parameter.kind, GenericParamDefKind::Lifetime { .. })
                        .then_some(parameter.name.as_str())
                })
                .collect::<Vec<_>>();
            quantified.sort_unstable();
            quantified.dedup();
            let trait_ = render_path(trait_)?;
            let modifier = match modifier {
                TraitBoundModifier::None => "",
                TraitBoundModifier::Maybe => "?",
                TraitBoundModifier::MaybeConst => "~const ",
            };
            if quantified.is_empty() && modifier.is_empty() {
                Ok(trait_)
            } else if quantified.is_empty() {
                Ok(format!("{modifier}{trait_}"))
            } else {
                Ok(format!("for<{}> {modifier}{trait_}", quantified.join(", ")))
            }
        }
        GenericBound::Outlives(lifetime) => Ok(lifetime.clone()),
        GenericBound::Use(_) => {
            Err("precise-capturing generic bound has no stable projection".to_owned())
        }
    }
}

/// Render the parameter's inline and `where` bounds in its declaration scope.
///
/// # Errors
/// Returns an error for a precise-capturing bound or if `render_path` fails.
pub fn render_parameter_bounds(
    parameter: &GenericParamDef,
    declaration: &Generics,
    outer: &[GenericParamDef],
    mut render_path: impl FnMut(&Path) -> Result<String, String>,
) -> Result<Vec<String>, String> {
    let inline = TypeParameter::from_parameter(parameter).map_or(&[][..], |ty| ty.bounds);
    let mut rendered = Vec::new();
    for (local, bounds) in parameter_bounds(&parameter.name, inline, declaration) {
        for bound in bounds {
            rendered.push(render_native_bound(bound, outer, local, &mut render_path)?);
        }
    }
    rendered.sort();
    rendered.dedup();
    Ok(rendered)
}

/// Keep a member's predicates on Self separate from the bounds of type
/// parameters appearing in the predicate's trait arguments.
pub fn receiver_predicates(
    generics: &Generics,
) -> impl Iterator<Item = (&[GenericParamDef], &GenericBound)> {
    parameter_bounds("Self", &[], generics)
        .flat_map(|(local, bounds)| bounds.iter().map(move |bound| (local, bound)))
}

/// Flat interface bounds must not erase modifiers or local quantifiers.
///
/// # Errors
/// Returns an error unless this is an unmodified trait bound without local binders.
pub fn plain_interface_bound(bound: &GenericBound) -> Result<&Path, &'static str> {
    let predicate = TraitPredicate::of(bound)
        .filter(|predicate| matches!(predicate.modifier, TraitBoundModifier::None))
        .ok_or("nonplain Rust trait bound cannot be represented")?;
    if !predicate.local.is_empty() {
        return Err("higher-ranked Rust trait bound cannot be represented");
    }
    Ok(predicate.path)
}

/// Do not flatten qualifiers on the entire `where` predicate either.
///
/// # Errors
/// Returns an error unless this predicate bounds a type parameter without
/// introducing local binders.
pub fn plain_interface_predicate(
    predicate: &WherePredicate,
) -> Result<(&str, &[GenericBound]), &'static str> {
    match parameter_predicate(predicate) {
        Some((name, bounds, [])) => Ok((name, bounds)),
        Some(_) => Err("higher-ranked Rust where predicate cannot be represented"),
        None => Err("unrepresentable Rust where predicate"),
    }
}

/// Sized is the only implicit obligation of the standalone interface binder.
#[must_use]
pub fn implicit_sized(path: &Path, canonical: Option<&ItemSummary>) -> bool {
    path.args.is_none()
        && canonical.is_some_and(|summary| {
            summary.kind == ItemKind::Trait
                && matches!(summary.path.as_slice(), [root, module, name]
                    if matches!(root.as_str(), "core" | "std") && module == "marker" && name == "Sized")
        })
}
