//! Native surface policy shared by the compiler and the standalone IR producer.
//! Callers resolve native identities and substitutions; this crate does not
//! decide where a particular Terrane expression may borrow or move a value.

pub mod callback;
pub mod fields;
pub mod receiver;
pub mod scalar;
pub mod standard;
pub mod variants;

/// Match a resolved native owner, never the local spelling of an import.
#[must_use]
pub fn is_standard_vec<'a>(segments: impl IntoIterator<Item = &'a str>) -> bool {
    let mut parts = segments.into_iter();
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some("std" | "alloc"), Some("vec"), Some("Vec"), None)
    )
}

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

    #[test]
    fn only_the_standard_octet_vector_is_byte_storage() {
        for owner in ["std::vec::Vec", "alloc::vec::Vec"] {
            assert!(is_standard_vec(owner.split("::")));
        }
        for owner in ["app::vec::Vec", "app::Vec", "std::vec::Vec::Item"] {
            assert!(!is_standard_vec(owner.split("::")));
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
