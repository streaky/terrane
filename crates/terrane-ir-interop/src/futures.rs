//! Rust callable return classification, independent of caller execution.

use std::collections::HashMap;

use rustdoc_types::{
    AssocItemConstraintKind, Function, GenericArg, GenericArgs, GenericBound, GenericParamDefKind,
    Id, Item, ItemEnum, ItemSummary, Path, Struct, Term, Type,
};

/// A Rust async declaration is not the same as a synchronous factory whose
/// native return value is awaitable. Keep the signature and the return type
/// probe separate: the compiler projects awaitable calls, while the interface
/// must describe the actual declaration.
#[derive(Clone, Copy)]
pub struct Boundary<'a> {
    pub declared_async: bool,
    pub awaitable: Option<Awaitable<'a>>,
}

/// How a native return value provides its completion type.
#[derive(Clone, Copy)]
pub enum Awaitable<'a> {
    Boxed(Option<&'a Type>),
    Opaque(&'a Type),
    Concrete(ConcreteFuture<'a>),
}

#[derive(Clone, Copy)]
pub struct ConcreteFuture<'a> {
    pub output: &'a Type,
    path: &'a Path,
    owner: &'a Struct,
    into_future: bool,
}

impl<'a> Boundary<'a> {
    pub fn classify(
        function: &'a Function,
        index: &'a HashMap<Id, Item>,
        paths: &HashMap<Id, ItemSummary>,
    ) -> Self {
        let awaitable = function.sig.output.as_ref().and_then(|ty| match ty {
            Type::ImplTrait(bounds) => {
                bounds
                    .iter()
                    .find_map(|bound| match future_bound(bound, paths) {
                        Some(FutureBound::Output(Some(output))) => Some(Awaitable::Opaque(output)),
                        _ => None,
                    })
            }
            Type::ResolvedPath(path)
                if path_is(path, paths, &["futures_core", "future", "BoxFuture"]) =>
            {
                Some(Awaitable::Boxed(type_arguments(path).next_back()))
            }
            Type::ResolvedPath(path) => {
                concrete_future(path, index, paths).map(Awaitable::Concrete)
            }
            _ => None,
        });
        Self {
            declared_async: function.header.is_async,
            awaitable,
        }
    }

    /// The compiler projects completion of either an async call or a future factory.
    #[must_use]
    pub fn awaits_completion(self) -> bool {
        self.declared_async || self.awaitable.is_some()
    }

    /// The current projections have no representation for an escaping loan in
    /// an awaited result, even when a synchronous signature has a unique lender.
    pub fn validate_completion(self, contains_borrowed_ref: bool) -> Result<(), &'static str> {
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
    pub fn interface_gap(self) -> &'static str {
        match self {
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
    /// Preserve the concrete owner's substitutions when interpreting its
    /// associated Output. Lifetimes are deliberately not zipped as type params.
    pub fn type_bindings(self) -> impl Iterator<Item = (&'a str, &'a Type)> {
        self.owner
            .generics
            .params
            .iter()
            .filter(|parameter| matches!(parameter.kind, GenericParamDefKind::Type { .. }))
            .map(|parameter| parameter.name.as_str())
            .zip(type_arguments(self.path))
    }

    fn has_nonstatic_lifetime_argument(self) -> bool {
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

pub fn future_bound<'a>(
    bound: &'a GenericBound,
    paths: &HashMap<Id, ItemSummary>,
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
    index: &'a HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
) -> Option<ConcreteFuture<'a>> {
    let ItemEnum::Struct(owner) = &index.get(&path.id)?.inner else {
        return None;
    };
    for id in &owner.impls {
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
        if !into_future
            && !segments_are(trait_, &["core", "future", "future", "Future"])
            && !segments_are(trait_, &["core", "future", "Future"])
            && !segments_are(trait_, &["std", "future", "Future"])
        {
            continue;
        }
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
                return Some(ConcreteFuture {
                    output,
                    path,
                    owner,
                    into_future,
                });
            }
        }
    }
    None
}

fn path_is(path: &Path, paths: &HashMap<Id, ItemSummary>, expected: &[&str]) -> bool {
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
        Abi, AssocItemConstraint, FunctionHeader, FunctionSignature, Generics, ItemKind,
        TraitBoundModifier,
    };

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
        let factory = Function {
            sig: FunctionSignature {
                inputs: vec![],
                output: Some(Type::ImplTrait(vec![GenericBound::TraitBound {
                    trait_: Path {
                        path: "FutureAlias".into(),
                        id: future_trait,
                        args: Some(Box::new(GenericArgs::AngleBracketed {
                            args: vec![],
                            constraints: vec![AssocItemConstraint {
                                name: "Output".into(),
                                args: None,
                                binding: AssocItemConstraintKind::Equality(Term::Type(
                                    output.clone(),
                                )),
                            }],
                        })),
                    },
                    generic_params: vec![],
                    modifier: TraitBoundModifier::None,
                }])),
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
        };

        let boundary = Boundary::classify(&factory, &index, &paths);
        assert!(!boundary.declared_async);
        assert!(boundary.awaits_completion());
        assert!(matches!(boundary.awaitable, Some(Awaitable::Opaque(found)) if *found == output));
        assert_eq!(
            boundary.awaitable.unwrap().interface_gap(),
            "opaque Rust Future return has no lossless interface representation",
        );

        paths.get_mut(&future_trait).unwrap().path[0] = "application".into();
        assert!(!Boundary::classify(&factory, &index, &paths).awaits_completion());
    }
}
