//! Borrow the resolved nominal ABI from the projection artifact; no Rustdoc is
//! available here. The checker selects arguments against these contracts.
use super::{ProjectedEnumVariant, ProjectedField, ProjectedItem, ProjectedKind, Projection};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RecordStorage {
    Native,
    BorrowedView,
    EnumPayload,
}

#[derive(Clone, Copy)]
pub(crate) struct RecordBinding<'a> {
    pub(crate) rust_path: &'a str,
    pub(crate) fields: &'a [ProjectedField],
    pub(crate) storage: RecordStorage,
}

#[derive(Clone, Copy)]
pub(crate) struct EnumBinding<'a> {
    pub(crate) item: &'a ProjectedItem,
    pub(crate) variants: &'a [ProjectedEnumVariant],
    pub(crate) exhaustive: bool,
}

impl<'a> EnumBinding<'a> {
    pub(crate) fn from_item(item: &'a ProjectedItem) -> Option<Self> {
        let ProjectedKind::Enum {
            variants,
            exhaustive,
            ..
        } = &item.kind
        else {
            return None;
        };
        Some(Self {
            item,
            variants,
            exhaustive: *exhaustive,
        })
    }

    pub(crate) fn variant(self, name: &str) -> Option<&'a ProjectedEnumVariant> {
        self.variants.iter().find(|variant| variant.name == name)
    }

    pub(crate) fn constructor_path(self) -> &'a str {
        self.item
            .rust_path
            .split_once('<')
            .map_or(&self.item.rust_path, |(path, _)| path)
    }
}

impl<'a> RecordBinding<'a> {
    pub(super) fn from_item(item: &'a ProjectedItem) -> Option<Self> {
        let ProjectedKind::ForeignType {
            fields,
            borrowed_view,
            enum_payload,
            ..
        } = &item.kind
        else {
            return None;
        };
        if fields.is_empty() && enum_payload.is_none() {
            return None;
        }
        Some(Self {
            rust_path: &item.rust_path,
            fields,
            storage: if enum_payload.is_some() {
                RecordStorage::EnumPayload
            } else if *borrowed_view {
                RecordStorage::BorrowedView
            } else {
                RecordStorage::Native
            },
        })
    }

    pub(crate) fn field(self, source_name: &str) -> Option<&'a ProjectedField> {
        self.fields.iter().find(|field| field.name == source_name)
    }
}

impl Projection {
    pub(crate) fn native_record(&self, namespace: &str, name: &str) -> Option<RecordBinding<'_>> {
        RecordBinding::from_item(self.item(namespace, name)?)
    }

    pub(crate) fn native_enum(&self, namespace: &str, name: &str) -> Option<EnumBinding<'_>> {
        EnumBinding::from_item(self.item(namespace, name)?)
    }
}
