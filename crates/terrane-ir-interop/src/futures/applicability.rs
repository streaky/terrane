//! Match impl heads and prove obligations from the available Rustdoc evidence.
//! An unsupported comparison or missing proof is not evidence of a mismatch.

use rustdoc_types::{
    GenericArg, GenericArgs, GenericBound, GenericParamDefKind, Generics, Id, Impl, ItemEnum,
    ItemKind, Path, StructKind, TraitBoundModifier, Type, WherePredicate,
};

use super::{Index, Paths, segments_are};
use crate::binders::{parameter_bounds, type_parameters};
use crate::bounds::implicit_sized;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Evidence {
    Yes,
    No,
    Unknown,
}

impl Evidence {
    fn and(self, next: impl FnOnce() -> Self) -> Self {
        match self {
            Self::No => Self::No,
            Self::Yes => next(),
            Self::Unknown => match next() {
                Self::No => Self::No,
                _ => Self::Unknown,
            },
        }
    }
}

pub(super) enum Applicability<'a> {
    Proven(Bindings<'a>),
    Inapplicable,
    Unknown(Option<Bindings<'a>>),
}

fn all<T>(items: impl IntoIterator<Item = T>, mut prove: impl FnMut(T) -> Evidence) -> Evidence {
    let mut evidence = Yes;
    for item in items {
        match prove(item) {
            No => return No,
            Unknown => evidence = Unknown,
            Yes => {}
        }
    }
    evidence
}

use Evidence::{No, Unknown, Yes};

#[derive(Clone, Default)]
pub(super) struct Bindings<'a> {
    pub(super) types: Vec<(&'a str, &'a Type)>,
    lifetimes: Vec<(&'a str, &'a str)>,
}

struct Match<'a, 'b> {
    impl_generics: &'a Generics,
    bindings: &'b mut Bindings<'a>,
    bind: bool,
    index: &'a Index,
    paths: &'b Paths,
}

// An alias RHS is in the alias declaration's scope, while each supplied
// argument is in the enclosing application scope. Keep both borrowed.
#[derive(Clone, Copy)]
struct Term<'a, 's> {
    ty: &'a Type,
    scope: Option<&'s ApplicationScope<'a, 's>>,
}

impl<'a> Term<'a, '_> {
    fn child(self, ty: &'a Type) -> Self {
        Self { ty, ..self }
    }
}

