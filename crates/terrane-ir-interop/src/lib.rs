//! Native surface policy shared by the compiler and the standalone IR producer.
//! Callers resolve native identities and substitutions; this crate does not
//! decide where a particular Terrane expression may borrow or move a value.

pub mod associated;
pub mod binders;
pub mod bounds;
pub mod callback;
pub mod collections;
pub mod constants;
pub mod errors;
pub mod fields;
pub mod futures;
pub mod loans;
pub mod protocols;
pub mod public_bindings;
pub mod receiver;
pub mod scalar;
pub mod standard;
pub mod traits;
pub mod variants;
pub mod views;

/// Caller-visible storage for a standard `Vec` after element substitution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorSurface {
    Bytes,
    List,
}

impl VectorSurface {
    /// Pass the native primitive identity, or `None` for a nonprimitive element.
    #[must_use]
    pub fn from_primitive(element: Option<&str>) -> Self {
        match element {
            Some("u8") => Self::Bytes,
            _ => Self::List,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustdoc_types::{Id, Item, ItemEnum, Visibility};
    use std::collections::HashMap;

    pub(super) fn item(id: Id, name: &str, inner: ItemEnum) -> Item {
        Item {
            id,
            crate_id: 0,
            name: Some(name.into()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: vec![],
            deprecation: None,
            const_stability: None,
            stability: None,
            inner,
        }
    }

    #[test]
    fn only_the_standard_octet_vector_is_byte_storage() {
        for owner in ["std::vec::Vec", "alloc::vec::Vec"] {
            assert_eq!(
                collections::Collection::from_path(owner.split("::")),
                Some(collections::Collection::Vec)
            );
        }
        for owner in ["app::vec::Vec", "app::Vec", "std::vec::Vec::Item"] {
            assert_eq!(collections::Collection::from_path(owner.split("::")), None);
        }
        assert_eq!(
            VectorSurface::from_primitive(Some("u8")),
            VectorSurface::Bytes
        );
        for element in [Some("i8"), Some("u16"), None] {
            assert_eq!(VectorSurface::from_primitive(element), VectorSurface::List);
        }
    }
}
