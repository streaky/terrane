//! Rust callable return classification, independent of caller execution.

use std::collections::HashMap;
use std::hash::BuildHasher;

use rustdoc_types::{
    AssocItemConstraintKind, Function, GenericArg, GenericArgs, GenericBound, Generics, Id, Item,
    ItemEnum, ItemKind, ItemSummary, Path, Term, Type,
};

mod applicability;

type Index = HashMap<Id, Item>;
type Paths = HashMap<Id, ItemSummary>;

/// The defining Rustdoc path of the standard futures-crate boxed alias.
pub const BOX_FUTURE_PATH: &str = "futures_core::future::BoxFuture";

/// A Rust async declaration is not the same as a synchronous factory whose
/// native return value is awaitable. Keep the signature and the return type
/// probe separate: the compiler projects awaitable calls, while the interface
/// must describe the actual declaration.
#[derive(Clone)]
pub struct Boundary<'a> {
    pub declared_async: bool,
    pub awaitable: Option<Awaitable<'a>>,
}

/// How a native return value provides its completion type.
#[derive(Clone)]
pub enum Awaitable<'a> {
    Boxed(Option<&'a Type>),
    Opaque(&'a Type),
    Concrete(ConcreteFuture<'a>),
    /// The owner has a candidate, but the return signature does not prove it applies.
    Unproven(&'a Path),
}

#[derive(Clone)]
pub struct ConcreteFuture<'a> {
    pub output: &'a Type,
    implementation: &'a rustdoc_types::Impl,
    path: &'a Path,
    bindings: applicability::Bindings<'a>,
    into_future: bool,
}

/// Native evidence about the concrete return's `IntoFuture` and expected Output.
#[derive(Clone, Copy)]
pub enum NativeApplication {
    Proven,
    /// A collection pass can explore this Output without claiming native evidence.
    Tentative,
    Inapplicable,
    Unknown,
}

/// Reject a candidate only when Rustdoc proves that its impl cannot apply.
/// Missing evidence still requires conversion or a native probe.
#[must_use]
pub fn is_definitely_inapplicable(
    implementation: &rustdoc_types::Impl,
    actual: &Path,
    scopes: [Option<&Generics>; 2],
    index: &Index,
    paths: &Paths,
) -> bool {
    matches!(
        applicability::applicable(implementation, actual, scopes, index, paths),
        applicability::Applicability::Inapplicable
    )
}

impl<'a> Boundary<'a> {
    #[must_use]
    pub fn classify(
        function: &'a Function,
        index: &'a Index,
        paths: &Paths,
        enclosing_generics: Option<&'a Generics>,
    ) -> Self {
        Self::classify_with(function, index, paths, enclosing_generics, |_, _| {
            NativeApplication::Unknown
        })
    }

    /// Consult additional evidence only where Rustdoc cannot decide applicability.
    /// `expected` is present only when the impl head supplies a documented Output
    /// with reliable substitutions. A positive proof must establish that Output.
    #[must_use]
    pub fn classify_with(
        function: &'a Function,
        index: &'a Index,
        paths: &Paths,
        enclosing_generics: Option<&'a Generics>,
        probe: impl FnMut(&'a Path, Option<&ConcreteFuture<'a>>) -> NativeApplication,
    ) -> Self {
        if function.header.is_async {
            // Rustdoc already describes the result of the declaration's await.
            return Self {
                declared_async: true,
                awaitable: None,
            };
        }
        let awaitable = function.sig.output.as_ref().and_then(|ty| match ty {
            Type::ImplTrait(bounds) => {
                bounds
                    .iter()
                    .find_map(|bound| match future_bound(bound, paths) {
                        Some(FutureBound::Output(Some(output))) => Some(Awaitable::Opaque(output)),
                        _ => None,
                    })
            }
            Type::ResolvedPath(path) if is_box_future(path, paths) => {
                Some(Awaitable::Boxed(type_arguments(path).next_back()))
            }
            Type::ResolvedPath(path) => concrete_future(
                path,
                index,
                paths,
                [Some(&function.generics), enclosing_generics],
                probe,
            ),
            _ => None,
        });
        Self {
            declared_async: false,
            awaitable,
        }
    }

    /// The compiler projects completion of either an async call or a future factory.
    #[must_use]
    pub fn awaits_completion(&self) -> bool {
        self.declared_async
            || self.awaitable.is_some() && !matches!(self.awaitable, Some(Awaitable::Unproven(_)))
    }

    /// The current projections have no representation for an escaping loan in
    /// an awaited result, even when a synchronous signature has a unique lender.
    ///
    /// # Errors
    /// Returns an error when an async call or future factory yields a borrowed
    /// result.
    pub fn validate_completion(&self, contains_borrowed_ref: bool) -> Result<(), &'static str> {
        if self.awaits_completion() && contains_borrowed_ref {
            return Err("borrowed result values cannot cross a projected boundary");
        }
        Ok(())
    }
}

impl Awaitable<'_> {
    /// A declaration cannot replace an awaitable owner with its Output or turn
    /// a synchronous factory into an `async fn`.
    #[must_use]
    pub fn interface_gap(&self) -> &'static str {
        match self {
            Self::Unproven(_) => {
                "cannot prove Rust future implementation applies to this return type"
            }
            Self::Opaque(_) => "opaque Rust Future return has no lossless interface representation",
            Self::Boxed(_) => "Rust BoxFuture return has no lossless interface representation",
            Self::Concrete(future) if future.into_future => {
                "Rust IntoFuture return has no interface representation for its Output relationship"
            }
            Self::Concrete(future) if future.has_nonstatic_lifetime_argument() => {
                "lifetime-bearing Rust Future return has no interface representation for its lender and Output relationship"
            }
            Self::Concrete(_) => {
                "Rust Future return has no interface representation for its Output relationship"
            }
        }
    }
}