impl<'a> Match<'a, '_> {
    fn ty(&mut self, pattern: &'a Type, actual: &'a Type) -> Evidence {
        self.terms(
            Term {
                ty: pattern,
                scope: None,
            },
            Term {
                ty: actual,
                scope: None,
            },
            32,
        )
    }

    fn match_parameter(&mut self, name: &'a str, actual: Term<'a, '_>) -> Evidence {
        // A binding used for proof and output must be in the caller's scope.
        if actual.scope.is_some() {
            return Unknown;
        }
        if let Some((_, previous)) = self.bindings.types.iter().find(|(n, _)| *n == name) {
            return same_type(previous, actual.ty, self.index, self.paths);
        }
        if !self.bind {
            return Unknown;
        }
        self.bindings.types.push((name, actual.ty));
        Yes
    }

    fn terms(&mut self, p: Term<'a, '_>, a: Term<'a, '_>, fuel: u8) -> Evidence {
        let Some(next) = fuel.checked_sub(1) else {
            return Unknown;
        };
        if let (Type::Generic(name), Some(scope)) = (p.ty, p.scope) {
            return scope
                .argument(name)
                .map_or(Unknown, |p| self.terms(p, a, next));
        }
        if let (Type::Generic(name), Some(scope)) = (a.ty, a.scope) {
            return scope
                .argument(name)
                .map_or(Unknown, |a| self.terms(p, a, next));
        }
        match (p.ty, a.ty) {
            (Type::Generic(name), _)
                if self.impl_generics.params.iter().any(|parameter| {
                    parameter.name == *name
                        && matches!(parameter.kind, GenericParamDefKind::Type { .. })
                }) =>
            {
                self.match_parameter(name, a)
            }
            (Type::ResolvedPath(pattern), Type::ResolvedPath(actual))
                if pattern.id == actual.id && self.is_alias(pattern) =>
            {
                // Even an opaque alias is equal when all of its inputs are equal.
                let evidence = self.alias_terms(p, a, next).unwrap_or(Unknown);
                if evidence != Unknown {
                    return evidence;
                }
                let mut comparison = Match {
                    bind: false,
                    bindings: &mut *self.bindings,
                    ..*self
                };
                if comparison.arguments(pattern, actual, p.scope, a.scope, next) == Yes {
                    Yes
                } else {
                    Unknown
                }
            }
            _ if matches!(p.ty, Type::ResolvedPath(path) if self.is_alias(path))
                || matches!(a.ty, Type::ResolvedPath(path) if self.is_alias(path)) =>
            {
                self.alias_terms(p, a, next).unwrap_or(Unknown)
            }
            (Type::ResolvedPath(pattern), Type::ResolvedPath(actual)) => {
                if pattern.id == actual.id {
                    self.arguments(pattern, actual, p.scope, a.scope, fuel)
                } else {
                    No
                }
            }
            (Type::Tuple(pattern), Type::Tuple(actual)) => {
                if pattern.len() != actual.len() {
                    return No;
                }
                all(pattern.iter().zip(actual), |(l, r)| {
                    self.terms(p.child(l), a.child(r), fuel)
                })
            }
            (Type::Slice(l), Type::Slice(r)) => self.terms(p.child(l), a.child(r), fuel),
            (Type::Array { type_: l, len: pl }, Type::Array { type_: r, len: al }) => {
                array_length_equality(pl, al).and(|| self.terms(p.child(l), a.child(r), fuel))
            }
            (
                Type::BorrowedRef {
                    lifetime: pl,
                    is_mutable: pm,
                    type_: l,
                },
                Type::BorrowedRef {
                    lifetime: al,
                    is_mutable: am,
                    type_: r,
                },
            ) if pm == am => self
                .scoped_lifetime(pl.as_deref(), al.as_deref(), p.scope, a.scope)
                .and(|| self.terms(p.child(l), a.child(r), fuel)),
            (
                Type::RawPointer {
                    is_mutable: pm,
                    type_: l,
                },
                Type::RawPointer {
                    is_mutable: am,
                    type_: r,
                },
            ) if pm == am => self.terms(p.child(l), a.child(r), fuel),
            (Type::Generic(p), Type::Generic(a)) if p == a => Yes,
            (Type::Primitive(p), Type::Primitive(a)) => {
                if p == a {
                    Yes
                } else {
                    No
                }
            }
            (p, a) if self.unresolved(p) || self.unresolved(a) => Unknown,
            _ => No,
        }
    }

    fn alias_terms(&mut self, p: Term<'a, '_>, a: Term<'a, '_>, fuel: u8) -> Option<Evidence> {
        // The first known definition may reduce directly to a caller argument,
        // a structural type, or an unresolved associated type.
        if let Some((ty, scope)) = self.alias_body(p) {
            Some(self.terms(
                Term {
                    ty,
                    scope: Some(&scope),
                },
                a,
                fuel,
            ))
        } else if let Some((ty, scope)) = self.alias_body(a) {
            Some(self.terms(
                p,
                Term {
                    ty,
                    scope: Some(&scope),
                },
                fuel,
            ))
        } else {
            None
        }
    }

    fn alias_body<'s>(&self, term: Term<'a, 's>) -> Option<(&'a Type, ApplicationScope<'a, 's>)> {
        let Type::ResolvedPath(path) = term.ty else {
            return None;
        };
        let ItemEnum::TypeAlias(alias) = &self.index.get(&path.id)?.inner else {
            return None;
        };
        let (args, []) = angle_args(path)? else {
            return None;
        };
        Some((
            &alias.type_,
            ApplicationScope {
                generics: &alias.generics,
                args,
                outer: term.scope,
            },
        ))
    }

    fn unresolved(&self, ty: &Type) -> bool {
        match ty {
            Type::ResolvedPath(path) => self.is_alias(path),
            Type::Tuple(_)
            | Type::Slice(_)
            | Type::Array { .. }
            | Type::BorrowedRef { .. }
            | Type::RawPointer { .. }
            | Type::Primitive(_) => false,
            // Associated types, const expressions and types with independent
            // binder scopes cannot be compared structurally here.
            _ => true,
        }
    }

    fn is_alias(&self, path: &Path) -> bool {
        matches!(
            self.index.get(&path.id).map(|item| &item.inner),
            Some(ItemEnum::TypeAlias(_))
        ) || self
            .paths
            .get(&path.id)
            .is_some_and(|summary| summary.kind == ItemKind::TypeAlias)
    }

    fn arguments(
        &mut self,
        pattern: &'a Path,
        actual: &'a Path,
        p_scope: Option<&ApplicationScope<'a, '_>>,
        a_scope: Option<&ApplicationScope<'a, '_>>,
        fuel: u8,
    ) -> Evidence {
        let (Some((pattern, pc)), Some((actual, ac))) = (angle_args(pattern), angle_args(actual))
        else {
            return Unknown;
        };
        if !pc.is_empty() || !ac.is_empty() || pattern.len() != actual.len() {
            return Unknown;
        }
        all(pattern.iter().zip(actual), |(p, a)| match (p, a) {
            (GenericArg::Type(p), GenericArg::Type(a)) => self.terms(
                Term {
                    ty: p,
                    scope: p_scope,
                },
                Term {
                    ty: a,
                    scope: a_scope,
                },
                fuel,
            ),
            (GenericArg::Lifetime(p), GenericArg::Lifetime(a)) => {
                self.scoped_lifetime(Some(p), Some(a), p_scope, a_scope)
            }
            (GenericArg::Const(p), GenericArg::Const(a)) => {
                match p.value.as_ref().zip(a.value.as_ref()) {
                    Some((p, a)) if p == a => Yes,
                    Some(_) => No,
                    None => Unknown,
                }
            }
            _ => Unknown,
        })
    }

    fn scoped_lifetime(
        &mut self,
        pattern: Option<&'a str>,
        actual: Option<&'a str>,
        p_scope: Option<&ApplicationScope<'a, '_>>,
        a_scope: Option<&ApplicationScope<'a, '_>>,
    ) -> Evidence {
        let resolve = |lifetime: Option<&'a str>, scope: Option<&ApplicationScope<'a, '_>>| {
            scope.map_or(lifetime, |scope| scope.lifetime(lifetime?))
        };
        let p = resolve(pattern, p_scope);
        let a = resolve(actual, a_scope);
        if (p_scope.is_some() && p.is_none()) || (a_scope.is_some() && a.is_none()) {
            Unknown
        } else {
            self.lifetime(p, a)
        }
    }

    fn lifetime(&mut self, pattern: Option<&'a str>, actual: Option<&'a str>) -> Evidence {
        let pattern = pattern.unwrap_or("'_");
        let actual = actual.unwrap_or("'_");
        if pattern == "'_" {
            // An anonymous lifetime in an impl head is an independent binder.
            return if self.bind { Yes } else { Unknown };
        }
        if self.impl_generics.params.iter().any(|parameter| {
            parameter.name == pattern
                && matches!(parameter.kind, GenericParamDefKind::Lifetime { .. })
        }) {
            if let Some((_, previous)) = self.bindings.lifetimes.iter().find(|(n, _)| *n == pattern)
            {
                return lifetime_equality(previous, actual);
            }
            if !self.bind {
                return Unknown;
            }
            self.bindings.lifetimes.push((pattern, actual));
            Yes
        } else {
            lifetime_equality(pattern, actual)
        }
    }
}

