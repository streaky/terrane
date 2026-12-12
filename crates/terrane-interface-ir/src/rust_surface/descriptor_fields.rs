//! Publish complete native records as owned Terrane field contracts.
use std::collections::BTreeSet;
use std::fmt::Write as _;

use rustdoc_types::{
    Crate, GenericArg, GenericArgs, Id, ItemEnum, ItemKind, ItemSummary, Path, Struct, Type,
};
use terrane_ir_interop::{
    collections::{Collection, Order, tuple_description},
    constants::projected_name,
    fields::{
        DescriptorNode, DescriptorOwner, DescriptorProjection, FieldInteger, FieldScalar,
        can_construct_record, is_os_str_owner, native_field_capabilities, project_descriptor,
        record_has_lifetime, require_complete_struct_fields, struct_field_slots,
    },
    loans::contains_reference,
    public_bindings::is_documented_public,
    standard::StandardOwner,
};

use super::{Converter, Gap, gap};
use crate::rust_types::native_type_label;
use crate::{Constructor, Field, FieldAccess, Param, Type as InterfaceType};

pub(super) fn project(
    doc: &Crate,
    converter: &Converter<'_>,
    id: Id,
    structure: &Struct,
) -> Result<(Vec<Field>, bool), String> {
    let owner = &doc.index[&id];
    if !can_construct_record(&owner.attrs) {
        return Err("non-exhaustive struct cannot be constructed outside its crate".to_owned());
    }
    require_complete_struct_fields(&structure.kind)?;
    let descriptor = RustdocDescriptor {
        doc,
        crate_id: owner.crate_id,
        borrowed_record: record_has_lifetime(structure),
    };
    let slots = struct_field_slots(&structure.kind);
    let mut fields = Vec::with_capacity(slots.size_hint().0);
    let mut nested_loan = false;
    for slot in slots {
        let field = slot
            .id
            .and_then(|id| doc.index.get(&id))
            .ok_or("struct field is missing from the Rustdoc index")?;
        if !is_documented_public(field) {
            return Err("descriptor has a non-public field".to_owned());
        }
        let (Some(native), ItemEnum::StructField(ty)) = (&field.name, &field.inner) else {
            return Err("struct field has no native declaration identity".to_owned());
        };
        let name = slot.ordinal_name().unwrap_or_else(|| {
            let unescaped = native.trim_end_matches('_');
            let projected = projected_name(unescaped);
            if terrane_lexer::is_keyword(unescaped) {
                format!("native-{projected}")
            } else {
                projected
            }
        });
        if !crate::terrane::declaration_name(&name) {
            return Err(format!("field `{native}` has no Terrane name"));
        }
        if descriptor.borrowed_record && !nested_loan && !matches!(ty, Type::BorrowedRef { .. }) {
            nested_loan = contains_reference(ty);
        }
        let ty = project_descriptor(ty, &descriptor)
            .and_then(|shape| descriptor.interface_type(shape, converter))
            .map_err(|reason| format!("field `{native}`: {reason}"))?;
        fields.push(Field {
            name,
            ty,
            access: FieldAccess::Instance,
            docs: field.docs.clone(),
        });
    }
    let mut names = BTreeSet::new();
    if let Some(field) = fields.iter().find(|field| !names.insert(&field.name)) {
        return Err(format!("duplicate projected field `{}`", field.name));
    }
    // Required fields precede omittable fields in the public constructor.
    // Stable sorting preserves relative native declaration order in each group.
    fields.sort_by_key(|field| matches!(field.ty, InterfaceType::Optional(_)));
    Ok((fields, nested_loan))
}

pub(super) fn constructor(fields: &[Field], has_type_parameters: bool) -> Option<Constructor> {
    (has_type_parameters && !fields.is_empty()).then(|| Constructor {
        params: fields
            .iter()
            .map(|field| Param {
                name: field.name.clone(),
                ty: field.ty.clone(),
            })
            .collect(),
        ..Constructor::default()
    })
}