impl<'a> ConcreteFuture<'a> {
    /// The documented declaration behind this Output, not proof of applicability.
    #[must_use]
    pub fn implementation(&self) -> &'a rustdoc_types::Impl {
        self.implementation
    }

    /// Interpret `Output` in the selected impl's scope, not the owner's scope:
    /// an impl can rename, reorder, or nest the owner's parameter slots.
    pub fn type_bindings(&self) -> impl Iterator<Item = (&'a str, &'a Type)> + '_ {
        self.bindings.types.iter().copied()
    }

    fn has_nonstatic_lifetime_argument(&self) -> bool {
        matches!(self.path.args.as_deref(), Some(GenericArgs::AngleBracketed { args, .. })
            if args.iter().any(|arg| matches!(arg, GenericArg::Lifetime(lifetime) if lifetime != "'static")))
    }
}

/// What a bound on the Rust `Future` trait establishes about its Output.
pub enum FutureBound<'a> {
    HigherRanked,
    MissingArguments,
    Output(Option<&'a Type>),
}

#[must_use]
pub fn future_bound<'a>(
    bound: &'a GenericBound,
    paths: &HashMap<Id, ItemSummary, impl BuildHasher>,
) -> Option<FutureBound<'a>> {
    let GenericBound::TraitBound {
        trait_,
        generic_params,
        ..
    } = bound
    else {
        return None;
    };
    if !path_is(trait_, paths, &["core", "future", "future", "Future"]) {
        return None;
    }
    if !generic_params.is_empty() {
        return Some(FutureBound::HigherRanked);
    }
    let Some(GenericArgs::AngleBracketed { constraints, .. }) = trait_.args.as_deref() else {
        return Some(FutureBound::MissingArguments);
    };
    Some(FutureBound::Output(constraints.iter().find_map(
        |constraint| {
            if constraint.name == "Output"
                && let AssocItemConstraintKind::Equality(Term::Type(output)) = &constraint.binding
            {
                Some(output)
            } else {
                None
            }
        },
    )))
}

