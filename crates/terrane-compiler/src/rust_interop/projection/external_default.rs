//! Instantiates the return type of a provided method for future classification.
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rustdoc_types::{
    Crate as RustdocCrate, Function, GenericArg, GenericArgs, GenericBound, GenericParamDef,
    GenericParamDefKind, Generics, Path as RustdocPath, TraitBoundModifier, Type, WherePredicate,
};
use terrane_ir_interop::binders::{parameter_bounds, type_mentions_generic, type_parameters};
use terrane_ir_interop::futures::{Awaitable, Boundary};

use super::{Packages, ProjectedType};

#[derive(PartialEq, Eq)]
pub(super) enum ReferenceProvenance<'a> {
    Package(&'a str),
    Sysroot(&'a Path),
}

pub(super) fn reference_provenance<'a>(
    packages: &'a Packages<'_>,
    document: &'a RustdocCrate,
    package: &'a str,
    crate_id: u32,
) -> Option<ReferenceProvenance<'a>> {
    if crate_id == 0 {
        return Some(ReferenceProvenance::Package(package));
    }
    let external = document.external_crates.get(&crate_id)?;
    if let Some(package) = packages.artifact(external) {
        return Some(ReferenceProvenance::Package(package));
    }
    // Sysroot externs are not in Cargo metadata. Compare the actual artifact.
    (matches!(external.name.as_str(), "core" | "alloc" | "std")
        && !external.path.as_os_str().is_empty())
    .then_some(ReferenceProvenance::Sysroot(&external.path))
}

pub(super) struct DefaultMethodRebase<'doc, 'metadata> {
    pub(super) packages: &'doc Packages<'metadata>,
    pub(super) origin: (&'doc RustdocCrate, &'doc str),
    pub(super) destination: (&'doc RustdocCrate, &'doc str),
}

