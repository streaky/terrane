//! Match an impl in its own binder scope and accept predicates only when the
//! Rustdoc signature or an unconditional native implementation proves them.

use rustdoc_types::{
    GenericArg, GenericArgs, GenericBound, GenericParamDefKind, Generics, Id, Impl, ItemEnum,
    ItemKind, Path, TraitBoundModifier, Type, WherePredicate,
};

use super::{Index, Paths, segments_are};
use crate::binders::{parameter_bounds, type_parameters};

#[derive(Clone, Default)]
pub(super) struct Bindings<'a> {
    pub(super) types: Vec<(&'a str, &'a Type)>,
    lifetimes: Vec<(&'a str, &'a str)>,
}

struct Match<'a, 'b> {
    impl_generics: &'a Generics,
    bindings: &'b mut Bindings<'a>,
    bind: bool,
}

impl<'a> Match<'a, '_> {
    fn ty(&mut self, pattern: &'a Type, actual: &'a Type) -> bool {
        match (pattern, actual) {
            (Type::Generic(name), _)
                if self.impl_generics.params.iter().any(|parameter| {
                    parameter.name == *name
                        && matches!(parameter.kind, GenericParamDefKind::Type { .. })
                }) =>
            {
                if let Some((_, previous)) = self.bindings.types.iter().find(|(n, _)| *n == name) {
                    // Both terms are already in the caller's scope.
                    return same_type(previous, actual);
                }
                if !self.bind {
                    return false;
                }
                self.bindings.types.push((name, actual));
                true
            }
            (Type::ResolvedPath(pattern), Type::ResolvedPath(actual)) => self.path(pattern, actual),
            (Type::Tuple(pattern), Type::Tuple(actual)) => {
                pattern.len() == actual.len()
                    && pattern.iter().zip(actual).all(|(p, a)| self.ty(p, a))
            }
            (Type::Slice(pattern), Type::Slice(actual)) => self.ty(pattern, actual),
            (
                Type::BorrowedRef {
                    lifetime: pl,
                    is_mutable: pm,
                    type_: p,
                },
                Type::BorrowedRef {
                    lifetime: al,
                    is_mutable: am,
                    type_: a,
                },
            ) => pm == am && self.lifetime(pl.as_deref(), al.as_deref()) && self.ty(p, a),
            (
                Type::RawPointer {
                    is_mutable: pm,
                    type_: p,
                },
                Type::RawPointer {
                    is_mutable: am,
                    type_: a,
                },
            ) => pm == am && self.ty(p, a),
            (Type::Generic(p), Type::Generic(a)) | (Type::Primitive(p), Type::Primitive(a)) => {
                p == a
            }
            // Do not assume equality of unnormalized associated types, const
            // expressions, or types with their own binder scopes.
            _ => false,
        }
    }

    fn path(&mut self, pattern: &'a Path, actual: &'a Path) -> bool {
        if pattern.id != actual.id {
            return false;
        }
        let Some((pattern, pc)) = angle_args(pattern) else {
            return false;
        };
        let Some((actual, ac)) = angle_args(actual) else {
            return false;
        };
        pc.is_empty()
            && ac.is_empty()
            && pattern.len() == actual.len()
            && pattern.iter().zip(actual).all(|(p, a)| match (p, a) {
                (GenericArg::Type(p), GenericArg::Type(a)) => self.ty(p, a),
                (GenericArg::Lifetime(p), GenericArg::Lifetime(a)) => {
                    self.lifetime(Some(p), Some(a))
                }
                (GenericArg::Const(p), GenericArg::Const(a)) => p
                    .value
                    .as_ref()
                    .zip(a.value.as_ref())
                    .is_some_and(|(p, a)| p == a),
                _ => false,
            })
    }

    fn lifetime(&mut self, pattern: Option<&'a str>, actual: Option<&'a str>) -> bool {
        let Some(pattern) = pattern.filter(|name| *name != "'_") else {
            // An anonymous lifetime in an impl head is an independent binder.
            return self.bind || actual == pattern;
        };
        if self.impl_generics.params.iter().any(|parameter| {
            parameter.name == pattern
                && matches!(parameter.kind, GenericParamDefKind::Lifetime { .. })
        }) {
            let actual = actual.unwrap_or("'_");
            if let Some((_, previous)) = self.bindings.lifetimes.iter().find(|(n, _)| *n == pattern)
            {
                return actual != "'_" && *previous == actual;
            }
            if !self.bind {
                return false;
            }
            self.bindings.lifetimes.push((pattern, actual));
            true
        } else {
            Some(pattern) == actual
        }
    }
}