fn concrete_future<'a>(
    path: &'a Path,
    index: &'a Index,
    paths: &Paths,
    scopes: [Option<&'a Generics>; 2],
    mut probe: impl FnMut(&'a Path, Option<&ConcreteFuture<'a>>) -> NativeApplication,
) -> Option<Awaitable<'a>> {
    let impls = match &index.get(&path.id)?.inner {
        ItemEnum::Struct(owner) => &owner.impls,
        ItemEnum::Enum(owner) => &owner.impls,
        ItemEnum::Union(owner) => &owner.impls,
        _ => return None,
    };
    let mut unproven = false;
    let mut tentative = None;
    for id in impls {
        let Some(ItemEnum::Impl(implementation)) = index.get(id).map(|item| &item.inner) else {
            continue;
        };
        // Rustdoc lists blanket IntoFuture candidates even when their predicate
        // is not established. Read the concrete implementation's Output instead.
        if implementation.blanket_impl.is_some() || implementation.is_negative {
            continue;
        }
        let Some(trait_) = implementation
            .trait_
            .as_ref()
            .and_then(|trait_| paths.get(&trait_.id))
        else {
            continue;
        };
        let into_future = segments_are(trait_, &["core", "future", "into_future", "IntoFuture"]);
        if trait_.kind != ItemKind::Trait
            || (!into_future
                && !segments_are(trait_, &["core", "future", "future", "Future"])
                && !segments_are(trait_, &["core", "future", "Future"])
                && !segments_are(trait_, &["std", "future", "Future"]))
        {
            continue;
        }
        let (bindings, rustdoc_proven) =
            match applicability::applicable(implementation, path, scopes, index, paths) {
                applicability::Applicability::Proven(bindings) => (Some(bindings), true),
                applicability::Applicability::Inapplicable => continue,
                applicability::Applicability::Unknown(bindings) => (bindings, false),
            };
        let mut candidate = None;
        for id in &implementation.items {
            if let Some(Item {
                name: Some(name),
                inner:
                    ItemEnum::AssocType {
                        type_: Some(output),
                        ..
                    },
                ..
            }) = index.get(id)
                && name == "Output"
            {
                candidate = bindings.map(|bindings| ConcreteFuture {
                    output,
                    implementation,
                    path,
                    bindings,
                    into_future,
                });
                break;
            }
        }
        if rustdoc_proven {
            if let Some(candidate) = candidate {
                return Some(Awaitable::Concrete(candidate));
            }
        } else {
            match probe(path, candidate.as_ref()) {
                NativeApplication::Inapplicable => continue,
                NativeApplication::Proven => {
                    if let Some(candidate) = candidate {
                        return Some(Awaitable::Concrete(candidate));
                    }
                }
                NativeApplication::Tentative => {
                    if tentative.is_none() {
                        tentative = candidate;
                    }
                }
                NativeApplication::Unknown => {}
            }
        }
        // Awaitability with no documented Output is also not projectable.
        unproven = true;
    }
    tentative
        .map(Awaitable::Concrete)
        .or_else(|| unproven.then_some(Awaitable::Unproven(path)))
}

fn is_box_future(path: &Path, paths: &Paths) -> bool {
    // A resolved summary records the defining crate, unlike the use-site
    // spelling (which can be a reexport or a local module of the same name).
    paths.get(&path.id).is_some_and(is_box_future_alias)
}

/// Identify the alias from its defining summary, not a facade or use-site path.
#[must_use]
pub fn is_box_future_alias(summary: &ItemSummary) -> bool {
    summary.kind == ItemKind::TypeAlias
        && summary
            .path
            .iter()
            .map(String::as_str)
            .eq(BOX_FUTURE_PATH.split("::"))
}

fn path_is(
    path: &Path,
    paths: &HashMap<Id, ItemSummary, impl BuildHasher>,
    expected: &[&str],
) -> bool {
    if let Some(summary) = paths
        .get(&path.id)
        .filter(|summary| !summary.path.is_empty())
    {
        segments_are(summary, expected)
    } else {
        path.path
            .trim_start_matches("crate::")
            .split("::")
            .eq(expected.iter().copied())
    }
}

fn segments_are(summary: &ItemSummary, expected: &[&str]) -> bool {
    summary
        .path
        .iter()
        .map(String::as_str)
        .eq(expected.iter().copied())
}

