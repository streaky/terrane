//! Rustdoc trait identity, inherited declarations and selected method bodies.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::BuildHasher;

use rustdoc_types::{
    DynTrait, Function, GenericBound, Id, Impl, Item, ItemEnum, ItemSummary, Path, Trait, Type,
};

use crate::associated::{self, SlotError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    Send,
    Sync,
    Drop,
}

impl Capability {
    fn of(summary: &ItemSummary) -> Option<Self> {
        let mut path = summary.path.iter().map(String::as_str);
        let root = path.next()?;
        let module = path.next()?;
        let name = path.next()?;
        match (root, module, name, path.next(), path.next()) {
            ("core" | "std", "marker", "Send", None, None) => Some(Self::Send),
            ("core" | "std", "marker", "Sync", None, None) => Some(Self::Sync),
            ("core" | "std", "ops", "Drop", None, None)
            | ("core", "ops", "drop", Some("Drop"), None) => Some(Self::Drop),
            _ => None,
        }
    }
}

pub enum Supertrait<'a> {
    Capability(Capability, &'a ItemSummary),
    Declaration(&'a Path, &'a Trait),
}

#[must_use]
pub fn declaration(index: &HashMap<Id, Item, impl BuildHasher>, id: Id) -> Option<&Trait> {
    match &index.get(&id)?.inner {
        ItemEnum::Trait(trait_) => Some(trait_),
        _ => None,
    }
}

pub fn supertraits<'a>(
    trait_: &'a Trait,
    index: &'a HashMap<Id, Item, impl BuildHasher>,
    paths: &'a HashMap<Id, ItemSummary, impl BuildHasher>,
) -> impl Iterator<Item = Result<Supertrait<'a>, String>> {
    trait_.bounds.iter().map(move |bound| {
        let GenericBound::TraitBound { trait_, .. } = bound else {
            return Err("trait has a non-trait supertrait".to_owned());
        };
        let summary = paths
            .get(&trait_.id)
            .ok_or_else(|| "trait has an unresolved supertrait".to_owned())?;
        if let Some(capability) = Capability::of(summary) {
            return Ok(Supertrait::Capability(capability, summary));
        }
        let parent = declaration(index, trait_.id).ok_or_else(|| {
            format!(
                "supertrait `{}` does not resolve to a trait",
                summary.path.join("::")
            )
        })?;
        Ok(Supertrait::Declaration(trait_, parent))
    })
}

pub enum Member<'a> {
    Associated(Result<&'a [GenericBound], SlotError>),
    Method(&'a Function),
    Other,
}

impl<'a> Member<'a> {
    #[must_use]
    pub fn of(item: &'a Item) -> Self {
        if let Some(slot) = associated::slot(&item.inner) {
            Self::Associated(slot)
        } else if let ItemEnum::Function(function) = &item.inner {
            Self::Method(function)
        } else {
            Self::Other
        }
    }
}

/// Iterate a trait's own members, including missing entries so producers can
/// decide whether an incomplete declaration is fatal.
pub fn members<'a>(
    trait_: &'a Trait,
    index: &'a HashMap<Id, Item, impl BuildHasher>,
) -> impl Iterator<Item = Option<&'a Item>> {
    trait_.items.iter().map(|id| index.get(id))
}

/// Classify the declaration independently of the nominal owner receiving the
/// method. Only the compiler decides how to adapt a provided native signature.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InterfaceMethod {
    Required,
    Provided,
    ProvidedWithWherePredicates,
    ProvidedAssociatedFunction,
    RequiredAssociatedFunction,
}

impl InterfaceMethod {
    #[must_use]
    pub fn of(function: &Function) -> Self {
        if function.has_body && !function.generics.where_predicates.is_empty() {
            return Self::ProvidedWithWherePredicates;
        }
        let receiver = function
            .sig
            .inputs
            .first()
            .is_some_and(|(name, _)| name == "self");
        match (function.has_body, receiver) {
            (true, true) => Self::Provided,
            (false, true) => Self::Required,
            (true, false) => Self::ProvidedAssociatedFunction,
            (false, false) => Self::RequiredAssociatedFunction,
        }
    }

    #[must_use]
    pub const fn is_provided(self) -> bool {
        matches!(
            self,
            Self::Provided | Self::ProvidedAssociatedFunction | Self::ProvidedWithWherePredicates
        )
    }
}