impl DefaultMethodRebase<'_, '_> {
    fn ty(&self, ty: &mut Type, impl_names: &BTreeMap<&str, String>) -> bool {
        let (source_document, source_package) = self.origin;
        let (target_document, target_package) = self.destination;
        visit_future_type(ty, &mut |ty| match ty {
            Type::Generic(name) => {
                let Some(renamed) = impl_names.get(name.as_str()) else {
                    return false;
                };
                name.clone_from(renamed);
                true
            }
            Type::ResolvedPath(path) => {
                let Some(origin) = source_document.paths.get(&path.id) else {
                    return false;
                };
                let Some(provenance) = reference_provenance(
                    self.packages,
                    source_document,
                    source_package,
                    origin.crate_id,
                ) else {
                    return false;
                };
                let mut candidates = target_document.paths.iter().filter(|(_, summary)| {
                    summary.path == origin.path
                        && summary.kind == origin.kind
                        && reference_provenance(
                            self.packages,
                            target_document,
                            target_package,
                            summary.crate_id,
                        )
                        .as_ref()
                            == Some(&provenance)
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
        })
    }

    fn bound(
        &self,
        bound: &GenericBound,
        impl_names: &BTreeMap<&str, String>,
    ) -> Option<GenericBound> {
        match bound {
            GenericBound::TraitBound {
                trait_,
                generic_params,
                modifier,
            } if generic_params.is_empty() => {
                let mut ty = Type::ResolvedPath(trait_.clone());
                if self.ty(&mut ty, impl_names)
                    && let Type::ResolvedPath(trait_) = ty
                {
                    Some(GenericBound::TraitBound {
                        trait_,
                        generic_params: Vec::new(),
                        modifier: *modifier,
                    })
                } else {
                    None
                }
            }
            GenericBound::Outlives(lifetime) if lifetime == "'static" => Some(bound.clone()),
            _ => None,
        }
    }

    fn extend_scope(
        &self,
        scope: &mut Generics,
        generics: &Generics,
        impl_names: &BTreeMap<&str, String>,
    ) {
        let params = type_parameters(generics).filter_map(|parameter| {
            let mut rebased = Vec::new();
            for (local, bounds) in parameter_bounds(parameter.name, parameter.bounds, generics) {
                for bound in bounds {
                    if let Some(bound) = local
                        .is_empty()
                        .then(|| self.bound(bound, impl_names))
                        .flatten()
                    {
                        rebased.push(bound);
                    } else if matches!(
                        bound,
                        GenericBound::TraitBound {
                            modifier: TraitBoundModifier::Maybe,
                            ..
                        }
                    ) {
                        // Omitting an unknown relaxation would invent implicit Sized.
                        return None;
                    }
                }
            }
            Some(GenericParamDef {
                name: impl_names[parameter.name].clone(),
                kind: GenericParamDefKind::Type {
                    bounds: rebased,
                    default: None,
                    is_synthetic: false,
                },
            })
        });
        let where_predicates = generics.where_predicates.iter().filter_map(|predicate| {
            let WherePredicate::BoundPredicate {
                type_,
                bounds,
                generic_params,
            } = predicate
            else {
                return None;
            };
            // Direct binder predicates have already been folded into params.
            if !generic_params.is_empty() || matches!(type_, Type::Generic(_)) {
                return None;
            }
            let mut type_ = type_.clone();
            if !self.ty(&mut type_, impl_names) {
                return None;
            }
            let bounds = bounds
                .iter()
                .filter_map(|bound| self.bound(bound, impl_names))
                .collect::<Vec<_>>();
            (!bounds.is_empty()).then_some(WherePredicate::BoundPredicate {
                type_,
                bounds,
                generic_params: Vec::new(),
            })
        });
        scope.params.extend(params);
        scope.where_predicates.extend(where_predicates);
    }

    pub(super) fn instantiate<'a>(
        &self,
        function: &'a Function,
        trait_reference: &RustdocPath,
        trait_generics: &Generics,
        impl_generics: &Generics,
        impl_scope: &BTreeMap<String, ProjectedType>,
        supplied: &mut BTreeMap<String, ProjectedType>,
    ) -> (Cow<'a, Function>, Option<Generics>) {
        let (trait_document, _) = self.destination;
        let Some(output @ Type::ResolvedPath(_)) = function.sig.output.as_ref() else {
            return (Cow::Borrowed(function), None);
        };
        let mut arguments = trait_type_arguments(trait_generics, trait_reference)
            .filter(|(name, _)| type_mentions_generic(output, name))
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
            return (Cow::Borrowed(function), None);
        }

        // Rustdoc's spelling can refer to an impl, trait, or method binder.
        // Give impl binders a separate identity before moving any arguments.
        let reserved = trait_generics
            .params
            .iter()
            .chain(&function.generics.params)
            .map(|parameter| parameter.name.as_str())
            .collect::<BTreeSet<_>>();
        let impl_names = type_parameters(impl_generics)
            .zip(
                (0..)
                    .map(|slot| format!("__TerraneImplFuture{slot}"))
                    .filter(|name| !reserved.contains(name.as_str())),
            )
            .map(|(parameter, name)| (parameter.name, name))
            .collect::<BTreeMap<_, _>>();
        let mut substitutions = BTreeMap::new();
        for (name, argument) in arguments {
            let mut argument = argument.clone();
            if self.ty(&mut argument, &impl_names) {
                substitutions.insert(name, argument);
            }
        }
        if substitutions.is_empty() {
            return (Cow::Borrowed(function), None);
        }
        let mut output = output.clone();
        if !visit_future_type(&mut output, &mut |ty| {
            if let Type::Generic(name) = ty
                && let Some(argument) = substitutions.get(name.as_str())
            {
                *ty = argument.clone();
            }
            true
        }) {
            return (Cow::Borrowed(function), None);
        }
        let needs_impl_scope = impl_names
            .values()
            .any(|name| type_mentions_generic(&output, name));
        let mut instantiated = function.clone();
        instantiated.sig.output = Some(output);
        let scope = needs_impl_scope.then(|| {
            let mut scope = trait_generics.clone();
            self.extend_scope(&mut scope, impl_generics, &impl_names);
            for (original, renamed) in impl_names {
                if let Some(projected) = impl_scope.get(original) {
                    supplied.insert(renamed, projected.clone());
                }
            }
            scope
        });
        (Cow::Owned(instantiated), scope)
    }
}

pub(super) fn trait_type_arguments<'a>(
    declaration: &'a Generics,
    reference: &'a RustdocPath,
) -> impl Iterator<Item = (&'a str, &'a Type)> {
    let args = match reference.args.as_deref() {
        Some(GenericArgs::AngleBracketed { args, .. }) => args.as_slice(),
        _ => &[],
    };
    // Lifetimes may be elided, but const and inferred arguments still occupy slots.
    declaration
        .params
        .iter()
        .filter(|param| !matches!(param.kind, GenericParamDefKind::Lifetime { .. }))
        .zip(
            args.iter()
                .filter(|arg| !matches!(arg, GenericArg::Lifetime(_))),
        )
        .filter_map(|(param, arg)| match (&param.kind, arg) {
            (GenericParamDefKind::Type { .. }, GenericArg::Type(ty)) => {
                Some((param.name.as_str(), ty))
            }
            _ => None,
        })
}

/// Walk the structural types used by future impl matching. Types with
/// independent binders or associated constraints stay declaration-site.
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