fn type_arguments(path: &Path) -> impl DoubleEndedIterator<Item = &Type> {
    let args = match path.args.as_deref() {
        Some(GenericArgs::AngleBracketed { args, .. }) => args.as_slice(),
        _ => &[],
    };
    args.iter().filter_map(|argument| match argument {
        GenericArg::Type(ty) => Some(ty),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustdoc_types::{
        Abi, AssocItemConstraint, FunctionHeader, FunctionSignature, TraitBoundModifier,
    };

    fn synchronous_factory(output: Type) -> Function {
        Function {
            sig: FunctionSignature {
                inputs: vec![],
                output: Some(output),
                is_c_variadic: false,
            },
            generics: Generics {
                params: vec![],
                where_predicates: vec![],
            },
            header: FunctionHeader {
                is_const: false,
                is_unsafe: false,
                is_async: false,
                abi: Abi::Rust,
            },
            has_body: true,
            default_unstable: None,
        }
    }

    #[test]
    fn opaque_future_factory_retains_completion_type() {
        let output = Type::Primitive("i64".into());
        let future_trait = Id(1);
        let mut paths = HashMap::from([(
            future_trait,
            ItemSummary {
                crate_id: 1,
                path: ["core", "future", "future", "Future"]
                    .map(str::to_owned)
                    .into(),
                kind: ItemKind::Trait,
            },
        )]);
        let index = HashMap::new();
        let factory = synchronous_factory(Type::ImplTrait(vec![GenericBound::TraitBound {
            trait_: Path {
                path: "FutureAlias".into(),
                id: future_trait,
                args: Some(Box::new(GenericArgs::AngleBracketed {
                    args: vec![],
                    constraints: vec![AssocItemConstraint {
                        name: "Output".into(),
                        args: None,
                        binding: AssocItemConstraintKind::Equality(Term::Type(output.clone())),
                    }],
                })),
            },
            generic_params: vec![],
            modifier: TraitBoundModifier::None,
        }]));

        let boundary = Boundary::classify(&factory, &index, &paths, None);
        assert!(!boundary.declared_async);
        assert!(boundary.awaits_completion());
        assert!(matches!(boundary.awaitable, Some(Awaitable::Opaque(found)) if *found == output));
        assert_eq!(
            boundary.awaitable.unwrap().interface_gap(),
            "opaque Rust Future return has no lossless interface representation",
        );

        paths.get_mut(&future_trait).unwrap().path[0] = "application".into();
        assert!(!Boundary::classify(&factory, &index, &paths, None).awaits_completion());
    }

    #[test]
    fn box_future_requires_its_defining_alias() {
        let id = Id(1);
        let output = Type::Primitive("bool".into());
        let path = |written: &str| {
            Type::ResolvedPath(Path {
                path: written.into(),
                id,
                args: Some(Box::new(GenericArgs::AngleBracketed {
                    args: vec![
                        GenericArg::Lifetime("'static".into()),
                        GenericArg::Type(output.clone()),
                    ],
                    constraints: vec![],
                })),
            })
        };
        let index = Index::new();
        let mut paths = Paths::from([(
            id,
            ItemSummary {
                crate_id: 1,
                path: ["futures_core", "future", "BoxFuture"]
                    .map(str::to_owned)
                    .into(),
                kind: ItemKind::TypeAlias,
            },
        )]);
        let reexport = synchronous_factory(path("renamed::FutureAlias"));
        assert!(matches!(
            Boundary::classify(&reexport, &index, &paths, None).awaitable,
            Some(Awaitable::Boxed(Some(found))) if *found == output
        ));

        let lookalike = synchronous_factory(path("futures_core::future::BoxFuture"));
        paths.get_mut(&id).unwrap().kind = ItemKind::Struct;
        assert!(!Boundary::classify(&lookalike, &index, &paths, None).awaits_completion());

        let alias = paths.get_mut(&id).unwrap();
        alias.kind = ItemKind::TypeAlias;
        alias.path.insert(0, "application".into());
        assert!(!Boundary::classify(&lookalike, &index, &paths, None).awaits_completion());

        paths.remove(&id);
        assert!(!Boundary::classify(&lookalike, &index, &paths, None).awaits_completion());
    }
}
