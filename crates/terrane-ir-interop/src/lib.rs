//! Native surface policy shared by the compiler and the standalone IR producer.
//! Callers resolve native identities and substitutions; this crate does not
//! decide where a particular Terrane expression may borrow or move a value.

pub mod receiver;
pub mod scalar;
pub mod standard;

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

/// Does this conversion impl use exactly a standard `Vec<u8>` argument?
/// Unlike general type projection, the native boundary probe can also return
/// the expanded `std::vec::vec::Vec` facade spelling.
#[must_use]
pub fn is_byte_vector_argument(
    owner: &str,
    arguments: Option<&rustdoc_types::GenericArgs>,
) -> bool {
    use rustdoc_types::{GenericArg, GenericArgs, Type};
    (owner == "std::vec::vec::Vec" || is_standard_vec(owner.split("::")))
        && matches!(arguments, Some(GenericArgs::AngleBracketed { args, .. })
            if matches!(args.as_slice(), [GenericArg::Type(Type::Primitive(name))]
                if VectorSurface::from_primitive(Some(name)) == VectorSurface::Bytes))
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

    #[test]
    fn payload_conversion_requires_one_native_octet_argument() {
        use rustdoc_types::{GenericArg, GenericArgs, Type};
        let args = |names: &[&str]| GenericArgs::AngleBracketed {
            args: names
                .iter()
                .map(|n| GenericArg::Type(Type::Primitive((*n).into())))
                .collect(),
            constraints: vec![],
        };
        for owner in ["alloc::vec::Vec", "std::vec::Vec", "std::vec::vec::Vec"] {
            assert!(is_byte_vector_argument(owner, Some(&args(&["u8"]))));
            for other in [&[][..], &["u16"], &["u8", "u8"]] {
                assert!(!is_byte_vector_argument(owner, Some(&args(other))));
            }
        }
        assert!(!is_byte_vector_argument("user::Vec", Some(&args(&["u8"]))));
        assert!(!is_byte_vector_argument("std::vec::Vec", None));
    }
}
