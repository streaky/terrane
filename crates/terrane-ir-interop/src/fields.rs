//! Native struct field identity and descriptor policies. A native slot is not
//! a decision about how a particular caller may read, lend, or move its value.

use std::{collections::HashMap, hash::BuildHasher};

use rustdoc_types::{
    Abi, Attribute, Function, FunctionHeader, FunctionSignature, GenericArg, GenericArgs,
    GenericParamDefKind, Id, Item, ItemEnum, ItemSummary, Path, Struct, StructKind, Type,
};

use crate::scalar::Primitive;
use crate::{
    collections::{Collection, Order, Payload, require_homogeneous_tuple},
    views::type_contains_lifetime_argument,
};

#[derive(Clone, Copy)]
pub struct FieldSlot {
    pub id: Option<Id>,
    pub ordinal: Option<usize>,
}

impl FieldSlot {
    /// Ordinal labels are tied to the native position, not projection order.
    #[must_use]
    pub fn ordinal_name(self) -> Option<String> {
        self.ordinal.map(|ordinal| format!("n{ordinal}"))
    }
}

/// Enumerate native slots without packing away omitted tuple fields.
pub fn struct_field_slots(kind: &StructKind) -> impl Iterator<Item = FieldSlot> + '_ {
    let (named, ordinal) = match kind {
        StructKind::Plain { fields, .. } => (fields.as_slice(), &[][..]),
        StructKind::Tuple(fields) => (&[][..], fields.as_slice()),
        StructKind::Unit => (&[][..], &[][..]),
    };
    named
        .iter()
        .copied()
        .map(|id| FieldSlot {
            id: Some(id),
            ordinal: None,
        })
        .chain(
            ordinal
                .iter()
                .copied()
                .enumerate()
                .map(|(ordinal, id)| FieldSlot {
                    id,
                    ordinal: Some(ordinal),
                }),
        )
}

/// An owned public descriptor must expose every native field, not just a
/// compacted public subset. The visible slots can still be recognized separately.
///
/// # Errors
/// Returns an error if a native field was stripped or its tuple slot is hidden.
pub fn require_complete_struct_fields(kind: &StructKind) -> Result<(), &'static str> {
    match kind {
        StructKind::Tuple(fields) if fields.iter().any(Option::is_none) => {
            Err("tuple struct has private or hidden fields")
        }
        StructKind::Plain {
            has_stripped_fields: true,
            ..
        } => Err("struct has private or hidden fields"),
        _ => Ok(()),
    }
}

#[must_use]
pub fn can_construct_record(attributes: &[Attribute]) -> bool {
    !attributes.contains(&Attribute::NonExhaustive)
}

#[must_use]
pub fn record_has_lifetime(structure: &Struct) -> bool {
    structure
        .generics
        .params
        .iter()
        .any(|parameter| matches!(parameter.kind, GenericParamDefKind::Lifetime { .. }))
}

