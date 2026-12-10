//! Rustdoc evidence for native lifetime-applied owners and their iterator and Copy capabilities.
use std::collections::{BTreeSet, HashMap};
use std::hash::BuildHasher;

use rustdoc_types::{
    AssocItemConstraintKind, GenericArg, GenericArgs, GenericBound, GenericParamDef,
    GenericParamDefKind, Id, Impl, Item, ItemEnum, ItemSummary, Struct, Term, Type, WherePredicate,
};

use crate::{associated, loans::Reference};

/// A native lifetime-bearing input needs a scoped owner. A lifetime-bearing
/// result can relay it; otherwise only the compiler's owned descriptor path
/// can admit it. The compiler still checks the actual lender.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LifetimeInput {
    Ordinary,
    RequiresOwnedView,
    ScopedResult,
}

impl LifetimeInput {
    #[must_use]
    pub fn classify(ty: &Type, output: Option<&Type>, allow_scoped: bool) -> Self {
        if !type_contains_lifetime_argument(ty) {
            Self::Ordinary
        } else if allow_scoped && output.is_some_and(type_contains_lifetime_argument) {
            Self::ScopedResult
        } else {
            Self::RequiresOwnedView
        }
    }
}

/// A nominal result with an applied lifetime is retained as a scoped owner,
/// not converted to an ordinary value. Native `Cow` is such a result even when
/// some runtime values occupy its independently owned arm.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LifetimeOutput {
    Ordinary,
    ScopedOwner,
    BorrowedOrOwned,
}

impl LifetimeOutput {
    #[must_use]
    pub fn classify(ty: &Type, paths: &HashMap<Id, ItemSummary, impl BuildHasher>) -> Self {
        if !type_contains_lifetime_argument(ty) {
            return Self::Ordinary;
        }
        if let Type::ResolvedPath(path) = ty
            && paths.get(&path.id).is_some_and(|summary| {
                let mut segments = summary.path.iter().map(String::as_str);
                summary.kind == rustdoc_types::ItemKind::Enum
                    && matches!(segments.next(), Some("alloc" | "std"))
                    && segments.eq(["borrow", "Cow"])
            })
        {
            Self::BorrowedOrOwned
        } else {
            Self::ScopedOwner
        }
    }

    #[must_use]
    pub fn needs_scope(self) -> bool {
        self != Self::Ordinary
    }
}

/// A nominal owner's lifetime slots in declaration order.
pub fn lifetime_parameters(parameters: &[GenericParamDef]) -> impl Iterator<Item = &str> {
    parameters.iter().filter_map(|parameter| {
        matches!(parameter.kind, GenericParamDefKind::Lifetime { .. })
            .then_some(parameter.name.as_str())
    })
}

/// Give a scoped owner its declaration's lifetime slots rather than the
/// lifetime spelled at one particular call site.
pub fn rebind_owner_lifetime_arguments(ty: &mut Type, declared: &[GenericParamDef]) {
    let Type::ResolvedPath(path) = ty else {
        return;
    };
    let Some(GenericArgs::AngleBracketed { args, .. }) = path.args.as_deref_mut() else {
        return;
    };
    for (argument, declared) in args
        .iter_mut()
        .filter_map(|argument| match argument {
            GenericArg::Lifetime(lifetime) => Some(lifetime),
            _ => None,
        })
        .zip(lifetime_parameters(declared))
    {
        argument.clear();
        argument.push_str(declared);
    }
}

/// Finds lifetime application, rather than an ordinary reference's own lifetime.
#[must_use]
pub fn type_contains_lifetime_argument(ty: &Type) -> bool {
    match ty {
        Type::ResolvedPath(path) => path
            .args
            .as_deref()
            .is_some_and(generic_args_contain_lifetime),
        Type::QualifiedPath {
            args, self_type, ..
        } => {
            args.as_deref().is_some_and(generic_args_contain_lifetime)
                || type_contains_lifetime_argument(self_type)
        }
        Type::BorrowedRef { type_, .. }
        | Type::RawPointer { type_, .. }
        | Type::Slice(type_)
        | Type::Array { type_, .. }
        | Type::Pat { type_, .. } => type_contains_lifetime_argument(type_),
        Type::Tuple(types) => types.iter().any(type_contains_lifetime_argument),
        _ => false,
    }
}

