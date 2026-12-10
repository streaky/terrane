//! Rust callback crossing rules, independent of source and interface types.
use std::collections::HashMap;
use std::hash::BuildHasher;

use rustdoc_types::{
    DynTrait, GenericArgs, GenericBound, GenericParamDef, GenericParamDefKind, Generics, Id, Impl,
    Item, ItemEnum, Path, Trait, Type, WherePredicate,
};

use crate::binders::{self, TypeParameter};
use crate::futures::FutureBound;
use crate::loans::contains_reference;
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

/// A written loan cannot be represented as an owned callback result. Absence
/// of a written loan does not prove ownership after alias or type substitution.
#[must_use]
pub fn owning_result_syntax_gap(ty: &Type) -> Option<&'static str> {
    (contains_reference(ty) || type_contains_lifetime_argument(ty)).then_some(
        "owning callbacks require owned results; borrowed results need an invocation-bound result adapter",
    )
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

/// Auto traits written on a stored callback object or inherited directly from
/// a principal are requirements on the stored adapter, not its invocation.
#[must_use]
pub fn object_capture(
    object: &DynTrait,
    index: &HashMap<Id, Item, impl BuildHasher>,
    resolve: impl Fn(&Path) -> Option<CaptureMarker>,
) -> Capture {
    let mut result = Capture::default();
    for poly in &object.traits {
        let principal = &poly.trait_;
        match resolve(principal) {
            Some(CaptureMarker::Send) => result.send = true,
            Some(CaptureMarker::Sync) => result.sync = true,
            _ => {}
        }
        if let Some(ItemEnum::Trait(declaration)) = index.get(&principal.id).map(|item| &item.inner)
        {
            let inherited = capture(&declaration.bounds, &resolve);
            result.send |= inherited.send;
            result.sync |= inherited.sync;
        }
    }
    result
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

/// An impl with a generic self binder, before resolving its call trait. The
/// impl's applied trait head is a declaration, not a selected recipe.
pub struct Blanket<'a> {
    implementation: &'a Impl,
    self_parameter: TypeParameter<'a>,
}

impl<'a> Blanket<'a> {
    #[must_use]
    pub fn of(implementation: &'a Impl) -> Option<Self> {
        let Type::Generic(name) = &implementation.for_ else {
            return None;
        };
        implementation.trait_.as_ref()?;
        let self_parameter =
            binders::type_parameters(&implementation.generics).find(|param| param.name == name)?;
        Some(Self {
            implementation,
            self_parameter,
        })
    }

    pub fn bounds(&self) -> impl Iterator<Item = &'a GenericBound> {
        self.bound_groups().flat_map(|(_, bounds)| bounds)
    }

    #[must_use]
    pub fn has_call_trait(&self, resolve: impl Fn(&Path) -> Option<Invocation>) -> bool {
        first_bound_in(self.bounds(), resolve).is_some()
    }

    fn bound_groups(&self) -> impl Iterator<Item = (&'a [GenericParamDef], &'a [GenericBound])> {
        binders::parameter_bounds(
            self.self_parameter.name,
            self.self_parameter.bounds,
            &self.implementation.generics,
        )
    }

    /// The owning adapter can synthesize the call trait and these capture
    /// requirements, but cannot forward arbitrary additional obligations.
    #[must_use]
    pub fn supports_owning(
        &self,
        invocation: impl Fn(&Path) -> Option<Invocation>,
        marker: impl Fn(&Path) -> bool,
    ) -> bool {
        let name = self.self_parameter.name;
        let generics = &self.implementation.generics;
        self.bound_groups().all(|(local, bounds)| {
            local.is_empty()
                && bounds.iter().all(|bound| match bound {
                    GenericBound::TraitBound { trait_, .. } => {
                        invocation(trait_).is_some() || marker(trait_)
                    }
                    GenericBound::Outlives(lifetime) => lifetime == "'static",
                    GenericBound::Use(_) => false,
                })
        }) && generics.params.iter().all(|parameter| {
            parameter.name == name
                || match &parameter.kind {
                    GenericParamDefKind::Type { bounds, .. } => bounds.is_empty(),
                    GenericParamDefKind::Lifetime { outlives } => outlives.is_empty(),
                    GenericParamDefKind::Const { .. } => false,
                }
        }) && generics.where_predicates.iter().all(|predicate| {
            matches!(predicate, WherePredicate::BoundPredicate { type_: Type::Generic(subject), .. }
                if subject == name)
        })
    }
}

/// Owning callable adaptation supplies one required method, with no
/// declaration-level supertraits except the two supported auto traits.
#[must_use]
pub fn supported_trait_shape(
    declaration: &Trait,
    index: &HashMap<Id, Item, impl BuildHasher>,
    resolve: impl Fn(&Path) -> Option<CaptureMarker>,
) -> bool {
    !declaration.is_auto
        && declaration.bounds.iter().all(|bound| {
            crate::bounds::trait_bound(bound).is_some_and(|(trait_, parameters)| {
                parameters.is_empty()
                    && matches!(
                        resolve(trait_),
                        Some(CaptureMarker::Send | CaptureMarker::Sync)
                    )
            })
        })
        && matches!(declaration.items.as_slice(), [id]
            if matches!(index.get(id).map(|item| &item.inner),
                Some(ItemEnum::Function(function)) if !function.has_body))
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

    #[test]
    fn stored_object_lifetime_is_not_an_input_loan() {
        let object = DynTrait {
            traits: vec![rustdoc_types::PolyTrait {
                trait_: Path {
                    path: "FnMut".to_owned(),
                    id: Id(1),
                    args: Some(Box::new(GenericArgs::Parenthesized {
                        inputs: vec![Type::BorrowedRef {
                            lifetime: Some("'call".to_owned()),
                            is_mutable: true,
                            type_: Box::new(Type::Primitive("i64".to_owned())),
                        }],
                        output: None,
                    })),
                },
                generic_params: Vec::new(),
            }],
            lifetime: None,
        };
        let bound = &object.traits[0];
        let shape = CallShape::new(&bound.trait_, &bound.generic_params, Invocation::Mutable)
            .expect("parenthesized callable");
        assert_eq!(shape.borrowed_inputs(true).collect::<Vec<_>>(), [true]);
        assert_eq!(
            crate::traits::require_owned_object_lifetime(&object),
            Ok(())
        );
        let nonstatic = DynTrait {
            lifetime: Some("'env".to_owned()),
            ..object
        };
        assert_eq!(
            crate::traits::require_owned_object_lifetime(&nonstatic).unwrap_err(),
            "borrowed trait objects cannot cross an owning projected boundary"
        );
    }
}
