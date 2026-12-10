//! Recognition of Rust call traits and their owning carriers. Recognition is
//! separate from the ability to represent, adapt, or invoke the callback.
use rustdoc_types::{GenericArgs, GenericBound, GenericParamDef, Path, Type};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Invocation {
    Shared,
    Mutable,
    Consuming,
}

impl Invocation {
    /// Classify the resolved trait owner, not a bound's spelling at the use site.
    #[must_use]
    pub fn from_path<'a>(segments: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        let mut parts = segments.into_iter();
        match (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) {
            (Some("core"), Some("ops"), Some("function"), Some("Fn"), None) => Some(Self::Shared),
            (Some("core"), Some("ops"), Some("function"), Some("FnMut"), None) => {
                Some(Self::Mutable)
            }
            (Some("core"), Some("ops"), Some("function"), Some("FnOnce"), None) => {
                Some(Self::Consuming)
            }
            _ => None,
        }
    }

    #[must_use]
    pub const fn trait_name(self) -> &'static str {
        match self {
            Self::Shared => "Fn",
            Self::Mutable => "FnMut",
            Self::Consuming => "FnOnce",
        }
    }
}

/// Select the first direct call trait; unrelated bounds do not identify a callable.
#[must_use]
pub fn first_bound(
    bounds: &[GenericBound],
    resolve: impl Fn(&Path) -> Option<Invocation>,
) -> Option<(&Path, &[GenericParamDef], Invocation)> {
    bounds.iter().find_map(|bound| {
        let GenericBound::TraitBound {
            trait_,
            generic_params,
            ..
        } = bound
        else {
            return None;
        };
        Some((trait_, generic_params.as_slice(), resolve(trait_)?))
    })
}

/// Only parenthesized `Fn` notation exposes the direct invocation signature.
#[must_use]
pub fn signature(path: &Path) -> Option<(&[Type], Option<&Type>)> {
    let GenericArgs::Parenthesized { inputs, output } = path.args.as_deref()? else {
        return None;
    };
    Some((inputs, output.as_ref()))
}

/// Test the written input; aliases and associated types still need resolution.
#[must_use]
pub const fn is_direct_borrow(ty: &Type) -> bool {
    matches!(ty, Type::BorrowedRef { .. })
}

/// Capture markers are recognized by their native identity, independently of
/// the invocation mode and ownership of the callable.
#[must_use]
pub fn is_marker_trait<'a>(segments: impl IntoIterator<Item = &'a str>, name: &str) -> bool {
    let mut parts = segments.into_iter();
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some("core"), Some("marker"), Some(marker), None) if marker == name
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OwningCarrier {
    Box,
    Arc,
}

impl OwningCarrier {
    #[must_use]
    pub fn from_path<'a>(segments: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        let mut parts = segments.into_iter();
        match (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) {
            (Some("std" | "alloc"), Some("boxed"), Some("Box"), None, None) => Some(Self::Box),
            (Some("std" | "alloc"), Some("sync"), Some("Arc"), None, None)
            | (Some("std" | "alloc"), Some("rcs"), Some("arc"), Some("Arc"), None) => {
                Some(Self::Arc)
            }
            _ => None,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Box => "Box",
            Self::Arc => "Arc",
        }
    }

    /// A shared owner cannot supply exclusive or consuming invocation authority.
    #[must_use]
    pub const fn permits(self, invocation: Invocation) -> bool {
        matches!(self, Self::Box) || matches!(invocation, Invocation::Shared)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_traits_and_capture_markers_require_native_owners() {
        for (path, mode) in [
            ("core::ops::function::Fn", Invocation::Shared),
            ("core::ops::function::FnMut", Invocation::Mutable),
            ("core::ops::function::FnOnce", Invocation::Consuming),
        ] {
            assert_eq!(Invocation::from_path(path.split("::")), Some(mode));
        }
        for path in [
            "app::Fn",
            "app::ops::function::FnMut",
            "core::ops::function::FnOnce::Item",
        ] {
            assert_eq!(Invocation::from_path(path.split("::")), None);
        }
        assert!(is_marker_trait("core::marker::Send".split("::"), "Send"));
        assert!(!is_marker_trait("app::marker::Send".split("::"), "Send"));
    }

    #[test]
    fn only_exclusive_carriers_allow_mutable_or_consuming_calls() {
        let box_ = OwningCarrier::from_path("std::boxed::Box".split("::")).unwrap();
        assert!(box_.permits(Invocation::Mutable));
        assert!(box_.permits(Invocation::Consuming));
        for path in ["std::sync::Arc", "alloc::sync::Arc", "alloc::rcs::arc::Arc"] {
            let arc = OwningCarrier::from_path(path.split("::")).unwrap();
            assert!(arc.permits(Invocation::Shared));
            assert!(!arc.permits(Invocation::Mutable));
            assert!(!arc.permits(Invocation::Consuming));
        }
        for path in [
            "app::sync::Arc",
            "alloc::rc::Rc",
            "alloc::sync::Weak",
            "alloc::boxed::Box::new",
        ] {
            assert_eq!(OwningCarrier::from_path(path.split("::")), None);
        }
    }
}