fn angle_args(path: &Path) -> Option<(&[GenericArg], &[rustdoc_types::AssocItemConstraint])> {
    match path.args.as_deref() {
        Some(GenericArgs::AngleBracketed { args, constraints }) => Some((args, constraints)),
        None => Some((&[], &[])),
        _ => None,
    }
}

fn same_type(pattern: &Type, actual: &Type) -> bool {
    Match {
        impl_generics: &Generics {
            params: Vec::new(),
            where_predicates: Vec::new(),
        },
        bindings: &mut Bindings::default(),
        bind: false,
    }
    .ty(pattern, actual)
}

fn head<'a>(implementation: &'a Impl, actual: &'a Path) -> Option<Bindings<'a>> {
    let Type::ResolvedPath(pattern) = &implementation.for_ else {
        return None;
    };
    let mut bindings = Bindings::default();
    Match {
        impl_generics: &implementation.generics,
        bindings: &mut bindings,
        bind: true,
    }
    .path(pattern, actual)
    .then_some(bindings)
}

pub(super) fn applicable<'a>(
    implementation: &'a Impl,
    actual: &'a Path,
    scopes: [Option<&'a Generics>; 2],
    index: &'a Index,
    paths: &Paths,
) -> Option<Bindings<'a>> {
    let mut bindings = head(implementation, actual)?;
    let generics = &implementation.generics;
    let mut proof = Proof {
        matched: Match {
            impl_generics: generics,
            bindings: &mut bindings,
            bind: false,
        },
        scopes,
        index,
        paths,
    };
    let inline = type_parameters(generics)
        .all(|parameter| proof.binder_bounds(parameter.name, parameter.bounds));
    let predicates = inline
        && generics
            .where_predicates
            .iter()
            .all(|predicate| proof.predicate(predicate));
    let lifetimes = generics.params.iter().all(|parameter| {
        !matches!(&parameter.kind, GenericParamDefKind::Lifetime { outlives } if !outlives.is_empty())
    });
    (predicates && lifetimes).then_some(bindings)
}

struct Proof<'a, 'b, 'p> {
    matched: Match<'a, 'b>,
    scopes: [Option<&'a Generics>; 2],
    index: &'a Index,
    paths: &'p Paths,
}

impl<'a> Proof<'a, '_, '_> {
    fn binder_bounds(&mut self, name: &str, bounds: &'a [GenericBound]) -> bool {
        bounds.iter().all(|bound| {
            is_relaxed(bound)
                || self
                    .substitution(name)
                    .is_some_and(|argument| self.proves(argument, bound))
        })
    }

