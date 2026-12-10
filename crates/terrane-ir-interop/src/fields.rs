//! Native struct field identity and descriptor policies. A native slot is not
//! a decision about how a particular caller may read, lend, or move its value.

use rustdoc_types::{GenericArg, GenericArgs, Id, StructKind, Type};

use crate::scalar::Primitive;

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
        match Primitive::classify(native)? {
            Primitive::PointerInteger => Some(Self::TargetSized),
            Primitive::Signed64 => Some(Self::FixedWidth("int")),
            primitive => primitive.fixed_integer_spelling().map(Self::FixedWidth),
        }
    }
}

/// Recursive field carriers, after the caller resolves the accepted native
/// owner. The compiler's descriptor path historically accepts the leaf name;
/// standalone IR uses resolved standard-library identities for its gaps.
pub enum FieldCarrier<'a> {
    Optional(&'a Type),
    Sequence(&'a Type),
    Mapping {
        key: &'a Type,
        value: &'a Type,
        ordered: bool,
    },
}

impl<'a> FieldCarrier<'a> {
    #[must_use]
    pub fn classify(owner: &str, args: Option<&'a GenericArgs>) -> Option<Self> {
        let Some(GenericArgs::AngleBracketed { args, .. }) = args else {
            return None;
        };
        let mut types = args.iter().filter_map(|arg| match arg {
            GenericArg::Type(ty) => Some(ty),
            _ => None,
        });
        match (owner, types.next(), types.next(), types.next()) {
            ("Option", Some(inner), None, None) => Some(Self::Optional(inner)),
            ("Vec", Some(inner), None, None) => Some(Self::Sequence(inner)),
            ("HashMap" | "BTreeMap", Some(key), Some(value), None) => Some(Self::Mapping {
                key,
                value,
                ordered: owner == "BTreeMap",
            }),
            _ => None,
        }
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