fn array_length_equality(left: &str, right: &str) -> Evidence {
    // Rustdoc prints evaluated lengths as canonical decimal values. Unevaluated
    // terms can look identical even when they refer to different const binders.
    fn is_value(len: &str) -> bool {
        len == "0"
            || (matches!(len.as_bytes().first(), Some(b'1'..=b'9'))
                && len.bytes().all(|byte| byte.is_ascii_digit()))
    }
    if !is_value(left) || !is_value(right) {
        Unknown
    } else if left == right {
        Yes
    } else {
        No
    }
}

fn lifetime_equality(left: &str, right: &str) -> Evidence {
    if left == right && left != "'_" {
        Yes
    } else {
        Unknown
    }
}

fn angle_args(path: &Path) -> Option<(&[GenericArg], &[rustdoc_types::AssocItemConstraint])> {
    match path.args.as_deref() {
        Some(GenericArgs::AngleBracketed { args, constraints }) => Some((args, constraints)),
        None => Some((&[], &[])),
        _ => None,
    }
}

fn same_type(pattern: &Type, actual: &Type, index: &Index, paths: &Paths) -> Evidence {
    Match {
        impl_generics: &Generics {
            params: Vec::new(),
            where_predicates: Vec::new(),
        },
        bindings: &mut Bindings::default(),
        bind: false,
        index,
        paths,
    }
    .ty(pattern, actual)
}

fn head<'a>(
    implementation: &'a Impl,
    actual: &'a Path,
    index: &'a Index,
    paths: &Paths,
) -> (Evidence, Bindings<'a>) {
    let Type::ResolvedPath(pattern) = &implementation.for_ else {
        return (Unknown, Bindings::default());
    };
    let mut bindings = Bindings::default();
    let mut matcher = Match {
        impl_generics: &implementation.generics,
        bindings: &mut bindings,
        bind: true,
        index,
        paths,
    };
    let evidence = if matcher.is_alias(pattern) || matcher.is_alias(actual) {
        Unknown
    } else if pattern.id == actual.id {
        matcher.arguments(pattern, actual, None, None, 32)
    } else {
        No
    };
    (evidence, bindings)
}

pub(super) fn applicable<'a>(
    implementation: &'a Impl,
    actual: &'a Path,
    scopes: [Option<&'a Generics>; 2],
    index: &'a Index,
    paths: &Paths,
) -> Applicability<'a> {
    let (head, mut bindings) = head(implementation, actual, index, paths);
    if head == No {
        return Applicability::Inapplicable;
    }
    let generics = &implementation.generics;
    let mut proof = Proof {
        matched: Match {
            impl_generics: generics,
            bindings: &mut bindings,
            bind: false,
            index,
            paths,
        },
        scopes,
        index,
        paths,
    };
    match head.and(|| proof.obligations(generics)) {
        Yes => Applicability::Proven(bindings),
        No => Applicability::Inapplicable,
        Unknown => Applicability::Unknown((head == Yes).then_some(bindings)),
    }
}

struct Proof<'a, 'b> {
    matched: Match<'a, 'b>,
    scopes: [Option<&'a Generics>; 2],
    index: &'a Index,
    paths: &'b Paths,
}

struct ApplicationScope<'a, 's> {
    generics: &'a Generics,
    args: &'a [GenericArg],
    outer: Option<&'s ApplicationScope<'a, 's>>,
}

impl<'a> ApplicationScope<'a, '_> {
    fn argument(&self, name: &str) -> Option<Term<'a, '_>> {
        // Lifetimes may be elided. Consts and inferred arguments still occupy slots.
        let (n, parameter) = self
            .generics
            .params
            .iter()
            .filter(|parameter| !matches!(parameter.kind, GenericParamDefKind::Lifetime { .. }))
            .enumerate()
            .find(|(_, parameter)| parameter.name == name)?;
        let arg = self
            .args
            .iter()
            .filter(|arg| !matches!(arg, GenericArg::Lifetime(_)))
            .nth(n);
        match (&parameter.kind, arg) {
            (GenericParamDefKind::Type { .. }, Some(GenericArg::Type(ty))) => Some(Term {
                ty,
                scope: self.outer,
            }),
            (
                GenericParamDefKind::Type {
                    default: Some(ty), ..
                },
                None,
            ) => Some(Term {
                ty,
                scope: Some(self),
            }),
            _ => None,
        }
    }