    fn substitution(&self, name: &str) -> Option<&'a Type> {
        self.matched
            .bindings
            .types
            .iter()
            .find_map(|(slot, value)| (*slot == name).then_some(*value))
    }

    fn predicate(&mut self, predicate: &'a WherePredicate) -> bool {
        let WherePredicate::BoundPredicate {
            type_,
            bounds,
            generic_params,
        } = predicate
        else {
            return false;
        };
        if !generic_params.is_empty() {
            return false;
        }
        if let Type::Generic(name) = type_ {
            return self.binder_bounds(name, bounds);
        }
        bounds.iter().all(|bound| {
            is_relaxed(bound)
                || self.scopes.into_iter().flatten().any(|scope| {
                    scope.where_predicates.iter().any(|predicate| {
                        let WherePredicate::BoundPredicate {
                            type_: actual,
                            bounds,
                            generic_params,
                        } = predicate
                        else {
                            return false;
                        };
                        generic_params.is_empty()
                            && self.matched.ty(type_, actual)
                            && bounds.iter().any(|known| self.implies(bound, known))
                    })
                })
        })
    }

    fn proves(&mut self, actual: &'a Type, bound: &'a GenericBound) -> bool {
        // Method parameters shadow enclosing impl parameters of the same name.
        if let Type::Generic(name) = actual
            && let Some((parameter, scope)) = self.scopes.into_iter().flatten().find_map(|scope| {
                type_parameters(scope)
                    .find(|p| p.name == name)
                    .map(|parameter| (parameter, scope))
            })
        {
            return parameter_bounds(name, parameter.bounds, scope).any(|(local, bounds)| {
                local.is_empty() && bounds.iter().any(|known| self.implies(bound, known))
            });
        }
        let GenericBound::TraitBound {
            trait_,
            generic_params,
            modifier: TraitBoundModifier::None,
        } = bound
        else {
            return false;
        };
        if !generic_params.is_empty() || !matches!(angle_args(trait_), Some(([], []))) {
            return false;
        }
        self.concrete_trait(actual, trait_.id)
    }

    fn implies(&mut self, required: &'a GenericBound, known: &'a GenericBound) -> bool {
        match (required, known) {
            (
                GenericBound::TraitBound {
                    trait_: required,
                    generic_params: rp,
                    modifier: TraitBoundModifier::None,
                },
                GenericBound::TraitBound {
                    trait_: known,
                    generic_params: kp,
                    modifier: TraitBoundModifier::None,
                },
            ) => rp.is_empty() && kp.is_empty() && self.matched.path(required, known),
            (GenericBound::Outlives(required), GenericBound::Outlives(known)) => {
                self.matched.lifetime(Some(required), Some(known))
            }
            _ => false,
        }
    }

    fn concrete_trait(&self, actual: &'a Type, trait_id: Id) -> bool {
        let local_impls = match self.index.get(&trait_id).map(|item| &item.inner) {
            Some(ItemEnum::Trait(trait_)) => trait_.implementations.as_slice(),
            _ => &[],
        };
        let nominal_impls = if let Type::ResolvedPath(path) = actual {
            match self.index.get(&path.id).map(|item| &item.inner) {
                Some(ItemEnum::Struct(owner)) => owner.impls.as_slice(),
                Some(ItemEnum::Enum(owner)) => owner.impls.as_slice(),
                Some(ItemEnum::Union(owner)) => owner.impls.as_slice(),
                _ => &[],
            }
        } else {
            &[]
        };
        if local_impls.iter().chain(nominal_impls).any(|id| {
            let Some(ItemEnum::Impl(implementation)) = self.index.get(id).map(|item| &item.inner)
            else {
                return false;
            };
            !implementation.is_negative
                && implementation.blanket_impl.is_none()
                && implementation.trait_.as_ref().is_some_and(|trait_| {
                    trait_.id == trait_id && matches!(angle_args(trait_), Some(([], [])))
                })
                && implementation.generics.where_predicates.is_empty()
                && implementation
                    .generics
                    .params
                    .iter()
                    .all(|parameter| match &parameter.kind {
                        GenericParamDefKind::Type { bounds, .. } => bounds.iter().all(is_relaxed),
                        GenericParamDefKind::Lifetime { outlives } => outlives.is_empty(),
                        GenericParamDefKind::Const { .. } => false,
                    })
                && match actual {
                    Type::ResolvedPath(path) => head(implementation, path).is_some(),
                    _ => same_type(&implementation.for_, actual),
                }
        }) {
            return true;
        }
        // Rustdoc does not index the sysroot's primitive impls in a dependent
        // crate. These built-in scalar Copy/Clone implementations are unconditional.
        matches!(actual, Type::Primitive(name) if matches!(name.as_str(),
            "bool" | "char" | "u8" | "u16" | "u32" | "u64" | "u128" | "usize" |
            "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "f32" | "f64"))
            && self.paths.get(&trait_id).is_some_and(|summary| {
                summary.kind == ItemKind::Trait
                    && (segments_are(summary, &["core", "marker", "Copy"])
                        || segments_are(summary, &["core", "clone", "Clone"]))
            })
    }
}

fn is_relaxed(bound: &GenericBound) -> bool {
    matches!(
        bound,
        GenericBound::TraitBound {
            modifier: TraitBoundModifier::Maybe,
            ..
        }
    )
}
