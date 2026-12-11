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
pub fn single_field(
    id: Option<Id>,
    index: &HashMap<Id, Item, impl std::hash::BuildHasher>,
) -> Result<&Type, UnavailableField> {
    let id = id.ok_or(UnavailableField::Stripped)?;
    match index.get(&id).map(|item| &item.inner) {
        Some(ItemEnum::StructField(ty)) => Ok(ty),
        _ => Err(UnavailableField::MissingMetadata),
    }
}

/// Every variant must be documented and the enum must allow exhaustive matching.
#[must_use]
pub fn exhaustive(
    enumeration: &Enum,
    attrs: &[Attribute],
    index: &HashMap<Id, Item, impl std::hash::BuildHasher>,
) -> bool {
    !enumeration.has_stripped_variants
        && !attrs
            .iter()
            .any(|attribute| matches!(attribute, Attribute::NonExhaustive))
        && documented_variants(enumeration, index).count() == enumeration.variants.len()
}

/// Retain native variant identity, declaration order and field layout together.
pub fn documented_variants<'a>(
    enumeration: &'a Enum,
    index: &'a HashMap<Id, Item, impl std::hash::BuildHasher + 'a>,
) -> impl Iterator<Item = (&'a Item, &'a str, Layout<'a>)> + 'a {
    enumeration.variants.iter().filter_map(move |id| {
        let item = index.get(id)?;
        if crate::public_bindings::is_doc_hidden(item) {
            return None;
        }
        let ItemEnum::Variant(variant) = &item.inner else {
            return None;
        };
        Some((item, item.name.as_deref()?, Layout::classify(&variant.kind)))
    })
}

/// Enum value equality requires native `PartialEq` evidence, not unit variants
/// or a numeric discriminant.
#[must_use]
pub fn is_comparable(
    enumeration: &Enum,
    index: &HashMap<Id, Item, impl std::hash::BuildHasher>,
    paths: &HashMap<Id, ItemSummary, impl std::hash::BuildHasher>,
) -> bool {
    crate::traits::declared_impls_of(&enumeration.impls, index, paths, "core::cmp::PartialEq")
        .next()
        .is_some()
}

/// Preserve the compiler's declaration-time Copy fallback for non-generic
/// enums. Exact capability probes for a selected value still belong to core.
#[must_use]
pub fn is_copyable(
    enumeration: &Enum,
    index: &HashMap<Id, Item, impl std::hash::BuildHasher>,
    paths: &HashMap<Id, ItemSummary, impl std::hash::BuildHasher>,
) -> bool {
    !enumeration.generics.params.iter().any(|parameter| {
        matches!(
            parameter.kind,
            rustdoc_types::GenericParamDefKind::Type { .. }
        )
    }) && crate::traits::declared_impls_of(&enumeration.impls, index, paths, "core::marker::Copy")
        .next()
        .is_some()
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

    /// Prefer string over bytes; for a given target prefer `AsRef` over `Deref`.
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
pub fn owned_scalar(
    ty: &Type,
    paths: &HashMap<Id, ItemSummary, impl std::hash::BuildHasher>,
) -> Option<Scalar> {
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
    index: &HashMap<Id, Item, impl std::hash::BuildHasher>,
    paths: &HashMap<Id, ItemSummary, impl std::hash::BuildHasher>,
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
        if let Some(source) = crate::public_bindings::NativeFrom::argument(trait_, summary) {
            match owned_scalar(source, paths) {
                Some(Scalar::String) => result.from_string = true,
                Some(Scalar::Bytes) => result.from_bytes = true,
                None => {}
            }
            continue;
        }
        let mut segments = summary.path.iter().flat_map(|part| part.split("::"));
        match (
            segments.next(),
            segments.next(),
            segments.next(),
            segments.next(),
        ) {
            (Some("core"), Some("convert"), Some("AsRef"), None) => {
                let Some(GenericArgs::AngleBracketed { args, .. }) = trait_.args.as_deref() else {
                    continue;
                };
                let [GenericArg::Type(argument)] = args.as_slice() else {
                    continue;
                };
                match scalar_view(argument) {
                    Some(Scalar::String) => result.to_string = Some(Extraction::AsRef),
                    Some(Scalar::Bytes) => result.to_bytes = Some(Extraction::AsRef),
                    None => {}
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

pub struct BorrowedSliceVariant<'a> {
    pub name: &'a str,
    pub field: &'a Type,
    pub element: &'a Type,
}

/// Resolve single-slot enum variants after substituting the applied type
/// arguments. Keep each Rust variant's identity and its native slice loan.
pub fn borrowed_slice_variants<'a>(
    sum: &'a Type,
    index: &'a HashMap<Id, Item, impl std::hash::BuildHasher + 'a>,
) -> Option<impl Iterator<Item = BorrowedSliceVariant<'a>> + 'a> {
    let Type::ResolvedPath(path) = sum else {
        return None;
    };
    let ItemEnum::Enum(enumeration) = &index.get(&path.id)?.inner else {
        return None;
    };
    let arguments = crate::standard::type_entries(path.args.as_deref());
    let parameters = &enumeration.generics.params;
    if parameters.len() != arguments.count()
        || parameters.iter().any(|parameter| {
            !matches!(
                parameter.kind,
                rustdoc_types::GenericParamDefKind::Type { .. }
            )
        })
    {
        return None;
    }
    Some(
        documented_variants(enumeration, index).filter_map(move |(_, name, layout)| {
            let Layout::Single(slot) = layout else {
                return None;
            };
            let field = single_field(slot, index).ok()?;
            let field = if let Type::Generic(name) = field {
                let ordinal = parameters
                    .iter()
                    .position(|parameter| &parameter.name == name)?;
                crate::standard::type_entries(path.args.as_deref()).nth(ordinal)?
            } else {
                field
            };
            let element = crate::loans::Reference::direct(field)?.shared_slice()?;
            Some(BorrowedSliceVariant {
                name,
                field,
                element,
            })
        }),
    )
}

/// A borrowed slice selector feeds a cloned element terminal. Projection
/// admits only a non-generic native struct with documented Clone.
#[must_use]
pub fn slice_selector_element(
    element: &Type,
    index: &HashMap<Id, Item, impl std::hash::BuildHasher>,
    paths: &HashMap<Id, ItemSummary, impl std::hash::BuildHasher>,
) -> bool {
    let Type::ResolvedPath(path) = element else {
        return false;
    };
    let Some(ItemEnum::Struct(owner)) = index.get(&path.id).map(|item| &item.inner) else {
        return false;
    };
    owner.generics.params.is_empty()
        && owner.impls.iter().any(|id| {
            let Some(ItemEnum::Impl(implementation)) = index.get(id).map(|item| &item.inner) else {
                return false;
            };
            implementation
                .trait_
                .as_ref()
                .and_then(|trait_| paths.get(&trait_.id))
                .is_some_and(|summary| {
                    summary
                        .path
                        .iter()
                        .flat_map(|part| part.split("::"))
                        .eq(["core", "clone", "Clone"])
                })
        })
}

/// Assign distinct callable names without stealing another variant's natural
/// name. Only admitted variants participate, in native declaration order.
pub fn borrowed_selector_names<'a>(variants: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    use std::collections::{BTreeMap, btree_map::Entry};

    let mut names = variants.into_iter().map(selector_name).collect::<Vec<_>>();
    let mut reserved = names
        .iter()
        .map(|name| (name.clone(), false))
        .collect::<BTreeMap<_, _>>();
    for (index, name) in names.iter_mut().enumerate() {
        if !reserved
            .get_mut(name)
            .is_some_and(|used| std::mem::replace(used, true))
        {
            continue;
        }
        let mut suffix = index + 1;
        loop {
            let candidate = format!("{name}_variant{suffix}");
            if let Entry::Vacant(entry) = reserved.entry(candidate.clone()) {
                entry.insert(true);
                *name = candidate;
                break;
            }
            suffix += 1;
        }
    }
    names
}

fn selector_name(name: &str) -> String {
    let mut characters = name.chars().peekable();
    let mut snake = String::with_capacity(name.len() + "select_".len());
    snake.push_str("select_");
    let mut previous = '_';
    while let Some(character) = characters.next() {
        if character.is_ascii_uppercase()
            && (previous.is_ascii_lowercase()
                || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase()
                    && characters.peek().is_some_and(char::is_ascii_lowercase)))
        {
            snake.push('_');
        }
        snake.push(character.to_ascii_lowercase());
        previous = character;
    }
    snake
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::item;
    use rustdoc_types::{Generics, Path, Variant};

    #[test]
    fn hidden_variants_make_the_documented_enum_open() {
        let (sum, visible, hidden, field) = (Id(0), Id(1), Id(2), Id(3));
        let enumeration = Enum {
            generics: Generics {
                params: vec![],
                where_predicates: vec![],
            },
            has_stripped_variants: false,
            variants: vec![hidden, visible],
            impls: vec![],
        };
        let sum_type = Type::ResolvedPath(Path {
            id: sum,
            path: "Sum".into(),
            args: None,
        });
        let variant = |id, name| {
            item(
                id,
                name,
                ItemEnum::Variant(Variant {
                    kind: VariantKind::Tuple(vec![Some(field)]),
                    discriminant: None,
                }),
            )
        };
        let slice = Type::BorrowedRef {
            lifetime: None,
            is_mutable: false,
            type_: Box::new(Type::Slice(Box::new(Type::Primitive("u8".into())))),
        };
        let mut index = HashMap::from([
            (visible, variant(visible, "Visible")),
            (hidden, variant(hidden, "Hidden")),
            (field, item(field, "0", ItemEnum::StructField(slice))),
            (sum, item(sum, "Sum", ItemEnum::Enum(enumeration.clone()))),
        ]);
        assert!(exhaustive(&enumeration, &[], &index));
        assert!(!exhaustive(
            &enumeration,
            &[Attribute::NonExhaustive],
            &index
        ));

        index
            .get_mut(&hidden)
            .unwrap()
            .attrs
            .push(Attribute::Other("#[doc(hidden)]".into()));
        assert!(!exhaustive(&enumeration, &[], &index));
        let documented: Vec<_> = documented_variants(&enumeration, &index)
            .map(|(_, name, _)| name)
            .collect();
        assert_eq!(documented, ["Visible"]);
        let selectors: Vec<_> = borrowed_slice_variants(&sum_type, &index)
            .unwrap()
            .map(|variant| variant.name)
            .collect();
        assert_eq!(selectors, ["Visible"]);

        index.remove(&hidden);
        assert!(!exhaustive(&enumeration, &[], &index));
        let stripped = Enum {
            has_stripped_variants: true,
            variants: vec![visible],
            ..enumeration
        };
        assert!(!exhaustive(&stripped, &[], &index));
    }

    #[test]
    fn borrowed_selectors_reserve_natural_names() {
        assert_eq!(
            borrowed_selector_names(["TextValue", "HttpValue", "HTTPValue", "HttpValueVariant3",]),
            [
                "select_text_value",
                "select_http_value",
                "select_http_value_variant4",
                "select_http_value_variant3",
            ],
        );
    }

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