fn generic_args_contain_lifetime(arguments: &GenericArgs) -> bool {
    match arguments {
        GenericArgs::AngleBracketed { args, constraints } => {
            args.iter().any(|argument| match argument {
                GenericArg::Lifetime(_) => true,
                GenericArg::Type(ty) => type_contains_lifetime_argument(ty),
                GenericArg::Const(_) | GenericArg::Infer => false,
            }) || constraints.iter().any(|constraint| match &constraint.binding {
                AssocItemConstraintKind::Equality(Term::Type(ty)) => {
                    type_contains_lifetime_argument(ty)
                }
                AssocItemConstraintKind::Constraint(bounds) => bounds.iter().any(|bound| {
                    matches!(bound, GenericBound::Outlives(_))
                        || matches!(bound, GenericBound::TraitBound { generic_params, trait_, .. }
                            if !generic_params.is_empty()
                                || trait_.args.as_deref().is_some_and(generic_args_contain_lifetime))
                }),
                AssocItemConstraintKind::Equality(Term::Constant(_)) => false,
            })
        }
        GenericArgs::Parenthesized { inputs, output } => {
            inputs.iter().any(type_contains_lifetime_argument)
                || output.as_ref().is_some_and(type_contains_lifetime_argument)
        }
        GenericArgs::ReturnTypeNotation => false,
    }
}

fn implementation(id: Id, index: &HashMap<Id, Item, impl BuildHasher>) -> Option<&Impl> {
    match &index.get(&id)?.inner {
        ItemEnum::Impl(implementation) => Some(implementation),
        _ => None,
    }
}

fn is_native_trait(
    implementation: &Impl,
    paths: &HashMap<Id, ItemSummary, impl BuildHasher>,
    path: &[&str],
) -> bool {
    implementation
        .trait_
        .as_ref()
        .and_then(|trait_| paths.get(&trait_.id))
        .is_some_and(|summary| {
            summary
                .path
                .iter()
                .map(String::as_str)
                .eq(path.iter().copied())
        })
}

fn independent_lifetimes(parameters: &[GenericParamDef]) -> bool {
    parameters.iter().all(|parameter| {
        matches!(&parameter.kind, GenericParamDefKind::Lifetime { outlives } if outlives.is_empty())
    })
}

/// A lifetime-only owner is Copy only if its native implementation covers the
/// entire family. `View<'static>` and `Pair<'a, 'a>` are not enough.
#[must_use]
pub fn implements_unconditionally_copy(
    impls: &[Id],
    index: &HashMap<Id, Item, impl BuildHasher>,
    paths: &HashMap<Id, ItemSummary, impl BuildHasher>,
    owner: Id,
    owner_parameters: &[GenericParamDef],
) -> bool {
    independent_lifetimes(owner_parameters)
        && impls.iter().filter_map(|&id| implementation(id, index)).any(|implementation| {
            let Type::ResolvedPath(path) = &implementation.for_ else {
                return false;
            };
            if implementation.is_negative || path.id != owner {
                return false;
            }
            let parameters = &implementation.generics.params;
            let arguments_are_lifetimes = match path.args.as_deref() {
                None => owner_parameters.is_empty() && parameters.is_empty(),
                Some(GenericArgs::AngleBracketed { args, constraints }) => {
                    constraints.is_empty()
                        && args.len() == owner_parameters.len()
                        && parameters.len() == owner_parameters.len()
                        && args.iter().enumerate().all(|(index, argument)| {
                            let GenericArg::Lifetime(name) = argument else { return false };
                            parameters.iter().any(|parameter| parameter.name == *name)
                                && !args[..index].iter().any(|previous| {
                                    matches!(previous, GenericArg::Lifetime(previous) if previous == name)
                                })
                        })
                }
                _ => false,
            };
            arguments_are_lifetimes
                && implementation.generics.where_predicates.is_empty()
                && independent_lifetimes(parameters)
                && is_native_trait(implementation, paths, &["core", "marker", "Copy"])
        })
}

