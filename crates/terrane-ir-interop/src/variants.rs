//! Rust enum layout, documented exhaustiveness, and owned payload conversions.

use std::collections::HashMap;

use rustdoc_types::{
    Attribute, Enum, GenericArg, GenericArgs, Id, Item, ItemEnum, ItemSummary, Type, VariantKind,
};

#[derive(Clone, Copy, Debug)]
pub enum Layout<'a> {
    Unit,
    Single(Option<Id>),
    Positional(&'a [Option<Id>]),
    Named { fields: &'a [Id], stripped: bool },
}

impl<'a> Layout<'a> {
    #[must_use]
    pub fn classify(kind: &'a VariantKind) -> Self {
        match kind {
            VariantKind::Plain => Self::Unit,
            VariantKind::Tuple(fields) => match fields.as_slice() {
                [field] => Self::Single(*field),
                fields => Self::Positional(fields),
            },
            VariantKind::Struct {
                fields,
                has_stripped_fields,
            } => Self::Named {
                fields,
                stripped: *has_stripped_fields,
            },
        }
    }

    pub fn fields(self) -> impl Iterator<Item = FieldSlot> + 'a {
        let len = match self {
            Self::Unit => 0,
            Self::Single(_) => 1,
            Self::Positional(fields) => fields.len(),
            Self::Named { fields, .. } => fields.len(),
        };
        (0..len).map(move |position| match self {
            Self::Unit => unreachable!("a unit variant has no fields"),
            Self::Single(id) => FieldSlot::Positional { position, id },
            Self::Positional(fields) => FieldSlot::Positional {
                position,
                id: fields[position],
            },
            Self::Named { fields, .. } => FieldSlot::Named(fields[position]),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub enum FieldSlot {
    Positional { position: usize, id: Option<Id> },
    Named(Id),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnavailableField {
    Stripped,
    MissingMetadata,
}

impl UnavailableField {
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            Self::Stripped => "payload enum variant field is stripped",
            Self::MissingMetadata => "payload enum variant field metadata is unavailable",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Field<'a> {
    pub name: Option<&'a str>,
    pub ty: &'a Type,
}

impl FieldSlot {
    /// Resolve a pattern or payload-record field. Preserve declaration order and
    /// the distinction between a missing named field and a stripped tuple slot.
    ///
    /// # Errors
    /// The field is stripped or its Rustdoc metadata is missing.
    pub fn resolve(self, index: &HashMap<Id, Item>) -> Result<Field<'_>, UnavailableField> {
        let item = match self {
            Self::Positional { id, .. } => id
                .and_then(|id| index.get(&id))
                .ok_or(UnavailableField::Stripped)?,
            Self::Named(id) => index
                .get(&id)
                .filter(|item| item.name.as_ref().is_some_and(|name| !name.is_empty()))
                .ok_or(UnavailableField::MissingMetadata)?,
        };
        let ItemEnum::StructField(ty) = &item.inner else {
            return Err(UnavailableField::MissingMetadata);
        };
        Ok(Field {
            name: item.name.as_deref(),
            ty,
        })
    }
}

/// A single-slot constructor/extractor does not need a field name. Unlike
/// pattern fields, an indexed ID with no field item is missing metadata.
///
/// # Errors
/// The slot is stripped or its Rustdoc field item is missing or of the wrong kind.
pub fn single_field(id: Option<Id>, index: &HashMap<Id, Item>) -> Result<&Type, UnavailableField> {
    let id = id.ok_or(UnavailableField::Stripped)?;
    match index.get(&id).map(|item| &item.inner) {
        Some(ItemEnum::StructField(ty)) => Ok(ty),
        _ => Err(UnavailableField::MissingMetadata),
    }
}

#[must_use]
pub fn exhaustive(enumeration: &Enum, attrs: &[Attribute]) -> bool {
    !enumeration.has_stripped_variants
        && !attrs
            .iter()
            .any(|attribute| matches!(attribute, Attribute::NonExhaustive))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scalar {
    String,
    Bytes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extraction {
    AsRef,
    Deref,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoundaryConversions {
    pub from_string: bool,
    pub from_bytes: bool,
    pub to_string: Option<Extraction>,
    pub to_bytes: Option<Extraction>,
}

impl BoundaryConversions {
    /// A variant takes string in preference to bytes when both edges exist.
    #[must_use]
    pub fn constructor(self) -> Option<Scalar> {
        if self.from_string {
            Some(Scalar::String)
        } else if self.from_bytes {
            Some(Scalar::Bytes)
        } else {
            None
        }
    }

    /// Prefer string over bytes; for a given target prefer AsRef over Deref.
    #[must_use]
    pub fn extraction(self) -> Option<(Scalar, Extraction)> {
        self.to_string
            .map(|edge| (Scalar::String, edge))
            .or_else(|| self.to_bytes.map(|edge| (Scalar::Bytes, edge)))
    }
}

fn scalar_view(ty: &Type) -> Option<Scalar> {
    match ty {
        Type::Primitive(name) if name == "str" => Some(Scalar::String),
        Type::Slice(item) if matches!(item.as_ref(), Type::Primitive(name) if name == "u8") => {
            Some(Scalar::Bytes)
        }
        _ => None,
    }
}

/// Recognize the concrete standard owned inputs used by native conversion impls.
#[must_use]
pub fn owned_scalar(ty: &Type, paths: &HashMap<Id, ItemSummary>) -> Option<Scalar> {
    let Type::ResolvedPath(path) = ty else {
        return None;
    };
    if let Some(summary) = paths
        .get(&path.id)
        .filter(|summary| !summary.path.is_empty())
    {
        return owned_scalar_at(
            summary.path.iter().flat_map(|part| part.split("::")),
            path.args.as_deref(),
        );
    }
    // Match the compiler's legacy fallback spelling when there is no resolved summary.
    if path.path.contains("crate::") {
        owned_scalar_at(
            path.path.replace("crate::", "").split("::"),
            path.args.as_deref(),
        )
    } else {
        owned_scalar_at(path.path.split("::"), path.args.as_deref())
    }
}

fn owned_scalar_at<'a>(
    owner: impl Iterator<Item = &'a str> + Clone,
    arguments: Option<&GenericArgs>,
) -> Option<Scalar> {
    if crate::standard::is_string_conversion_argument(owner.clone()) {
        Some(Scalar::String)
    } else if (crate::collections::Collection::from_path(owner.clone())
        == Some(crate::collections::Collection::Vec)
        || owner.eq(["std", "vec", "vec", "Vec"]))
        && matches!(arguments, Some(GenericArgs::AngleBracketed { args, .. })
            if matches!(args.as_slice(), [GenericArg::Type(Type::Primitive(name))]
                if crate::VectorSurface::from_primitive(Some(name)) == crate::VectorSurface::Bytes))
    {
        Some(Scalar::Bytes)
    } else {
        None
    }
}

/// Find the compiler's existing `From`, `AsRef` and `Deref::Target` evidence.
/// This inspects documented declarations, not arbitrary trait applicability at a use site.
#[must_use]
pub fn boundary_conversions(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
) -> BoundaryConversions {
    let mut result = BoundaryConversions::default();
    let Type::ResolvedPath(path) = ty else {
        return result;
    };
    let Some(item) = index.get(&path.id) else {
        return result;
    };
    let implementations = match &item.inner {
        ItemEnum::Struct(owner) => &owner.impls,
        ItemEnum::Enum(owner) => &owner.impls,
        _ => return result,
    };
    for id in implementations {
        let Some(Item {
            inner: ItemEnum::Impl(implementation),
            ..
        }) = index.get(id)
        else {
            continue;
        };
        let Some(trait_) = implementation.trait_.as_ref() else {
            continue;
        };
        let Some(summary) = paths.get(&trait_.id) else {
            continue;
        };
        let mut segments = summary.path.iter().flat_map(|part| part.split("::"));
        match (
            segments.next(),
            segments.next(),
            segments.next(),
            segments.next(),
        ) {
            (Some("core"), Some("convert"), Some(trait_name @ ("From" | "AsRef")), None) => {
                let Some(GenericArgs::AngleBracketed { args, .. }) = trait_.args.as_deref() else {
                    continue;
                };
                let [GenericArg::Type(argument)] = args.as_slice() else {
                    continue;
                };
                if trait_name == "From" {
                    match owned_scalar(argument, paths) {
                        Some(Scalar::String) => result.from_string = true,
                        Some(Scalar::Bytes) => result.from_bytes = true,
                        None => {}
                    }
                } else {
                    match scalar_view(argument) {
                        Some(Scalar::String) => result.to_string = Some(Extraction::AsRef),
                        Some(Scalar::Bytes) => result.to_bytes = Some(Extraction::AsRef),
                        None => {}
                    }
                }
            }
            (Some("core"), Some("ops"), Some("deref"), Some("Deref"))
                if segments.next().is_none() =>
            {
                for id in &implementation.items {
                    let Some(Item {
                        name: Some(name),
                        inner:
                            ItemEnum::AssocType {
                                type_: Some(target),
                                ..
                            },
                        ..
                    }) = index.get(id)
                    else {
                        continue;
                    };
                    if name == "Target" {
                        match scalar_view(target) {
                            Some(Scalar::String) => {
                                result.to_string.get_or_insert(Extraction::Deref);
                            }
                            Some(Scalar::Bytes) => {
                                result.to_bytes.get_or_insert(Extraction::Deref);
                            }
                            None => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_conversion_requires_one_native_octet_argument() {
        let args = |names: &[&str]| GenericArgs::AngleBracketed {
            args: names
                .iter()
                .map(|n| GenericArg::Type(Type::Primitive((*n).into())))
                .collect(),
            constraints: vec![],
        };
        for owner in ["alloc::vec::Vec", "std::vec::Vec", "std::vec::vec::Vec"] {
            assert_eq!(
                owned_scalar_at(owner.split("::"), Some(&args(&["u8"]))),
                Some(Scalar::Bytes)
            );
            for other in [&[][..], &["u16"], &["u8", "u8"]] {
                assert_eq!(owned_scalar_at(owner.split("::"), Some(&args(other))), None);
            }
        }
        assert_eq!(
            owned_scalar_at("user::Vec".split("::"), Some(&args(&["u8"]))),
            None
        );
        assert_eq!(owned_scalar_at("std::vec::Vec".split("::"), None), None);
    }

    #[test]
    fn string_edges_take_precedence_over_bytes_independently() {
        let conversions = BoundaryConversions {
            from_string: false,
            from_bytes: true,
            to_string: Some(Extraction::Deref),
            to_bytes: Some(Extraction::AsRef),
        };
        assert_eq!(conversions.constructor(), Some(Scalar::Bytes));
        assert_eq!(
            conversions.extraction(),
            Some((Scalar::String, Extraction::Deref))
        );
        let both = BoundaryConversions {
            from_string: true,
            ..conversions
        };
        assert_eq!(both.constructor(), Some(Scalar::String));
    }

    #[test]
    fn stripped_and_empty_tuple_variants_are_not_unit_variants() {
        let stripped = VariantKind::Tuple(vec![None]);
        assert!(matches!(Layout::classify(&stripped), Layout::Single(None)));
        let empty_tuple = VariantKind::Tuple(vec![]);
        assert!(matches!(
            Layout::classify(&empty_tuple),
            Layout::Positional([])
        ));
        assert!(matches!(
            Layout::classify(&VariantKind::Plain),
            Layout::Unit
        ));
        let index = HashMap::new();
        assert_eq!(
            single_field(None, &index).unwrap_err(),
            UnavailableField::Stripped
        );
        assert_eq!(
            single_field(Some(Id(0)), &index).unwrap_err(),
            UnavailableField::MissingMetadata
        );
        assert_eq!(
            FieldSlot::Positional {
                position: 0,
                id: Some(Id(0))
            }
            .resolve(&index)
            .unwrap_err(),
            UnavailableField::Stripped
        );
    }
}