/// Recover the constructor signature from the native declarations, not the
/// already converted backing types. The caller supplies the facade's order
/// and names; substitution and validation still happen at the call site.
///
/// # Errors
/// Returns an error when there are no payload fields or a selected field has
/// no matching Rustdoc declaration.
pub fn constructor_signature<'a>(
    structure: &Struct,
    fields: impl Iterator<Item = (&'a str, &'a str)>,
    index: &HashMap<Id, Item, impl BuildHasher>,
) -> Result<Function, String> {
    let inputs = fields
        .map(|(name, rust_name)| {
            struct_field_slots(&structure.kind)
                .filter_map(|slot| index.get(&slot.id?))
                .find_map(|item| match &item.inner {
                    ItemEnum::StructField(ty) if item.name.as_deref() == Some(rust_name) => {
                        Some((name.to_owned(), ty.clone()))
                    }
                    _ => None,
                })
                .ok_or_else(|| format!("native constructor field `{name}` has no declaration"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if inputs.is_empty() {
        return Err("native generic constructor requires public payload fields".to_owned());
    }
    Ok(Function {
        sig: FunctionSignature {
            inputs,
            output: Some(Type::Generic("Self".to_owned())),
            is_c_variadic: false,
        },
        generics: structure.generics.clone(),
        header: FunctionHeader {
            is_const: false,
            is_unsafe: false,
            is_async: false,
            abi: Abi::Rust,
        },
        has_body: false,
        default_unstable: None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldInteger {
    FixedWidth(&'static str),
    TargetSized,
}

impl FieldInteger {
    /// Unlike adaptive arguments, a fixed-width field has a declared width.
    /// Target-sized fields keep their native identity and checked int facade.
    #[must_use]
    pub fn classify(native: &str) -> Option<Self> {
        Self::from_primitive(Primitive::classify(native)?)
    }

    fn from_primitive(primitive: Primitive) -> Option<Self> {
        match primitive {
            Primitive::PointerInteger => Some(Self::TargetSized),
            Primitive::Signed64 => Some(Self::FixedWidth("int")),
            primitive => primitive.fixed_integer_spelling().map(Self::FixedWidth),
        }
    }
}

/// The actual scalar representation of a public native field. Conversion of a
/// proposed source value (including its range or literal value) is separate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldScalar {
    Integer(FieldInteger),
    Signed64,
    Float32,
    Float64,
    UnicodeScalar,
}

impl FieldScalar {
    #[must_use]
    pub fn classify(native: &str) -> Option<Self> {
        match Primitive::classify(native)? {
            Primitive::Char => Some(Self::UnicodeScalar),
            Primitive::Float32 => Some(Self::Float32),
            Primitive::Float64 => Some(Self::Float64),
            Primitive::Signed64 => Some(Self::Signed64),
            primitive => FieldInteger::from_primitive(primitive).map(Self::Integer),
        }
    }
}

/// A descriptor Option owns exactly one type entry. The caller resolves the
/// owner according to its descriptor policy before inspecting its payload.
#[must_use]
pub fn optional_descriptor_payload(args: Option<&GenericArgs>) -> Option<&Type> {
    let Some(GenericArgs::AngleBracketed { args, .. }) = args else {
        return None;
    };
    let mut types = args.iter().filter_map(|arg| match arg {
        GenericArg::Type(ty) => Some(ty),
        _ => None,
    });
    let inner = types.next()?;
    types.next().is_none().then_some(inner)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DescriptorOwner {
    Optional,
    Collection(Collection),
    OsStr,
    Native,
}

impl DescriptorOwner {
    /// Compiler descriptors historically admit these carriers by leaf name.
    /// Other consumers can require standard Rustdoc owner identity instead.
    #[must_use]
    pub fn compiler(canonical: &str) -> Self {
        if matches!(canonical, "std::ffi::OsStr" | "std::ffi::os_str::OsStr") {
            return Self::OsStr;
        }
        match canonical.rsplit("::").next().unwrap_or(canonical) {
            "Option" => Self::Optional,
            "Vec" => Self::Collection(Collection::Vec),
            "HashMap" => Self::Collection(Collection::Map(Order::Unordered)),
            "BTreeMap" => Self::Collection(Collection::Map(Order::Ordered)),
            _ => Self::Native,
        }
    }
}

/// Independently owned native leaves require Clone or Copy when rebuilding
/// from a shared descriptor, even if another field is a loan.
#[derive(Clone, Copy)]
pub struct NativeFieldCapabilities {
    pub copyable: bool,
    pub cloneable: bool,
}

#[must_use]
pub fn native_field_capabilities(
    canonical: &str,
    id: Id,
    index: &HashMap<Id, Item, impl BuildHasher>,
    paths: &HashMap<Id, ItemSummary, impl BuildHasher>,
) -> NativeFieldCapabilities {
    // Standard-library contracts still apply to external summaries.
    let known_copy = matches!(canonical, "core::time::Duration" | "std::time::Duration");
    let known_clone = known_copy
        || matches!(
            canonical,
            "std::path::PathBuf" | "std::ffi::OsString" | "std::ffi::os_str::OsString"
        );
    let impls = match index.get(&id).map(|item| &item.inner) {
        Some(ItemEnum::Struct(owner)) => owner.impls.as_slice(),
        Some(ItemEnum::Enum(owner)) => owner.impls.as_slice(),
        _ => &[],
    };
    let implements = |expected: &str| {
        impls.iter().any(|id| {
            let Some(ItemEnum::Impl(implementation)) = index.get(id).map(|item| &item.inner) else {
                return false;
            };
            implementation
                .trait_
                .as_ref()
                .and_then(|trait_| paths.get(&trait_.id))
                .is_some_and(|item| {
                    item.path
                        .iter()
                        .map(String::as_str)
                        .eq(expected.split("::"))
                })
        })
    };
    NativeFieldCapabilities {
        copyable: known_copy || implements("core::marker::Copy"),
        cloneable: known_clone || implements("core::clone::Clone"),
    }
}

pub enum DescriptorNode<T, O> {
    Leaf(Option<O>),
    StringBorrow,
    OsStrBorrow,
    SliceBorrow(T),
    Tuple(Vec<T>),
    Optional(T),
    Sequence(T),
    Mapping { key: T, value: T, order: Order },
}

/// Keep recursion and admission shared while allowing each producer to use its
/// own leaf types, backing carriers and path identities.
pub trait DescriptorProjection<'native> {
    type Value;
    type Owner;

    fn owner(&self, path: &Path) -> (DescriptorOwner, Self::Owner);
    /// Materialize a native leaf or a container with already projected children.
    ///
    /// # Errors
    /// Returns an error if the producer cannot represent the selected backing.
    fn project(
        &self,
        native: &'native Type,
        node: DescriptorNode<Self::Value, Self::Owner>,
    ) -> Result<Self::Value, String>;
    fn backing_equal(&self, left: &Self::Value, right: &Self::Value) -> bool;
    fn is_optional_or_unit(&self, value: &Self::Value) -> bool;
}

/// Project a native field and its nested backing recipe.
///
/// # Errors
/// Returns an error for unsupported loans, incompatible tuple backing,
/// indistinguishable absence states, or types the producer cannot project.
pub fn project_descriptor<'native, P: DescriptorProjection<'native>>(
    native: &'native Type,
    projection: &P,
) -> Result<P::Value, String> {
    let recurse = |inner: &'native Type| project_descriptor(inner, projection);
    let node = match native {
        Type::BorrowedRef {
            is_mutable: true, ..
        } => return Err("mutable borrowed fields have no owned descriptor conversion".to_owned()),
        Type::BorrowedRef {
            lifetime, type_, ..
        } => {
            if lifetime
                .as_deref()
                .is_some_and(|lifetime| lifetime.trim_start_matches('\'') == "static")
            {
                return Err(
                    "static borrowed fields cannot be reconstructed from local backing storage"
                        .to_owned(),
                );
            }
            match type_.as_ref() {
                Type::Primitive(name) if name == "str" => DescriptorNode::StringBorrow,
                Type::ResolvedPath(path) if projection.owner(path).0 == DescriptorOwner::OsStr => {
                    DescriptorNode::OsStrBorrow
                }
                Type::Slice(item)
                    if !type_contains_lifetime_argument(item)
                        && !matches!(item.as_ref(), Type::BorrowedRef { .. }) =>
                {
                    DescriptorNode::SliceBorrow(recurse(item)?)
                }
                _ => return Err("borrowed field has no stable owned backing conversion".to_owned()),
            }
        }
        Type::Tuple(items) if !items.is_empty() => {
            let fields = items.iter().map(recurse).collect::<Result<Vec<_>, _>>()?;
            let equal = |left: &P::Value, right: &P::Value| projection.backing_equal(left, right);
            require_homogeneous_tuple(fields.iter().map(|field| Comparable(&equal, field)))?;
            DescriptorNode::Tuple(fields)
        }
        Type::ResolvedPath(path) => {
            let args = path.args.as_deref();
            let (owner, identity) = projection.owner(path);
            match owner {
                DescriptorOwner::Optional => {
                    let Some(inner) = optional_descriptor_payload(args) else {
                        return projection.project(native, nominal_leaf(native, identity)?);
                    };
                    let item = recurse(inner)?;
                    if projection.is_optional_or_unit(&item) {
                        return Err("nested optional carriers have no distinct Terrane value representation".to_owned());
                    }
                    DescriptorNode::Optional(item)
                }
                DescriptorOwner::Collection(collection) => {
                    match collection.descriptor_payload(args) {
                        Some(Payload::List(item)) => DescriptorNode::Sequence(recurse(item)?),
                        Some(Payload::Map(key, value, order)) => DescriptorNode::Mapping {
                            key: recurse(key)?,
                            value: recurse(value)?,
                            order,
                        },
                        _ => nominal_leaf(native, identity)?,
                    }
                }
                _ => nominal_leaf(native, identity)?,
            }
        }
        _ if !type_contains_lifetime_argument(native) => DescriptorNode::Leaf(None),
        _ => return Err("field has no recursive owned conversion".to_owned()),
    };
    projection.project(native, node)
}

fn nominal_leaf<T, O>(native: &Type, identity: O) -> Result<DescriptorNode<T, O>, String> {
    if type_contains_lifetime_argument(native) {
        Err("lifetime-bearing native field has no recursive owned conversion".to_owned())
    } else {
        Ok(DescriptorNode::Leaf(Some(identity)))
    }
}

struct Comparable<'a, T, F>(&'a F, &'a T);

impl<T, F: Fn(&T, &T) -> bool> PartialEq for Comparable<'_, T, F> {
    fn eq(&self, other: &Self) -> bool {
        self.0(self.1, other.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_tuple_slot_does_not_renumber_visible_fields() {
        let kind = StructKind::Tuple(vec![Some(Id(1)), None, Some(Id(3))]);
        assert!(require_complete_struct_fields(&kind).is_err());
        let names: Vec<_> = struct_field_slots(&kind)
            .filter_map(|slot| Some((slot.id?, slot.ordinal_name()?)))
            .collect();
        assert_eq!(names, [(Id(1), "n0".to_owned()), (Id(3), "n2".to_owned())]);
    }
}