    fn lifetime(&self, name: &'a str) -> Option<&'a str> {
        if name == "'static" {
            return Some(name);
        }
        let n = self
            .generics
            .params
            .iter()
            .filter(|parameter| matches!(parameter.kind, GenericParamDefKind::Lifetime { .. }))
            .position(|parameter| parameter.name == name)?;
        let actual = self
            .args
            .iter()
            .filter_map(|arg| match arg {
                GenericArg::Lifetime(name) => Some(name.as_str()),
                _ => None,
            })
            .nth(n)?;
        self.outer
            .map_or(Some(actual), |outer| outer.lifetime(actual))
    }
}

impl<'a> Proof<'a, '_> {
    fn obligations(&mut self, generics: &'a Generics) -> Evidence {
        all(type_parameters(generics), |parameter| {
            let Some(argument) = self.substitution(parameter.name) else {
                return Unknown;
            };
            let bounds = parameter_bounds(parameter.name, parameter.bounds, generics);
            let sized = if self.relaxes_sized(bounds) {
                Yes
            } else {
                self.sized(argument, 0)
            };
            sized.and(|| self.binder_bounds(parameter.name, parameter.bounds))
        })
        .and(|| {
            all(&generics.where_predicates, |predicate| {
                self.predicate(predicate)
            })
        })
        .and(|| {
            all(&generics.params, |parameter| match &parameter.kind {
                GenericParamDefKind::Lifetime { outlives } => all(outlives, |required| {
                    self.impl_outlives(&parameter.name, required)
                }),
                _ => Yes,
            })
        })
    }

    fn relaxes_sized(
        &self,
        bounds: impl Iterator<Item = (&'a [rustdoc_types::GenericParamDef], &'a [GenericBound])>,
    ) -> bool {
        bounds
            .filter(|(local, _)| local.is_empty())
            .flat_map(|(_, bounds)| bounds)
            .any(|bound| self.relaxed_bound(bound))
    }

    fn relaxed_bound(&self, bound: &GenericBound) -> bool {
        matches!(bound, GenericBound::TraitBound { trait_, modifier: TraitBoundModifier::Maybe, .. }
            if implicit_sized(trait_, self.paths.get(&trait_.id)))
    }

    fn caller_parameter(
        &self,
        name: &str,
    ) -> Option<(crate::binders::TypeParameter<'a>, &'a Generics)> {
        self.scopes.into_iter().flatten().find_map(|scope| {
            type_parameters(scope)
                .find(|parameter| parameter.name == name)
                .map(|parameter| (parameter, scope))
        })
    }

    fn sized(&self, ty: &'a Type, depth: usize) -> Evidence {
        self.sized_in(ty, depth, None)
    }

    fn sized_in(
        &self,
        ty: &'a Type,
        depth: usize,
        scope: Option<&ApplicationScope<'a, '_>>,
    ) -> Evidence {
        if depth == 32 {
            return Unknown;
        }
        match ty {
            Type::Primitive(name) if name == "str" => No,
            Type::Slice(_) | Type::DynTrait(_) => No,
            Type::Primitive(_)
            | Type::BorrowedRef { .. }
            | Type::RawPointer { .. }
            | Type::Array { .. }
            | Type::FunctionPointer(_) => Yes,
            Type::Tuple(items) => all(items, |item| self.sized_in(item, depth + 1, scope)),
            Type::Generic(name) => {
                if let Some(scope) = scope {
                    // An argument belongs to the scope of the application, not the
                    // declaration whose tail we are visiting.
                    return scope.argument(name).map_or(Unknown, |argument| {
                        let depth = depth
                            + usize::from(
                                argument
                                    .scope
                                    .is_some_and(|scope_arg| std::ptr::eq(scope_arg, scope)),
                            );
                        self.sized_in(argument.ty, depth, argument.scope)
                    });
                }
                self.caller_parameter(name)
                    .map_or(Unknown, |(parameter, scope)| {
                        if self.relaxes_sized(parameter_bounds(name, parameter.bounds, scope)) {
                            Unknown
                        } else {
                            Yes
                        }
                    })
            }
            Type::ResolvedPath(path) => self.sized_owner(path, depth, scope),
            _ => Unknown,
        }
    }

    fn sized_owner(
        &self,
        path: &'a Path,
        depth: usize,
        outer: Option<&ApplicationScope<'a, '_>>,
    ) -> Evidence {
        if self.paths.get(&path.id).is_some_and(|summary| {
            summary.kind == ItemKind::Struct
                && (segments_are(summary, &["alloc", "string", "String"])
                    || segments_are(summary, &["alloc", "boxed", "Box"])
                    || segments_are(summary, &["alloc", "vec", "Vec"]))
        }) {
            return Yes;
        }
        let (field, generics) = match self.index.get(&path.id).map(|item| &item.inner) {
            Some(ItemEnum::Enum(_) | ItemEnum::Union(_)) => return Yes,
            Some(ItemEnum::Struct(owner)) => {
                let tail = match &owner.kind {
                    StructKind::Unit => return Yes,
                    StructKind::Plain {
                        fields,
                        has_stripped_fields: false,
                    } => fields.last().copied(),
                    StructKind::Tuple(fields) => match fields.last() {
                        Some(None) => return Unknown,
                        field => field.copied().flatten(),
                    },
                    StructKind::Plain { .. } => return Unknown,
                };
                let Some(tail) = tail else { return Yes };
                let Some(ItemEnum::StructField(field)) =
                    self.index.get(&tail).map(|item| &item.inner)
                else {
                    return Unknown;
                };
                (field, &owner.generics)
            }
            Some(ItemEnum::TypeAlias(alias)) => (&alias.type_, &alias.generics),
            _ => return Unknown,
        };
        let args = match angle_args(path) {
            Some((args, [])) => args,
            _ => &[],
        };
        self.sized_in(
            field,
            depth + 1,
            Some(&ApplicationScope {
                generics,
                args,
                outer,
            }),
        )
    }