/// Defaults belong to the trait whose impl rustdoc is describing, not to a
/// same-named method on some other trait. An explicit declaration shadows it.
pub fn provided_methods<'a>(
    implementation: &'a Impl,
    trait_: &'a Trait,
    index: &'a HashMap<Id, Item, impl BuildHasher>,
) -> impl Iterator<Item = Id> + 'a {
    implementation.provided_trait_methods.iter().filter_map(move |name| {
        if implementation.items.iter().any(|id| {
            index.get(id).is_some_and(|item| item.name.as_deref() == Some(name))
        }) {
            return None;
        }
        trait_.items.iter().copied().find(|id| {
            index.get(id).is_some_and(|item| {
                item.name.as_deref() == Some(name)
                    && matches!(Member::of(item), Member::Method(function) if InterfaceMethod::of(function).is_provided())
            })
        })
    })
}

/// Look up a member only in this declaration, not in potentially unrelated
/// impls or other traits that happen to export the same operation name.
#[must_use]
pub fn named_member<'a>(
    trait_: &Trait,
    index: &'a HashMap<Id, Item, impl BuildHasher>,
    name: &str,
) -> Option<&'a Item> {
    trait_.items.iter().find_map(|id| {
        index
            .get(id)
            .filter(|item| item.name.as_deref() == Some(name))
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MethodSource {
    Default,
    Explicit,
}

/// For a foreign trait, an explicit impl may be usable through its defining
/// declaration even when its signature in the implementing document is not.
#[must_use]
pub fn impl_method_sources<'a>(
    implementation: &'a Impl,
    index: &'a HashMap<Id, Item, impl BuildHasher>,
    include_defaults: bool,
) -> BTreeMap<&'a str, MethodSource> {
    let mut methods = BTreeMap::new();
    if include_defaults {
        methods.extend(
            implementation
                .provided_trait_methods
                .iter()
                .map(|name| (name.as_str(), MethodSource::Default)),
        );
    }
    methods.extend(implementation.items.iter().filter_map(|id| {
        let item = index.get(id)?;
        match Member::of(item) {
            Member::Method(_) => Some((item.name.as_deref()?, MethodSource::Explicit)),
            _ => None,
        }
    }));
    methods
}

#[must_use]
pub fn implementation_trait<'a>(
    trait_: &Path,
    paths: &'a HashMap<Id, ItemSummary, impl BuildHasher>,
) -> Option<&'a ItemSummary> {
    paths
        .get(&trait_.id)
        .filter(|summary| !summary.path.is_empty())
}

/// Negative and synthesized impls can be capability evidence, but cannot
/// contribute ordinary callable members.
#[must_use]
pub const fn is_explicit_impl(implementation: &Impl) -> bool {
    !implementation.is_negative && !implementation.is_synthetic
}

/// Method declarations can attach through references or transparent aliases
/// to a nominal Self, or start from a symbolic Self that native selection will
/// resolve later. A non-nominal Self found via a trait argument is not an
/// operation on that argument's owner.
#[must_use]
pub fn has_nominal_self(
    implementation: &Impl,
    index: &HashMap<Id, Item, impl BuildHasher>,
) -> bool {
    let mut ty = &implementation.for_;
    let mut visited = BTreeSet::new();
    loop {
        match ty {
            Type::BorrowedRef { type_, .. } => ty = type_,
            Type::ResolvedPath(path) => match index.get(&path.id).map(|item| &item.inner) {
                Some(ItemEnum::TypeAlias(alias)) => {
                    if !visited.insert(path.id) {
                        return false;
                    }
                    ty = &alias.type_;
                }
                _ => return true,
            },
            Type::Generic(_) | Type::QualifiedPath { .. } => return true,
            _ => return false,
        }
    }
}

/// Rustdoc lists impl records by trait identity, not the leaf name or the
/// source spelling. Observation here does not prove applicability to an
/// owner application, and may include synthetic auto-trait evidence.
pub fn declared_impls_of<'a>(
    impls: &'a [Id],
    index: &'a HashMap<Id, Item, impl BuildHasher>,
    paths: &'a HashMap<Id, ItemSummary, impl BuildHasher>,
    expected: &'a str,
) -> impl Iterator<Item = &'a Impl> + 'a {
    impls.iter().filter_map(move |id| {
        let ItemEnum::Impl(implementation) = &index.get(id)?.inner else {
            return None;
        };
        let identity = implementation_trait(implementation.trait_.as_ref()?, paths)?;
        identity
            .path
            .iter()
            .map(String::as_str)
            .eq(expected.split("::"))
            .then_some(implementation)
    })
}