pub(super) fn report(
    doc: &Crate,
    converter: &Converter<'_>,
    structure: &Struct,
    path: &str,
    failure: &str,
    gaps: &mut Vec<Gap>,
) {
    let borrowed_record = record_has_lifetime(structure);
    let mut has_public_fields = false;
    for slot in struct_field_slots(&structure.kind) {
        let Some(id) = slot.id else { continue };
        let Some(field) = doc.index.get(&id) else {
            has_public_fields = true;
            gap(gaps, path, "struct field is missing from the Rustdoc index");
            continue;
        };
        if !is_documented_public(field) {
            continue;
        }
        has_public_fields = true;
        let (Some(native), ItemEnum::StructField(ty)) = (&field.name, &field.inner) else {
            gap(
                gaps,
                path,
                "struct field has no native declaration identity",
            );
            continue;
        };
        let ordinal_name = slot.ordinal_name();
        let key = ordinal_name.as_deref().unwrap_or(native);
        let mut reason = match slot.ordinal {
            Some(ordinal) => format!("public field at native tuple index {ordinal}"),
            None => format!("public field with native name `{native}`"),
        };
        let descriptor = RustdocDescriptor {
            doc,
            crate_id: field.crate_id,
            borrowed_record,
        };
        match project_descriptor(ty, &descriptor) {
            Ok(shape) => {
                if let Shape::Leaf(leaf) = &shape
                    && let Some(shape) = converter.collection_shape(leaf)
                {
                    write!(reason, " with native shape {shape}").unwrap();
                } else {
                    reason.push_str(" of ");
                    descriptor.describe(&shape, &mut reason);
                }
            }
            Err(problem) => write!(reason, " ({problem})").unwrap(),
        }
        reason.push_str(" is omitted from the opaque class");
        gaps.push(Gap {
            path: format!("{path}::{key}"),
            reason,
        });
    }
    if has_public_fields {
        gap(
            gaps,
            path,
            format!("public fields are omitted from the opaque class: {failure}"),
        );
    }
}

struct RustdocDescriptor<'doc> {
    doc: &'doc Crate,
    crate_id: u32,
    borrowed_record: bool,
}

