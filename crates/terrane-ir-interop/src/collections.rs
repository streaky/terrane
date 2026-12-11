//! Native collection families, payload boundaries, and tuple admission.

use rustdoc_types::{GenericArg, GenericArgs, Type};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Ordered,
    Unordered,
}

impl Order {
    #[must_use]
    pub const fn is_ordered(self) -> bool {
        matches!(self, Self::Ordered)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collection {
    Vec,
    Map(Order),
    Set(Order),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Payload<'a> {
    List(&'a Type),
    Map(&'a Type, &'a Type, Order),
    Set(&'a Type, Order),
}

impl Collection {
    /// The identity must already be resolved, not the spelling of an import.
    #[must_use]
    pub fn from_path<'a>(path: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        let mut parts = path.into_iter();
        let collection = match (parts.next()?, parts.next()?, parts.next()?) {
            ("std" | "alloc", "vec", "Vec") => Some(Self::Vec),
            ("std", "collections", "HashMap") => Some(Self::Map(Order::Unordered)),
            ("std", "collections", "HashSet") => Some(Self::Set(Order::Unordered)),
            ("alloc", "collections", "BTreeMap") => Some(Self::Map(Order::Ordered)),
            ("alloc", "collections", "BTreeSet") => Some(Self::Set(Order::Ordered)),
            ("std", "collections", "hash") => match (parts.next()?, parts.next()?) {
                ("map", "HashMap") => Some(Self::Map(Order::Unordered)),
                ("set", "HashSet") => Some(Self::Set(Order::Unordered)),
                _ => None,
            },
            ("alloc", "collections", "btree") => match (parts.next()?, parts.next()?) {
                ("map", "BTreeMap") => Some(Self::Map(Order::Ordered)),
                ("set", "BTreeSet") => Some(Self::Set(Order::Ordered)),
                _ => None,
            },
            _ => None,
        }?;
        parts.next().is_none().then_some(collection)
    }

    /// Value projection historically consumes the first type entry for Vec and
    /// set owners (which can also have an allocator/hasher); maps require two.
    ///
    /// # Errors
    ///
    /// Returns an error if a map does not have exactly two type arguments,
    /// or if a vector or set has no element type.
    pub fn value_payload<'a>(self, types: &[&'a Type]) -> Result<Payload<'a>, &'static str> {
        match (self, types) {
            (Self::Map(order), [key, value]) => Ok(Payload::Map(key, value, order)),
            (Self::Map(_), _) => Err("map type does not have exactly two type arguments"),
            (Self::Vec, [element, ..]) => Ok(Payload::List(element)),
            (Self::Set(order), [element, ..]) => Ok(Payload::Set(element, order)),
            (Self::Vec, []) => Err("Vec has no item type"),
            (Self::Set(_), []) => Err("set has no item type"),
        }
    }

    /// Unlike value projection, field reconstruction requires an exact number
    /// of type entries but ignores non-type entries as before.
    #[must_use]
    pub fn descriptor_payload(self, args: Option<&GenericArgs>) -> Option<Payload<'_>> {
        let Some(GenericArgs::AngleBracketed { args, .. }) = args else {
            return None;
        };
        self.exact_payload(args.iter().filter_map(|arg| match arg {
            GenericArg::Type(value) => Some(value),
            _ => None,
        }))
    }

    /// Standalone signatures have to account for every native argument.
    #[must_use]
    pub fn interface_payload(self, args: &[GenericArg]) -> Option<Payload<'_>> {
        match (self, args) {
            (Self::Map(order), [GenericArg::Type(key), GenericArg::Type(value)]) => {
                Some(Payload::Map(key, value, order))
            }
            (Self::Vec, [GenericArg::Type(element)]) => Some(Payload::List(element)),
            (Self::Set(order), [GenericArg::Type(element)]) => Some(Payload::Set(element, order)),
            _ => None,
        }
    }

    fn exact_payload<'a>(self, mut types: impl Iterator<Item = &'a Type>) -> Option<Payload<'a>> {
        match (self, types.next(), types.next(), types.next()) {
            (Self::Map(order), Some(key), Some(value), None) => {
                Some(Payload::Map(key, value, order))
            }
            (Self::Vec, Some(element), None, None) => Some(Payload::List(element)),
            (Self::Set(order), Some(element), None, None) => Some(Payload::Set(element, order)),
            _ => None,
        }
    }

    /// # Errors
    ///
    /// Returns an error if a map key or set item is not a Terrane scalar.
    pub fn require_scalar_key_or_item(self, scalar: bool) -> Result<(), &'static str> {
        match self {
            Self::Map(_) if !scalar => Err("map key is not a Terrane scalar"),
            Self::Set(_) if !scalar => Err("set item is not a Terrane scalar"),
            _ => Ok(()),
        }
    }

    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Vec => "Vec list",
            Self::Map(Order::Ordered) => "ordered BTreeMap",
            Self::Map(Order::Unordered) => "unordered HashMap",
            Self::Set(Order::Ordered) => "ordered BTreeSet",
            Self::Set(Order::Unordered) => "unordered HashSet",
        }
    }
}

/// Compiler impl-head matching also accepts the Rust spellings produced by its
/// rendering/descriptor paths. Unknown constructors still compare by identity.
#[must_use]
pub fn same_constructor(pattern: &str, concrete: &str) -> bool {
    fn identify(path: &str) -> (&str, Option<Collection>) {
        let name = path.split('<').next().unwrap_or(path);
        let collection = match name {
            "Vec" => Some(Collection::Vec),
            "std::collections::BTreeMap" => Some(Collection::Map(Order::Ordered)),
            "std::collections::BTreeSet" => Some(Collection::Set(Order::Ordered)),
            _ => Collection::from_path(name.split("::")),
        };
        (name, collection)
    }
    let (pattern, pattern_collection) = identify(pattern);
    let (concrete, concrete_collection) = identify(concrete);
    match (pattern_collection, concrete_collection) {
        (Some(pattern), Some(concrete)) => pattern == concrete,
        _ => pattern == concrete,
    }
}

/// An unsupported structural tuple still has a native arity; unit is distinct.
#[must_use]
pub fn tuple_description(arity: usize) -> String {
    if arity == 0 {
        "nested Rust unit".to_owned()
    } else {
        format!("Rust tuple of arity {arity}")
    }
}

/// The Terrane compiler's tuple accepts one projected element type at every
/// position. Compare projected values, not native spelling or field recipes.
///
/// # Errors
///
/// Returns an error if the projected types are not all equal.
pub fn require_homogeneous_tuple<T: PartialEq>(
    mut items: impl Iterator<Item = T>,
) -> Result<(), &'static str> {
    if let Some(first) = items.next()
        && items.any(|item| item != first)
    {
        return Err("heterogeneous tuple has no Terrane tuple representation");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impl_head_keeps_collection_constructor_and_order() {
        assert!(same_constructor("Vec<T>", "alloc::vec::Vec<i64>"));
        assert!(same_constructor(
            "std::collections::BTreeMap<String, T>",
            "alloc::collections::btree::map::BTreeMap<String, i64>",
        ));
        assert!(same_constructor(
            "std::collections::BTreeSet<T>",
            "alloc::collections::btree::set::BTreeSet<i64>",
        ));
        assert!(!same_constructor(
            "std::collections::BTreeMap<String, T>",
            "std::collections::hash::map::HashMap<String, i64>",
        ));
        assert!(!same_constructor("alloc::vec::Vec<T>", "local::Vec<i64>"));
    }
}