/// Only an explicitly defined, concrete, local trait impl may extend a
/// nominal owner in a different document.
#[must_use]
pub fn local_trait_for_foreign_owner<'a>(
    item: &'a Item,
    paths: &'a HashMap<Id, ItemSummary, impl BuildHasher>,
    local_crate: u32,
) -> Option<(&'a Impl, &'a ItemSummary)> {
    let ItemEnum::Impl(implementation) = &item.inner else {
        return None;
    };
    if item.crate_id != local_crate
        || !is_explicit_impl(implementation)
        || implementation.blanket_impl.is_some()
    {
        return None;
    }
    let Type::ResolvedPath(owner) = &implementation.for_ else {
        return None;
    };
    let owner = paths
        .get(&owner.id)
        .filter(|summary| summary.crate_id != local_crate)?;
    paths
        .get(&implementation.trait_.as_ref()?.id)
        .filter(|summary| summary.crate_id == local_crate)?;
    Some((implementation, owner))
}

pub struct Object<'a> {
    pub principal: &'a Path,
    pub declaration: &'a Trait,
    pub auto_traits: Vec<String>,
}

/// A stored trait object's explicit outlives bound belongs to the declared
/// object, independently of loans made to its methods or callbacks.
///
/// # Errors
/// Rejects a non-static object lifetime at an owning boundary.
pub fn require_owned_object_lifetime(object: &DynTrait) -> Result<(), String> {
    if object
        .lifetime
        .as_deref()
        .is_some_and(|lifetime| !crate::callback::is_static(lifetime))
    {
        return Err("borrowed trait objects cannot cross an owning projected boundary".to_owned());
    }
    Ok(())
}

/// Native identity only. Producer-specific signature and exact associated
/// binding validation follows principal selection. Callback carriers use their
/// separate invocation policy before reaching this path.
///
/// # Errors
/// Rejects non-static object lifetimes, higher-ranked object bounds, and
/// principal selections that do not resolve to exactly one trait declaration.
pub fn object<'a>(
    object: &'a DynTrait,
    index: &'a HashMap<Id, Item, impl BuildHasher>,
    paths: &HashMap<Id, ItemSummary, impl BuildHasher>,
) -> Result<Object<'a>, String> {
    require_owned_object_lifetime(object)?;
    let mut principal = None;
    let mut multiple = false;
    let mut auto_traits = Vec::new();
    for bound in &object.traits {
        if !bound.generic_params.is_empty() {
            return Err("higher-ranked interface bound is not projectable".to_owned());
        }
        let marker = paths.get(&bound.trait_.id).filter(|summary| {
            matches!(
                Capability::of(summary),
                Some(Capability::Send | Capability::Sync)
            )
        });
        if let Some(marker) = marker {
            auto_traits.push(marker.path.join("::"));
            // The compiler's generic-bound selector only disregards canonical
            // core auto traits; retain that admission rule for objects too.
            if marker.path.first().is_some_and(|root| root == "core") {
                continue;
            }
        }
        multiple |= principal.replace(&bound.trait_).is_some();
    }
    let principal = principal
        .filter(|_| !multiple)
        .ok_or_else(|| "generic input requires one projectable interface bound".to_owned())?;
    let declaration = declaration(index, principal.id)
        .ok_or_else(|| "generic input has an unresolved interface bound".to_owned())?;
    auto_traits.sort();
    auto_traits.dedup();
    Ok(Object {
        principal,
        declaration,
        auto_traits,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::item;
    use rustdoc_types::{Generics, TypeAlias};

    #[test]
    fn cyclic_aliases_are_not_nominal_self_types() {
        let named = |id| {
            Type::ResolvedPath(Path {
                path: "Alias".into(),
                id,
                args: None,
            })
        };
        let borrowed = |ty| Type::BorrowedRef {
            lifetime: None,
            is_mutable: false,
            type_: Box::new(ty),
        };
        let generics = || Generics {
            params: vec![],
            where_predicates: vec![],
        };
        let alias = |id, type_| {
            item(
                id,
                "Alias",
                ItemEnum::TypeAlias(TypeAlias {
                    type_,
                    generics: generics(),
                }),
            )
        };
        let (first, second, nominal) = (Id(0), Id(1), Id(2));
        let implementation = Impl {
            is_unsafe: false,
            generics: generics(),
            provided_trait_methods: vec![],
            trait_: None,
            for_: named(first),
            items: vec![],
            is_negative: false,
            is_synthetic: false,
            blanket_impl: None,
        };
        let mut index = HashMap::from([
            (first, alias(first, borrowed(named(second)))),
            (second, alias(second, named(nominal))),
        ]);
        assert!(has_nominal_self(&implementation, &index));

        index.insert(second, alias(second, named(first)));
        assert!(!has_nominal_self(&implementation, &index));

        index.insert(first, alias(first, named(first)));
        assert!(!has_nominal_self(&implementation, &index));
    }
}