enum Shape<'native> {
    Leaf(&'native Type),
    TextLoan(Option<&'native str>, bool),
    SliceLoan(Option<&'native str>, Box<Self>),
    Tuple(Vec<Self>),
    Optional(Box<Self>),
    Sequence(Box<Self>),
    Mapping(Box<Self>, Box<Self>, Order),
}

impl<'native> DescriptorProjection<'native> for RustdocDescriptor<'_> {
    type Value = Shape<'native>;

    fn owner(&self, path: &Path) -> DescriptorOwner {
        self.carrier(path)
    }

    fn project(
        &self,
        native: &'native Type,
        node: DescriptorNode<Self::Value>,
    ) -> Result<Self::Value, String> {
        let loan = || match native {
            Type::BorrowedRef { lifetime, .. } => lifetime.as_deref(),
            _ => None,
        };
        Ok(match node {
            DescriptorNode::Leaf => Shape::Leaf(native),
            DescriptorNode::StringBorrow => Shape::TextLoan(loan(), false),
            DescriptorNode::OsStrBorrow => Shape::TextLoan(loan(), true),
            DescriptorNode::SliceBorrow(item) => Shape::SliceLoan(loan(), Box::new(item)),
            DescriptorNode::Tuple(items) => Shape::Tuple(items),
            DescriptorNode::Optional(item) => Shape::Optional(Box::new(item)),
            DescriptorNode::Sequence(item) => Shape::Sequence(Box::new(item)),
            DescriptorNode::Mapping { key, value, order } => {
                Shape::Mapping(Box::new(key), Box::new(value), order)
            }
        })
    }

    fn backing_equal(&self, left: &Self::Value, right: &Self::Value) -> bool {
        use Shape::{Leaf, Mapping, Optional, Sequence, SliceLoan, TextLoan, Tuple};
        match (left, right) {
            (Leaf(Type::ResolvedPath(left)), Leaf(Type::ResolvedPath(right))) => {
                left.id == right.id && left.args == right.args
            }
            (Leaf(left), Leaf(right)) => left == right,
            (TextLoan(..), TextLoan(..)) => true,
            (TextLoan(..), Leaf(Type::ResolvedPath(path)))
            | (Leaf(Type::ResolvedPath(path)), TextLoan(..)) => self.is_native_string(path),
            (Tuple(left), Tuple(right)) => {
                left.len() == right.len()
                    && left
                        .iter()
                        .zip(right)
                        .all(|(left, right)| self.backing_equal(left, right))
            }
            (Optional(left), Optional(right))
            | (Sequence(left) | SliceLoan(_, left), Sequence(right) | SliceLoan(_, right)) => {
                self.backing_equal(left, right)
            }
            (Mapping(lk, lv, lo), Mapping(rk, rv, ro)) => {
                lo == ro && self.backing_equal(lk, rk) && self.backing_equal(lv, rv)
            }
            _ => false,
        }
    }

    fn is_optional_or_unit(&self, value: &Self::Value) -> bool {
        match value {
            Shape::Optional(_) => true,
            Shape::Leaf(Type::Tuple(items)) => items.is_empty(),
            Shape::Leaf(Type::Primitive(name)) => matches!(name.as_str(), "unit" | "()"),
            _ => false,
        }
    }
}

impl RustdocDescriptor<'_> {
    fn external(&self, path: &Path) -> Option<&ItemSummary> {
        self.doc
            .paths
            .get(&path.id)
            .filter(|summary| summary.crate_id != self.crate_id)
    }

    fn carrier(&self, path: &Path) -> DescriptorOwner {
        let Some(summary) = self.external(path) else {
            return DescriptorOwner::Native;
        };
        let segments = || summary.path.iter().map(String::as_str);
        match summary.kind {
            ItemKind::Enum
                if StandardOwner::from_path(segments()) == Some(StandardOwner::Option) =>
            {
                match path.args.as_deref() {
                    Some(GenericArgs::AngleBracketed { args, constraints })
                        if matches!(args.as_slice(), [GenericArg::Type(_)])
                            && constraints.is_empty() =>
                    {
                        DescriptorOwner::Optional
                    }
                    _ => DescriptorOwner::Native,
                }
            }
            ItemKind::Struct => {
                if is_os_str_owner(summary) {
                    DescriptorOwner::OsStr
                } else {
                    Collection::from_path(segments())
                        .map_or(DescriptorOwner::Native, DescriptorOwner::Collection)
                }
            }
            _ => DescriptorOwner::Native,
        }
    }

    fn interface_type(
        &self,
        shape: Shape<'_>,
        converter: &Converter<'_>,
    ) -> Result<InterfaceType, String> {
        use InterfaceType::{Apply, List, Named, Optional};
        let recurse = |shape| self.interface_type(shape, converter);
        Ok(match shape {
            Shape::Leaf(ty @ Type::Primitive(name)) => match FieldScalar::classify(name) {
                Some(FieldScalar::Integer(FieldInteger::FixedWidth(spelling))) => {
                    Named(spelling.to_owned())
                }
                Some(FieldScalar::Integer(FieldInteger::TargetSized) | FieldScalar::Signed64) => {
                    Named("int".to_owned())
                }
                Some(FieldScalar::UnicodeScalar) => Named("string".to_owned()),
                Some(FieldScalar::Float32) => Named("float32".to_owned()),
                Some(FieldScalar::Float64) => Named("float64".to_owned()),
                None => converter.descriptor_leaf_type(ty)?,
            },
            Shape::Leaf(ty @ (Type::Generic(_) | Type::ResolvedPath(_))) => {
                converter.descriptor_leaf_type(ty)?
            }
            Shape::Leaf(_) => return Err("field has no directly constructible owned type".into()),
            Shape::TextLoan(..) if self.borrowed_record => Named("string".to_owned()),
            Shape::SliceLoan(_, item) if self.borrowed_record => List(Box::new(recurse(*item)?)),
            Shape::TextLoan(..) | Shape::SliceLoan(..) => {
                return Err("borrowed fields require an owned materialized descriptor".to_owned());
            }
            Shape::Tuple(items) => {
                let item = items
                    .into_iter()
                    .next()
                    .expect("nonempty homogeneous descriptor tuple");
                Apply(
                    "tuple".to_owned(),
                    vec![self.interface_type(item, converter)?],
                )
            }
            Shape::Optional(item) => {
                let item = recurse(*item)?;
                if matches!(&item, Optional(_)) || matches!(&item, Named(name) if name == "none") {
                    return Err(
                        "nested optional carriers have no distinct Terrane value representation"
                            .into(),
                    );
                }
                Optional(Box::new(item))
            }
            Shape::Sequence(item) => List(Box::new(recurse(*item)?)),
            Shape::Mapping(key, value, order) => Apply(
                if order.is_ordered() {
                    "map"
                } else {
                    "unordered-map"
                }
                .to_owned(),
                vec![recurse(*key)?, recurse(*value)?],
            ),
        })
    }

    fn is_native_string(&self, path: &Path) -> bool {
        self.external(path).is_some_and(|summary| {
            summary.kind == ItemKind::Struct
                && StandardOwner::from_path(summary.path.iter().map(String::as_str))
                    == Some(StandardOwner::String)
        })
    }

    fn describe(&self, shape: &Shape<'_>, out: &mut String) {
        match shape {
            Shape::Leaf(Type::Primitive(name)) => match FieldScalar::classify(name) {
                Some(FieldScalar::Integer(FieldInteger::FixedWidth(spelling))) => {
                    write!(out, "native type `{name}` ({spelling})").unwrap();
                }
                Some(FieldScalar::Integer(FieldInteger::TargetSized)) => {
                    write!(out, "target-sized native type `{name}`").unwrap();
                }
                Some(FieldScalar::UnicodeScalar) => out.push_str("checked Unicode scalar `char`"),
                Some(FieldScalar::Signed64) => out.push_str("native type `i64` (int)"),
                _ => write!(out, "native type `{name}`").unwrap(),
            },
            Shape::Leaf(Type::Generic(name)) => {
                write!(out, "owner type parameter `{name}`").unwrap();
            }
            Shape::Leaf(native) => {
                write!(out, "native type `{}`", native_type_label(self.doc, native)).unwrap();
                if self.borrowed_record
                    && let Type::ResolvedPath(path) = native
                    && !self.is_native_string(path)
                {
                    self.describe_shared_backing(path, out);
                }
            }
            Shape::TextLoan(lifetime, os) => {
                let native = if *os { "OsStr" } else { "str" };
                write_region(out, *lifetime);
                write!(out, "native `{native}` loan").unwrap();
            }
            Shape::SliceLoan(lifetime, item) => {
                write_region(out, *lifetime);
                out.push_str("native slice loan of ");
                self.describe(item, out);
            }
            Shape::Tuple(items) => {
                write!(out, "{} (", tuple_description(items.len())).unwrap();
                for (index, item) in items.iter().enumerate() {
                    if index != 0 {
                        out.push_str(", ");
                    }
                    self.describe(item, out);
                }
                out.push(')');
            }
            Shape::Optional(item) => {
                out.push_str("optional ");
                match item.as_ref() {
                    Shape::Leaf(Type::Primitive(name))
                        if FieldInteger::classify(name) == Some(FieldInteger::TargetSized) =>
                    {
                        write!(out, "target-sized native `{name}`").unwrap();
                    }
                    _ => self.describe(item, out),
                }
                out.push_str(" payload");
            }
            Shape::Sequence(item) => {
                out.push_str("Vec list of ");
                self.describe(item, out);
            }
            Shape::Mapping(key, value, order) => {
                write!(out, "{} from ", Collection::Map(*order).description()).unwrap();
                self.describe(key, out);
                out.push_str(" to ");
                self.describe(value, out);
            }
        }
    }

    fn describe_shared_backing(&self, path: &Path, out: &mut String) {
        let Some(summary) = self.doc.paths.get(&path.id) else {
            return;
        };
        let canonical = summary.path.join("::");
        let capabilities =
            native_field_capabilities(&canonical, path.id, &self.doc.index, &self.doc.paths);
        out.push_str(if capabilities.copyable {
            " with Copy backing"
        } else if capabilities.cloneable {
            " with Clone backing"
        } else {
            " without Clone or Copy backing"
        });
    }
}

fn write_region(out: &mut String, lifetime: Option<&str>) {
    if let Some(name) = lifetime {
        write!(out, "`{name}` ").unwrap();
    }
}