/// Native Iterator items eligible for borrowed terminal projection. A pair
/// crosses into `fold` as two separate shared loans, not one tuple argument.
#[derive(Clone, Copy)]
pub enum BorrowedIteratorItem<'a> {
    Single(Reference<'a>),
    Pair([Reference<'a>; 2]),
}

impl<'a> BorrowedIteratorItem<'a> {
    fn classify(item: &'a Type) -> Option<Self> {
        if let Type::Tuple(elements) = item {
            let [first, second] = elements.as_slice() else {
                return None;
            };
            return Some(Self::Pair([
                shared_reference(first)?,
                shared_reference(second)?,
            ]));
        }
        Some(Self::Single(shared_reference(item)?))
    }
}

fn shared_reference(ty: &Type) -> Option<Reference<'_>> {
    Reference::direct(ty).filter(|reference| !reference.loan.mutable)
}

fn iterator_covers_owner(implementation: &Impl) -> bool {
    let Type::ResolvedPath(path) = &implementation.for_ else {
        return false;
    };
    let arguments = match path.args.as_deref() {
        Some(GenericArgs::AngleBracketed { args, .. }) => args.as_slice(),
        _ => &[],
    };
    let mut binders = BTreeSet::new();
    arguments
        .iter()
        .filter_map(|argument| match argument {
            GenericArg::Type(ty) => Some(ty),
            _ => None,
        })
        .all(|argument| matches!(argument, Type::Generic(name) if binders.insert(name)))
        && implementation
            .generics
            .params
            .iter()
            .all(|parameter| match &parameter.kind {
                GenericParamDefKind::Lifetime { .. } => true,
                GenericParamDefKind::Type { bounds, .. } => only_outlives(bounds),
                GenericParamDefKind::Const { .. } => false,
            })
        && implementation
            .generics
            .where_predicates
            .iter()
            .all(|predicate| match predicate {
                WherePredicate::LifetimePredicate { .. } => true,
                WherePredicate::BoundPredicate { bounds, .. } => only_outlives(bounds),
                WherePredicate::EqPredicate { .. } => false,
            })
}

fn only_outlives(bounds: &[GenericBound]) -> bool {
    bounds
        .iter()
        .all(|bound| matches!(bound, GenericBound::Outlives(_)))
}

/// Select ID-linked native Iterator implementations and their borrowed Item
/// equations. The compiler still validates each projected item and owner.
pub fn borrowed_iterator_items<'a>(
    structure: &'a Struct,
    index: &'a HashMap<Id, Item, impl BuildHasher + 'a>,
    paths: &'a HashMap<Id, ItemSummary, impl BuildHasher + 'a>,
) -> impl Iterator<Item = (&'a Impl, BorrowedIteratorItem<'a>)> + 'a {
    structure.impls.iter().filter_map(|&id| {
        let implementation = implementation(id, index)?;
        if !is_native_trait(
            implementation,
            paths,
            &["core", "iter", "traits", "iterator", "Iterator"],
        ) || !iterator_covers_owner(implementation)
        {
            return None;
        }
        let (_, item) =
            associated::bindings(&implementation.items, index).find(|(name, _)| *name == "Item")?;
        Some((implementation, BorrowedIteratorItem::classify(item)?))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutable_iterator_items_cannot_use_shared_pair_terminals() {
        let reference = |is_mutable| Type::BorrowedRef {
            lifetime: Some("'a".to_owned()),
            is_mutable,
            type_: Box::new(Type::Generic("T".to_owned())),
        };
        let shared = Type::Tuple(vec![reference(false), reference(false)]);
        let mixed = Type::Tuple(vec![reference(false), reference(true)]);
        assert!(matches!(
            BorrowedIteratorItem::classify(&shared),
            Some(BorrowedIteratorItem::Pair(_))
        ));
        assert!(BorrowedIteratorItem::classify(&mixed).is_none());
    }
}
