//! Diagnose unsupported field declarations without emitting a fake field or constructor.
use std::fmt::Write as _;

use rustdoc_types::{
    Crate, GenericArg, GenericArgs, ItemEnum, ItemKind, ItemSummary, Path, Struct, Type,
};
use terrane_ir_interop::{
    collections::{Collection, Order, tuple_description},
    fields::{
        DescriptorNode, DescriptorOwner, DescriptorProjection, FieldInteger, FieldScalar,
        native_field_capabilities, project_descriptor, record_has_lifetime, struct_field_slots,
    },
    standard::StandardOwner,
};

use super::{Converter, Gap, gap, public};
use crate::rust_types::native_type_label;

pub(super) fn report(
    doc: &Crate,
    converter: &Converter<'_>,
    structure: &Struct,
    path: &str,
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
        if !public(field) {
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
        let descriptor = DiagnosticDescriptor {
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
            "public fields are omitted from the opaque class",
        );
    }
}

struct DiagnosticDescriptor<'doc> {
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

impl<'native> DescriptorProjection<'native> for DiagnosticDescriptor<'_> {
    type Value = Shape<'native>;
    type Owner = ();

    fn owner(&self, path: &Path) -> (DescriptorOwner, ()) {
        (self.carrier(path), ())
    }

    fn project(
        &self,
        native: &'native Type,
        node: DescriptorNode<Self::Value, ()>,
    ) -> Result<Self::Value, String> {
        let loan = || match native {
            Type::BorrowedRef { lifetime, .. } => lifetime.as_deref(),
            _ => None,
        };
        Ok(match node {
            DescriptorNode::Leaf(_) => Shape::Leaf(native),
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
        use Shape::*;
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

impl DiagnosticDescriptor<'_> {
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
                let mut full = segments();
                if matches!(
                    (
                        full.next(),
                        full.next(),
                        full.next(),
                        full.next(),
                        full.next()
                    ),
                    (Some("std"), Some("ffi"), Some("OsStr"), None, None)
                        | (
                            Some("std"),
                            Some("ffi"),
                            Some("os_str"),
                            Some("OsStr"),
                            None
                        )
                ) {
                    DescriptorOwner::OsStr
                } else {
                    Collection::from_path(segments())
                        .map_or(DescriptorOwner::Native, DescriptorOwner::Collection)
                }
            }
            _ => DescriptorOwner::Native,
        }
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
                write!(out, "owner type parameter `{name}`").unwrap()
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
