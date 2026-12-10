//! Rust callback crossing rules, independent of source and interface types.
use rustdoc_types::{
    GenericArgs, GenericBound, GenericParamDef, GenericParamDefKind, Generics, Path, Type,
};

use crate::binders::{self, TypeParameter};
use crate::futures::FutureBound;
use crate::views::type_contains_lifetime_argument;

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
    first_bound_in(bounds, resolve)
}

#[must_use]
fn first_bound_in<'a>(
    bounds: impl IntoIterator<Item = &'a GenericBound>,
    resolve: impl Fn(&Path) -> Option<Invocation>,
) -> Option<(&'a Path, &'a [GenericParamDef], Invocation)> {
    bounds.into_iter().find_map(|bound| {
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

#[derive(Clone, Copy, Default)]
pub struct Capture {
    pub clone: bool,
    pub send: bool,
    pub sync: bool,
    lifetime: CaptureLifetime,
}

#[derive(Clone, Copy, Default)]
enum CaptureLifetime {
    #[default]
    Unconstrained,
    Static,
}

impl Capture {
    #[must_use]
    pub const fn requires_static(self) -> bool {
        matches!(self.lifetime, CaptureLifetime::Static)
    }
}

/// Bounds on the callable environment are independent of its invocation and
/// of any returned future. A declaration-local outlives bound retains captures.
#[must_use]
pub fn capture<'a>(
    bounds: impl IntoIterator<Item = &'a GenericBound>,
    resolve: impl Fn(&Path) -> Option<CaptureMarker>,
) -> Capture {
    let mut capture = Capture::default();
    for bound in bounds {
        match bound {
            GenericBound::TraitBound { trait_, .. } => match resolve(trait_) {
                Some(CaptureMarker::Clone) => capture.clone = true,
                Some(CaptureMarker::Send) => capture.send = true,
                Some(CaptureMarker::Sync) => capture.sync = true,
                _ => {}
            },
            GenericBound::Outlives(name) if is_static(name) => {
                capture.lifetime = CaptureLifetime::Static;
            }
            _ => {}
        }
    }
    capture
}

#[derive(Clone, Copy)]
pub enum CaptureMarker {
    Clone,
    Send,
    Sync,
}

impl CaptureMarker {
    #[must_use]
    pub fn from_path<'a>(segments: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        let mut parts = segments.into_iter();
        match (parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some("core"), Some("clone"), Some("Clone"), None) => Some(Self::Clone),
            (Some("core"), Some("marker"), Some("Send"), None) => Some(Self::Send),
            (Some("core"), Some("marker"), Some("Sync"), None) => Some(Self::Sync),
            _ => None,
        }
    }
}

#[must_use]
pub fn is_static(lifetime: &str) -> bool {
    matches!(lifetime, "'static" | "static")
}

/// The native call signature before source types or adapters are selected.
#[derive(Clone, Copy)]
pub struct CallShape<'a> {
    pub invocation: Invocation,
    pub binders: &'a [GenericParamDef],
    pub inputs: &'a [Type],
    pub output: Option<&'a Type>,
}

impl<'a> CallShape<'a> {
    #[must_use]
    pub fn new(
        path: &'a Path,
        binders: &'a [GenericParamDef],
        invocation: Invocation,
    ) -> Option<Self> {
        let (inputs, output) = signature(path)?;
        Some(Self {
            invocation,
            binders,
            inputs,
            output,
        })
    }

    pub fn borrowed_inputs(self, preserve_loans: bool) -> impl Iterator<Item = bool> + 'a {
        self.inputs
            .iter()
            .map(move |input| preserve_loans && is_direct_borrow(input))
    }

    #[must_use]
    pub fn direct_result(self) -> DirectResult<'a> {
        match self.output {
            Some(ty) if type_contains_lifetime_argument(ty) => DirectResult::Scoped(ty),
            Some(Type::Generic(name)) => DirectResult::Binder(name),
            _ => DirectResult::Ordinary,
        }
    }
}

pub enum DirectResult<'a> {
    Scoped(&'a Type),
    Binder(&'a str),
    Ordinary,
}

/// Select the first resolved native call bound and its invocation signature.
///
/// # Errors
/// Returns an error for higher-ranked type or const parameters, or if the
/// selected bound has no concrete parenthesized call signature.
pub fn direct_shape<'a>(
    name: &str,
    bounds: impl IntoIterator<Item = &'a GenericBound>,
    resolve: impl Fn(&Path) -> Option<Invocation>,
) -> Result<Option<CallShape<'a>>, String> {
    let Some((trait_, binders, invocation)) = first_bound_in(bounds, resolve) else {
        return Ok(None);
    };
    if binders
        .iter()
        .any(|parameter| !matches!(parameter.kind, GenericParamDefKind::Lifetime { .. }))
    {
        return Err(format!(
            "callback generic `{name}` uses higher-ranked type or const parameters"
        ));
    }
    CallShape::new(trait_, binders, invocation)
        .map(Some)
        .ok_or_else(|| {
            format!(
                "callback generic `{name}` bound `{}` has no concrete call signature",
                trait_.path
            )
        })
}

/// The callable's result binder and the eventual completion are different slots.
/// Search inline then where bounds on that exact binder, not any Future in scope.
///
/// # Errors
/// Returns an error for a higher-ranked `Future` bound or a `Future` bound
/// with no argument list.
pub fn future_completion<'a>(
    name: &str,
    generics: &'a Generics,
    future_bound: impl Fn(&'a GenericBound) -> Option<FutureBound<'a>>,
) -> Result<Option<&'a Type>, &'static str> {
    let Some(parameter) = generics
        .params
        .iter()
        .find(|parameter| parameter.name == name)
    else {
        return Ok(None);
    };
    let inline = TypeParameter::from_parameter(parameter).map_or(&[][..], |ty| ty.bounds);
    match binders::parameter_bounds(&parameter.name, inline, generics)
        .flat_map(|(_, bounds)| bounds)
        .find_map(future_bound)
    {
        None => Ok(None),
        Some(FutureBound::HigherRanked) => Err("higher-ranked callback future is not projectable"),
        Some(FutureBound::MissingArguments) => Err("callback future has no concrete Output type"),
        Some(FutureBound::Output(output)) => Ok(output),
    }
}

/// The compiler admits a first-order callable blanket. Higher-ranked native
/// receiver/application binders are a separate obligation on the principal trait.
#[must_use]
pub fn blanket_shape<'a>(
    bounds: impl IntoIterator<Item = &'a GenericBound>,
    resolve: impl Fn(&Path) -> Option<Invocation>,
    capture: Capture,
) -> Option<CallShape<'a>> {
    let (path, binders, mut invocation) = first_bound_in(bounds, resolve)?;
    if !binders.is_empty() {
        return None;
    }
    // A consuming operation with native Clone can invoke a fresh copy.
    if invocation == Invocation::Consuming && capture.clone {
        invocation = Invocation::Shared;
    }
    CallShape::new(path, binders, invocation)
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