    fn binder_bounds(&mut self, name: &str, bounds: &'a [GenericBound]) -> Evidence {
        all(bounds, |bound| {
            if self.relaxed_bound(bound) {
                Yes
            } else {
                self.substitution(name)
                    .map_or(Unknown, |argument| self.proves(argument, bound))
            }
        })
    }

    fn substitution(&self, name: &str) -> Option<&'a Type> {
        self.matched
            .bindings
            .types
            .iter()
            .find_map(|(slot, value)| (*slot == name).then_some(*value))
    }

    fn lifetime_substitution(&self, name: &'a str) -> Option<&'a str> {
        if name == "'static" {
            return Some(name);
        }
        self.matched
            .bindings
            .lifetimes
            .iter()
            .find_map(|(slot, value)| (*slot == name).then_some(*value))
    }

    fn impl_outlives(&self, lifetime: &'a str, required: &'a str) -> Evidence {
        match (
            self.lifetime_substitution(lifetime),
            self.lifetime_substitution(required),
        ) {
            (Some(lifetime), Some(required)) => self.outlives(lifetime, required),
            _ => Unknown,
        }
    }

    fn outlives(&self, lifetime: &str, required: &str) -> Evidence {
        if lifetime == "'static" || lifetime_equality(lifetime, required) == Yes {
            return Yes;
        }
        let known = self.scopes.into_iter().flatten().any(|scope| {
            scope.params.iter().any(|parameter| parameter.name == lifetime
                && matches!(&parameter.kind, GenericParamDefKind::Lifetime { outlives }
                    if outlives.iter().any(|bound| bound == required || bound == "'static")))
            || scope.where_predicates.iter().any(|predicate| {
                matches!(predicate, WherePredicate::LifetimePredicate { lifetime: name, outlives }
                    if name == lifetime && outlives.iter().any(|bound| bound == required || bound == "'static"))
            })
        });
        if known { Yes } else { Unknown }
    }

    fn predicate(&mut self, predicate: &'a WherePredicate) -> Evidence {
        let (type_, bounds, generic_params) = match predicate {
            WherePredicate::BoundPredicate {
                type_,
                bounds,
                generic_params,
            } => (type_, bounds, generic_params),
            WherePredicate::LifetimePredicate { lifetime, outlives } => {
                return all(outlives, |required| self.impl_outlives(lifetime, required));
            }
            WherePredicate::EqPredicate { .. } => return Unknown,
        };
        if !generic_params.is_empty() {
            return Unknown;
        }
        if let Type::Generic(name) = type_ {
            return self.binder_bounds(name, bounds);
        }
        all(bounds, |bound| {
            if self.scopes.into_iter().flatten().any(|scope| {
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
                        && self.matched.ty(type_, actual) == Yes
                        && bounds.iter().any(|known| self.implies(bound, known))
                })
            }) {
                Yes
            } else {
                Unknown
            }
        })
    }

    fn proves(&mut self, actual: &'a Type, bound: &'a GenericBound) -> Evidence {
        // Method parameters shadow enclosing impl parameters of the same name.
        if let Type::Generic(name) = actual
            && let Some((parameter, scope)) = self.caller_parameter(name)
            && parameter_bounds(name, parameter.bounds, scope).any(|(local, bounds)| {
                local.is_empty() && bounds.iter().any(|known| self.implies(bound, known))
            })
        {
            return Yes;
        }
        if let GenericBound::Outlives(required) = bound {
            return self
                .lifetime_substitution(required)
                .map_or(Unknown, |required| self.type_outlives(actual, required));
        }
        let GenericBound::TraitBound {
            trait_,
            generic_params,
            modifier: TraitBoundModifier::None,
        } = bound
        else {
            return Unknown;
        };
        if !generic_params.is_empty() || !matches!(angle_args(trait_), Some(([], []))) {
            return Unknown;
        }
        if implicit_sized(trait_, self.paths.get(&trait_.id)) {
            return self.sized(actual, 0);
        }
        self.concrete_trait(actual, trait_.id)
    }

    fn type_outlives(&self, actual: &Type, required: &str) -> Evidence {
        match actual {
            Type::Primitive(_) => Yes,
            Type::Tuple(items) => all(items, |item| self.type_outlives(item, required)),
            Type::Array { type_, .. } | Type::Slice(type_) => self.type_outlives(type_, required),
            Type::BorrowedRef {
                lifetime: Some(lifetime),
                ..
            } => self.outlives(lifetime, required),
            _ => Unknown,
        }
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
            ) => {
                rp.is_empty()
                    && kp.is_empty()
                    && required.id == known.id
                    && self.matched.arguments(required, known, None, None, 32) == Yes
            }
            (GenericBound::Outlives(required), GenericBound::Outlives(known)) => self
                .lifetime_substitution(required)
                .is_some_and(|required| self.outlives(known, required) == Yes),
            _ => false,
        }
    }

    fn concrete_trait(&self, actual: &'a Type, trait_id: Id) -> Evidence {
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
        for id in local_impls.iter().chain(nominal_impls) {
            let Some(ItemEnum::Impl(implementation)) = self.index.get(id).map(|item| &item.inner)
            else {
                continue;
            };
            if implementation.blanket_impl.is_some()
                || !implementation.trait_.as_ref().is_some_and(|trait_| {
                    trait_.id == trait_id && matches!(angle_args(trait_), Some(([], [])))
                })
                || !implementation.generics.where_predicates.is_empty()
                || !implementation
                    .generics
                    .params
                    .iter()
                    .all(|parameter| match &parameter.kind {
                        GenericParamDefKind::Type { bounds, .. } => {
                            bounds.iter().all(|bound| self.relaxed_bound(bound))
                        }
                        GenericParamDefKind::Lifetime { outlives } => outlives.is_empty(),
                        GenericParamDefKind::Const { .. } => false,
                    })
            {
                continue;
            }
            let matches = match actual {
                Type::ResolvedPath(path) => matches!(
                    applicable(implementation, path, self.scopes, self.index, self.paths),
                    Applicability::Proven(_)
                ),
                _ if implementation.generics.params.is_empty() => {
                    same_type(&implementation.for_, actual, self.index, self.paths) == Yes
                }
                _ => false,
            };
            if matches {
                return if implementation.is_negative { No } else { Yes };
            }
        }
        self.sysroot_trait(actual, trait_id)
    }

    fn sysroot_trait(&self, actual: &Type, trait_id: Id) -> Evidence {
        // A dependent crate's Rustdoc generally omits these sysroot impls.
        // Recognize a small set of unconditional facts by defining identity.
        let Some(trait_) = self
            .paths
            .get(&trait_id)
            .filter(|summary| summary.kind == ItemKind::Trait)
        else {
            return Unknown;
        };
        let copy = segments_are(trait_, &["core", "marker", "Copy"]);
        let clone = segments_are(trait_, &["core", "clone", "Clone"]);
        let display = segments_are(trait_, &["core", "fmt", "Display"]);
        match actual {
            Type::Primitive(name)
                if matches!(
                    name.as_str(),
                    "bool"
                        | "char"
                        | "u8"
                        | "u16"
                        | "u32"
                        | "u64"
                        | "u128"
                        | "usize"
                        | "i8"
                        | "i16"
                        | "i32"
                        | "i64"
                        | "i128"
                        | "isize"
                        | "f32"
                        | "f64"
                ) && (copy || clone || display) =>
            {
                Yes
            }
            Type::Primitive(name) if name == "str" && display => Yes,
            Type::Primitive(name) if name == "str" && (copy || clone) => No,
            Type::ResolvedPath(path)
                if self.paths.get(&path.id).is_some_and(|summary| {
                    summary.kind == ItemKind::Struct
                        && segments_are(summary, &["alloc", "string", "String"])
                }) =>
            {
                if copy {
                    No
                } else if clone || display {
                    Yes
                } else {
                    Unknown
                }
            }
            _ => Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::item;
    use rustdoc_types::{GenericParamDef, ItemSummary};

    fn owner_arg(arg: GenericArg) -> Path {
        Path {
            path: "Value".into(),
            id: Id(1),
            args: Some(Box::new(GenericArgs::AngleBracketed {
                args: vec![arg],
                constraints: vec![],
            })),
        }
    }

    fn candidate(param: GenericParamDef, arg: GenericArg) -> Impl {
        Impl {
            is_unsafe: false,
            generics: Generics {
                params: vec![param],
                where_predicates: vec![],
            },
            provided_trait_methods: vec![],
            trait_: None,
            for_: Type::ResolvedPath(owner_arg(arg)),
            items: vec![],
            is_negative: false,
            is_synthetic: false,
            blanket_impl: None,
        }
    }

    fn type_param(bounds: Vec<GenericBound>) -> GenericParamDef {
        GenericParamDef {
            name: "T".into(),
            kind: GenericParamDefKind::Type {
                bounds,
                default: None,
                is_synthetic: false,
            },
        }
    }

    fn trait_bound(name: &str, modifier: TraitBoundModifier) -> GenericBound {
        GenericBound::TraitBound {
            trait_: Path {
                path: name.into(),
                id: Id(2),
                args: None,
            },
            generic_params: vec![],
            modifier,
        }
    }

    fn trait_paths(path: &[&str]) -> Paths {
        Paths::from([(
            Id(2),
            ItemSummary {
                crate_id: 1,
                path: path.iter().map(|s| (*s).to_owned()).collect(),
                kind: ItemKind::Trait,
            },
        )])
    }

    #[test]
    fn display_uses_defining_identity() {
        let implementation = candidate(
            type_param(vec![trait_bound("Display", TraitBoundModifier::None)]),
            GenericArg::Type(Type::Generic("T".into())),
        );
        let actual = owner_arg(GenericArg::Type(Type::Primitive("i64".into())));
        let index = Index::new();
        let paths = trait_paths(&["core", "fmt", "Display"]);
        assert!(matches!(
            applicable(&implementation, &actual, [None; 2], &index, &paths),
            Applicability::Proven(bindings) if matches!(&bindings.types[..], [("T", Type::Primitive(name))] if name == "i64")
        ));

        let paths = trait_paths(&["native", "Display"]);
        assert!(matches!(
            applicable(&implementation, &actual, [None; 2], &index, &paths),
            Applicability::Unknown(_)
        ));
    }

    #[test]
    fn array_head_retains_bindings_for_probe() {
        let array = |element, len: &str| {
            GenericArg::Type(Type::Array {
                type_: Box::new(element),
                len: len.into(),
            })
        };
        let implementation = candidate(
            type_param(vec![trait_bound("Debug", TraitBoundModifier::None)]),
            array(Type::Generic("T".into()), "2"),
        );
        let actual = |len| owner_arg(array(Type::Primitive("u32".into()), len));
        let index = Index::new();
        let paths = trait_paths(&["core", "fmt", "Debug"]);
        assert!(matches!(
            applicable(&implementation, &actual("2"), [None; 2], &index, &paths),
            Applicability::Unknown(Some(bindings))
                if matches!(&bindings.types[..], [("T", Type::Primitive(name))] if name == "u32")
        ));
        assert!(matches!(
            applicable(&implementation, &actual("3"), [None; 2], &index, &paths),
            Applicability::Inapplicable
        ));
        for len in ["N", "02", "0x2", "2_0"] {
            assert!(matches!(
                applicable(&implementation, &actual(len), [None; 2], &index, &paths),
                Applicability::Unknown(None)
            ));
        }

        for (pattern, value) in [("N", "N"), ("N + 1", "N + 1"), ("N", "N + 1")] {
            let implementation = candidate(
                type_param(vec![]),
                array(Type::Generic("T".into()), pattern),
            );
            assert!(matches!(
                applicable(&implementation, &actual(value), [None; 2], &index, &paths),
                Applicability::Unknown(None)
            ));
        }
    }

    #[test]
    fn static_outlives_needs_evidence() {
        let mut implementation = candidate(
            GenericParamDef {
                name: "'a".into(),
                kind: GenericParamDefKind::Lifetime {
                    outlives: vec!["'static".into()],
                },
            },
            GenericArg::Lifetime("'a".into()),
        );
        let static_arg = owner_arg(GenericArg::Lifetime("'static".into()));
        let generic_arg = owner_arg(GenericArg::Lifetime("'b".into()));
        let index = Index::new();
        let paths = Paths::new();
        assert!(matches!(
            applicable(&implementation, &static_arg, [None; 2], &index, &paths),
            Applicability::Proven(_)
        ));
        assert!(matches!(
            applicable(&implementation, &generic_arg, [None; 2], &index, &paths),
            Applicability::Unknown(_)
        ));

        implementation.generics.params[0].kind = GenericParamDefKind::Lifetime { outlives: vec![] };
        implementation
            .generics
            .where_predicates
            .push(WherePredicate::LifetimePredicate {
                lifetime: "'a".into(),
                outlives: vec!["'static".into()],
            });
        let caller = Generics {
            params: vec![GenericParamDef {
                name: "'b".into(),
                kind: GenericParamDefKind::Lifetime { outlives: vec![] },
            }],
            where_predicates: vec![WherePredicate::LifetimePredicate {
                lifetime: "'b".into(),
                outlives: vec!["'static".into()],
            }],
        };
        assert!(matches!(
            applicable(
                &implementation,
                &generic_arg,
                [Some(&caller), None],
                &index,
                &paths
            ),
            Applicability::Proven(_)
        ));
    }

    #[test]
    fn implicit_sized_disproves_str() {
        let mut implementation = candidate(
            type_param(vec![]),
            GenericArg::Type(Type::Generic("T".into())),
        );
        let actual = owner_arg(GenericArg::Type(Type::Primitive("str".into())));
        let index = Index::new();
        let paths = trait_paths(&["core", "marker", "Sized"]);
        assert!(matches!(
            applicable(&implementation, &actual, [None; 2], &index, &paths),
            Applicability::Inapplicable
        ));

        implementation
            .generics
            .where_predicates
            .push(WherePredicate::BoundPredicate {
                type_: Type::Generic("T".into()),
                bounds: vec![trait_bound("Sized", TraitBoundModifier::Maybe)],
                generic_params: vec![],
            });
        assert!(matches!(
            applicable(&implementation, &actual, [None; 2], &index, &paths),
            Applicability::Proven(_)
        ));
    }

    fn nominal(name: &str, id: u32, args: Vec<GenericArg>) -> Type {
        Type::ResolvedPath(Path {
            id: Id(id),
            path: name.into(),
            args: Some(Box::new(GenericArgs::AngleBracketed {
                args,
                constraints: vec![],
            })),
        })
    }

    #[test]
    fn transparent_aliases_match_expanded_types() {
        let generic = || Type::Generic("T".into());
        let apply = |name, id, ty| nominal(name, id, vec![GenericArg::Type(ty)]);
        let alias = |id, name, type_| {
            let id = Id(id);
            (
                id,
                item(
                    id,
                    name,
                    ItemEnum::TypeAlias(rustdoc_types::TypeAlias {
                        type_,
                        generics: Generics {
                            params: vec![type_param(vec![])],
                            where_predicates: vec![],
                        },
                    }),
                ),
            )
        };
        let index = Index::from([
            alias(2, "Same", generic()),
            alias(3, "Wrapped", apply("Wrap", 5, generic())),
            alias(4, "Forwarded", apply("Wrapped", 3, generic())),
        ]);
        let paths = Paths::new();
        let byte = || Type::Primitive("u8".into());
        let word = || Type::Primitive("u16".into());
        let wrap = |ty| apply("Wrap", 5, ty);
        let mut implementation = candidate(type_param(vec![]), GenericArg::Type(generic()));
        implementation.for_ = nominal("Value", 1, vec![GenericArg::Type(generic()); 2]);

        for (left, right, expected) in [
            (apply("Same", 2, byte()), apply("Same", 2, word()), No),
            (apply("Wrapped", 3, byte()), apply("Wrapped", 3, word()), No),
            (wrap(byte()), wrap(word()), No),
            (apply("Same", 2, byte()), byte(), Yes),
            (wrap(byte()), apply("Forwarded", 4, byte()), Yes),
            (
                apply("Forwarded", 4, byte()),
                apply("Wrapped", 3, word()),
                No,
            ),
        ] {
            let witness = nominal(
                "Value",
                1,
                vec![GenericArg::Type(left), GenericArg::Type(right)],
            );
            let Type::ResolvedPath(witness) = witness else {
                unreachable!();
            };
            assert!(
                head(&implementation, &witness, &index, &paths).0 == expected,
                "{witness:?}"
            );
        }
    }

    fn nominal_tail(
        name: &str,
        id: u32,
        params: Vec<GenericParamDef>,
        tail: Type,
    ) -> [(Id, rustdoc_types::Item); 2] {
        let owner = Id(id);
        let field = Id(id + 1);
        [
            (
                owner,
                item(
                    owner,
                    name,
                    ItemEnum::Struct(rustdoc_types::Struct {
                        kind: StructKind::Tuple(vec![Some(field)]),
                        generics: Generics {
                            params,
                            where_predicates: vec![],
                        },
                        impls: vec![],
                    }),
                ),
            ),
            (field, item(field, "0", ItemEnum::StructField(tail))),
        ]
    }

    #[test]
    fn sized_tail_respects_binder_scope() {
        let generic = || Type::Generic("T".into());
        let key = |ty| nominal("Key", 3, vec![GenericArg::Type(ty)]);
        let wrapper = |args| nominal("Wrapper", 5, args);
        let relaxed = || type_param(vec![trait_bound("Sized", TraitBoundModifier::Maybe)]);
        let index = [
            nominal_tail(
                "Key",
                3,
                vec![type_param(vec![])],
                Type::Tuple(vec![generic()]),
            ),
            nominal_tail("Wrapper", 5, vec![type_param(vec![])], key(generic())),
            nominal_tail("Tail", 7, vec![relaxed()], generic()),
        ]
        .into_iter()
        .flatten()
        .collect();
        let paths = trait_paths(&["core", "marker", "Sized"]);
        let implementation = candidate(type_param(vec![]), GenericArg::Type(generic()));
        let caller = Generics {
            params: vec![type_param(vec![])],
            where_predicates: vec![],
        };
        let relaxed_caller = Generics {
            params: vec![relaxed()],
            where_predicates: vec![],
        };

        // Value<Key<u8>>, where Key<T>'s tail is (T,), is eligible for impl<T>.
        let actual = owner_arg(GenericArg::Type(key(Type::Primitive("u8".into()))));
        assert!(matches!(
            applicable(&implementation, &actual, [None; 2], &index, &paths),
            Applicability::Proven(_)
        ));

        let actual = owner_arg(GenericArg::Type(wrapper(vec![GenericArg::Type(generic())])));
        assert!(matches!(
            applicable(
                &implementation,
                &actual,
                [Some(&caller), None],
                &index,
                &paths
            ),
            Applicability::Proven(_)
        ));
        assert!(matches!(
            applicable(
                &implementation,
                &actual,
                [Some(&relaxed_caller), None],
                &index,
                &paths
            ),
            Applicability::Unknown(_)
        ));
        let actual = owner_arg(GenericArg::Type(wrapper(vec![])));
        assert!(matches!(
            applicable(
                &implementation,
                &actual,
                [Some(&caller), None],
                &index,
                &paths
            ),
            Applicability::Unknown(_)
        ));

        let actual = owner_arg(GenericArg::Type(nominal(
            "Tail",
            7,
            vec![GenericArg::Type(Type::Primitive("str".into()))],
        )));
        assert!(matches!(
            applicable(&implementation, &actual, [None; 2], &index, &paths),
            Applicability::Inapplicable
        ));
    }

    #[test]
    fn sized_tail_depth_limit() {
        let index = Index::from(nominal_tail(
            "Tail",
            3,
            vec![type_param(vec![])],
            Type::Generic("T".into()),
        ));
        let implementation = candidate(
            type_param(vec![]),
            GenericArg::Type(Type::Generic("T".into())),
        );
        let paths = Paths::new();
        let wrap = |ty| nominal("Tail", 3, vec![GenericArg::Type(ty)]);
        let ty = (0..31).fold(Type::Primitive("u8".into()), |ty, _| wrap(ty));
        let actual = owner_arg(GenericArg::Type(ty.clone()));
        assert!(matches!(
            applicable(&implementation, &actual, [None; 2], &index, &paths),
            Applicability::Proven(_)
        ));
        let actual = owner_arg(GenericArg::Type(wrap(ty)));
        assert!(matches!(
            applicable(&implementation, &actual, [None; 2], &index, &paths),
            Applicability::Unknown(_)
        ));
    }
}
