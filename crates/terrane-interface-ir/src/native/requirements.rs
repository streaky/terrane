//! Native declaration candidates that do not imply admission or applicability.

use std::collections::{BTreeMap, HashMap};

use rustdoc_types as rust;
use serde::{Deserialize, Serialize};
use terrane_ir_interop::receiver::{NativeReceiver, classify, split_self};

/// Extra native declarations keyed by public interface paths. An owner can
/// have several candidates; none is selected before instantiation.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeRequirements {
    pub constructors: BTreeMap<String, CallableCandidate>,
    pub into_future: BTreeMap<String, Vec<IntoFutureCandidate>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub borrowed_future_methods: BTreeMap<String, Vec<BorrowedFutureMethodCandidate>>,
}

impl NativeRequirements {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.constructors.is_empty()
            && self.into_future.is_empty()
            && self.borrowed_future_methods.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallableCandidate {
    pub path: Vec<String>,
    pub execution: Execution,
    pub generics: NativeGenerics,
    pub inputs: Vec<NativeParameter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<NativeType>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Execution {
    Sync,
    Const,
    Async,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeParameter {
    pub name: String,
    #[serde(rename = "type")]
    pub type_: NativeType,
}

/// A conditional `IntoFuture` impl, not evidence that any use satisfies it.
/// `output` describes the value of the await, not its implementation future.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntoFutureCandidate {
    #[serde(rename = "trait")]
    pub trait_: AppliedPath,
    pub self_type: NativeType,
    pub generics: NativeGenerics,
    pub output: NativeType,
}

/// A synchronous inherent method returning a nominal future that borrows its
/// shared receiver. Owner, inherent impl, method and Future impl binders are
/// separate scopes. Neither nominal identity nor a candidate proves that the
/// Future impl applies to any particular call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BorrowedFutureMethodCandidate {
    pub owner_generics: NativeGenerics,
    pub impl_generics: NativeGenerics,
    pub self_type: NativeType,
    pub method: CallableCandidate,
    /// A named method lifetime, or absent for receiver elision.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_lifetime: Option<String>,
    pub future: FutureCandidate,
}

/// The defining core Future impl and its associated completion type.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FutureCandidate {
    #[serde(rename = "trait")]
    pub trait_: AppliedPath,
    pub self_type: NativeType,
    pub generics: NativeGenerics,
    pub output: NativeType,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeGenerics {
    pub parameters: Vec<GenericParameter>,
    pub predicates: Vec<Predicate>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum GenericParameter {
    Lifetime {
        name: String,
        outlives: Vec<String>,
    },
    Type {
        name: String,
        bounds: Vec<Bound>,
        #[serde(skip_serializing_if = "Option::is_none")]
        default: Option<NativeType>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LifetimeBinder {
    pub name: String,
    pub outlives: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Predicate {
    Bound {
        for_lifetimes: Vec<LifetimeBinder>,
        subject: NativeType,
        bounds: Vec<Bound>,
    },
    Lifetime {
        lifetime: String,
        outlives: Vec<String>,
    },
    Equality {
        lhs: NativeType,
        rhs: NativeType,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Bound {
    Trait {
        for_lifetimes: Vec<LifetimeBinder>,
        #[serde(rename = "trait")]
        trait_: AppliedPath,
        modifier: BoundModifier,
    },
    Outlives {
        lifetime: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundModifier {
    None,
    Maybe,
    MaybeConst,
}

/// Definition path from Rustdoc's path table, not a use-site spelling or ID.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppliedPath {
    pub path: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<TypeArguments>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TypeArguments {
    AngleBracketed {
        arguments: Vec<TypeArgument>,
        bindings: Vec<AssociatedBinding>,
    },
    Parenthesized {
        inputs: Vec<NativeType>,
        #[serde(skip_serializing_if = "Option::is_none")]
        output: Option<Box<NativeType>>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TypeArgument {
    Lifetime {
        name: String,
    },
    Type {
        #[serde(rename = "type")]
        type_: NativeType,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssociatedBinding {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<TypeArguments>,
    pub requirement: AssociatedRequirement,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AssociatedRequirement {
    Equality {
        #[serde(rename = "type")]
        type_: NativeType,
    },
    Bounds {
        bounds: Vec<Bound>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum NativeType {
    Path {
        path: AppliedPath,
    },
    Parameter {
        name: String,
    },
    Primitive {
        name: String,
    },
    Tuple {
        elements: Vec<NativeType>,
    },
    Slice {
        element: Box<NativeType>,
    },
    Reference {
        #[serde(skip_serializing_if = "Option::is_none")]
        lifetime: Option<String>,
        mutability: ReferenceMutability,
        pointee: Box<NativeType>,
    },
    RawPointer {
        mutability: PointerMutability,
        pointee: Box<NativeType>,
    },
    Associated {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        arguments: Option<TypeArguments>,
        self_type: Box<NativeType>,
        #[serde(rename = "trait", skip_serializing_if = "Option::is_none")]
        trait_: Option<AppliedPath>,
    },
    Dynamic {
        traits: Vec<QuantifiedTrait>,
        #[serde(skip_serializing_if = "Option::is_none")]
        lifetime: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuantifiedTrait {
    pub for_lifetimes: Vec<LifetimeBinder>,
    #[serde(rename = "trait")]
    pub trait_: AppliedPath,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceMutability {
    Shared,
    Mutable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PointerMutability {
    Const,
    Mutable,
}

/// Conversion refuses an entire candidate when a required shape is unknown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unsupported(&'static str);

impl Unsupported {
    #[must_use]
    pub fn new(reason: &'static str) -> Self {
        Self(reason)
    }
}

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for Unsupported {}

pub struct Converter<'a> {
    paths: &'a HashMap<rust::Id, rust::ItemSummary>,
    public_path: Option<&'a PublicPath<'a>>,
    type_parameter: Option<&'a TypeParameter<'a>>,
    type_path: Option<&'a TypePath<'a>>,
}

type PublicPath<'a> = dyn Fn(&rust::Path) -> Option<Vec<String>> + 'a;
type TypeParameter<'a> = dyn Fn(&str) -> Option<Result<NativeType, Unsupported>> + 'a;
type TypePath<'a> = dyn Fn(&rust::Path) -> Option<Result<NativeType, Unsupported>> + 'a;

impl<'a> Converter<'a> {
    #[must_use]
    pub fn new(paths: &'a HashMap<rust::Id, rust::ItemSummary>) -> Self {
        Self {
            paths,
            public_path: None,
            type_parameter: None,
            type_path: None,
        }
    }

    /// Use nameable Rust spellings for compiler recipes while retaining the
    /// defining path table for identity-sensitive decisions.
    #[must_use]
    pub fn with_public_paths(
        paths: &'a HashMap<rust::Id, rust::ItemSummary>,
        public_path: &'a PublicPath<'a>,
    ) -> Self {
        Self {
            paths,
            public_path: Some(public_path),
            type_parameter: None,
            type_path: None,
        }
    }

    /// Override the conversion of resolved types, for example to expand a
    /// resolved type alias. Trait paths and identity checks are unaffected.
    #[must_use]
    pub fn with_type_paths(mut self, resolve: &'a TypePath<'a>) -> Self {
        self.type_path = Some(resolve);
        self
    }

    /// Substitute already-converted types in the current binder scope.
    #[must_use]
    pub fn with_native_parameters(mut self, resolve: &'a TypeParameter<'a>) -> Self {
        self.type_parameter = Some(resolve);
        self
    }

    /// `path` is the canonical Rust function definition path.
    ///
    /// # Errors
    /// Rejects unsupported call headers or any unrepresentable signature part.
    pub fn callable(
        &self,
        path: &[String],
        function: &rust::Function,
    ) -> Result<CallableCandidate, Unsupported> {
        if function.header.is_unsafe
            || function.header.abi != rust::Abi::Rust
            || function.sig.is_c_variadic
        {
            return Err(Unsupported("unsupported native callable header"));
        }
        let execution = if function.header.is_async {
            Execution::Async
        } else if function.header.is_const {
            Execution::Const
        } else {
            Execution::Sync
        };
        Ok(CallableCandidate {
            path: canonical_segments(path)?,
            execution,
            generics: self.generics(&function.generics)?,
            inputs: function
                .sig
                .inputs
                .iter()
                .map(|(name, type_)| {
                    Ok(NativeParameter {
                        name: name.clone(),
                        type_: self.type_(type_)?,
                    })
                })
                .collect::<Result<_, Unsupported>>()?,
            output: self.optional_type(function.sig.output.as_ref())?,
        })
    }

    /// `output` is the impl's associated `Output`, before substitution.
    ///
    /// # Errors
    /// Rejects anything but a documented, positive, explicit `IntoFuture`
    /// impl, or if its output, self type, or requirements cannot be retained.
    pub fn await_candidate(
        &self,
        implementation: &rust::Impl,
        output: &rust::Type,
    ) -> Result<IntoFutureCandidate, Unsupported> {
        let trait_ = self
            .explicit_await_trait(implementation)
            .ok_or(Unsupported("expected an explicit native IntoFuture impl"))?;
        Ok(IntoFutureCandidate {
            trait_: self.path(trait_)?,
            self_type: self.type_(&implementation.for_)?,
            generics: self.generics(&implementation.generics)?,
            output: self.type_(output)?,
        })
    }

    /// Retain the method declaration and an explicit conditional core Future
    /// impl for its nominal return. `future_output` is the documented
    /// associated Output in the Future impl scope, before substitution.
    ///
    /// # Errors
    /// Rejects unsupported callable or receiver shapes, unrelated nominal impls,
    /// and any unsupported part of either declaration. The caller must check
    /// method visibility and attributes and supply that method's actual impl.
    pub fn borrowed_future_method(
        &self,
        method_path: &[String],
        owner_generics: &rust::Generics,
        implementation: &rust::Impl,
        function: &rust::Function,
        future_impl: &rust::Impl,
        future_output: &rust::Type,
    ) -> Result<BorrowedFutureMethodCandidate, Unsupported> {
        if implementation.trait_.is_some() || !is_explicit_positive_impl(implementation) {
            return Err(Unsupported("expected an explicit inherent method impl"));
        }
        let rust::Type::ResolvedPath(owner) = &implementation.for_ else {
            return Err(Unsupported("expected a nominal native method owner"));
        };
        if !self.is_nominal(owner) {
            return Err(Unsupported("expected a nominal native method owner"));
        }
        let (returned, receiver_lifetime) = self.borrowed_future_return(function)?;
        let future_trait = self
            .explicit_future_trait(future_impl)
            .filter(|_| has_requirements(&future_impl.generics))
            .ok_or(Unsupported("expected a conditional native Future impl"))?;
        if !matches!(&future_impl.for_, rust::Type::ResolvedPath(target) if target.id == returned.id)
        {
            return Err(Unsupported("Future impl is for a different native owner"));
        }
        Ok(BorrowedFutureMethodCandidate {
            owner_generics: self.generics(owner_generics)?,
            impl_generics: self.generics(&implementation.generics)?,
            self_type: self.type_(&implementation.for_)?,
            method: self.callable(method_path, function)?,
            receiver_lifetime: receiver_lifetime.map(str::to_owned),
            future: FutureCandidate {
                trait_: self.path(future_trait)?,
                self_type: self.type_(&future_impl.for_)?,
                generics: self.generics(&future_impl.generics)?,
                output: self.type_(future_output)?,
            },
        })
    }

    /// Recognize the receiver loan before examining the nominal's Future impls.
    /// The second result is the named receiver lifetime, if not elided.
    ///
    /// # Errors
    /// Rejects unsupported signatures and methods with no unique shared
    /// receiver-tied lifetime in the nominal return.
    pub fn borrowed_future_return<'f>(
        &self,
        function: &'f rust::Function,
    ) -> Result<(&'f rust::Path, Option<&'f str>), Unsupported> {
        let (returned, receiver_lifetime) =
            self.shared_receiver_future_return(function)
                .ok_or(Unsupported(
                    "expected a receiver-tied nominal native future return",
                ))?;
        if let Some(lifetime) = receiver_lifetime
            && !function.generics.params.iter().any(|parameter| {
                parameter.name == lifetime
                    && matches!(parameter.kind, rust::GenericParamDefKind::Lifetime { .. })
            })
        {
            return Err(Unsupported("receiver lifetime is not bound by the method"));
        }
        if function.sig.inputs[1..]
            .iter()
            .any(|(_, type_)| !is_region_free_syntax(type_))
        {
            return Err(Unsupported(
                "borrowed future method has a non-receiver loan",
            ));
        }
        let Some(rust::GenericArgs::AngleBracketed { args, constraints }) =
            returned.args.as_deref()
        else {
            return Err(Unsupported("expected a nominal native future application"));
        };
        let mut lifetimes = args.iter().filter_map(|arg| match arg {
            rust::GenericArg::Lifetime(lifetime) => Some(lifetime.as_str()),
            _ => None,
        });
        if !lifetimes
            .next()
            .is_some_and(|lifetime| ReceiverRegion::new(receiver_lifetime).matches(lifetime))
        {
            return Err(Unsupported(
                "future return needs a direct receiver lifetime",
            ));
        }
        if !constraints.is_empty()
            || lifetimes.next().is_some()
            || args.iter().any(
                |arg| matches!(arg, rust::GenericArg::Type(type_) if !is_region_free_syntax(type_)),
            )
        {
            return Err(Unsupported(
                "future return is not solely tied to its receiver",
            ));
        }
        Ok((returned, receiver_lifetime))
    }

    /// Identify receiver loans for diagnostics, including unsupported nested loans.
    pub(crate) fn receiver_borrowed_future_return<'f>(
        &self,
        function: &'f rust::Function,
    ) -> Option<&'f rust::Path> {
        let (returned, lifetime) = self.shared_receiver_future_return(function)?;
        // Output elision uses the receiver's region, even with other inputs.
        ReceiverRegion::new(lifetime)
            .in_arguments(returned.args.as_deref())
            .then_some(returned)
    }

    fn shared_receiver_future_return<'f>(
        &self,
        function: &'f rust::Function,
    ) -> Option<(&'f rust::Path, Option<&'f str>)> {
        if function.header.is_async {
            return None;
        }
        let (receiver, _) = split_self(&function.sig.inputs);
        let NativeReceiver::Borrowed {
            mutable: false,
            lifetime,
        } = classify(receiver?, self.paths)?
        else {
            return None;
        };
        let lifetime = lifetime.filter(|lifetime| *lifetime != "'_");
        let rust::Type::ResolvedPath(returned) = function.sig.output.as_ref()? else {
            return None;
        };
        // A static receiver isn't a loan.
        (lifetime != Some("'static") && self.is_nominal(returned)).then_some((returned, lifetime))
    }

    fn is_nominal(&self, path: &rust::Path) -> bool {
        self.paths.get(&path.id).is_some_and(|summary| {
            matches!(
                summary.kind,
                rust::ItemKind::Struct | rust::ItemKind::Enum | rust::ItemKind::Union
            )
        })
    }

    /// Recognize positive explicit `Future` impls, not the `IntoFuture` blanket impl.
    #[must_use]
    pub fn is_future(&self, implementation: &rust::Impl) -> bool {
        self.explicit_future_trait(implementation).is_some()
    }

    fn explicit_future_trait<'i>(&self, implementation: &'i rust::Impl) -> Option<&'i rust::Path> {
        self.explicit_trait(implementation, &["core", "future", "future", "Future"])
    }

    pub(crate) fn is_into_future(&self, implementation: &rust::Impl) -> bool {
        self.explicit_await_trait(implementation).is_some()
    }

    fn explicit_await_trait<'i>(&self, implementation: &'i rust::Impl) -> Option<&'i rust::Path> {
        self.explicit_trait(
            implementation,
            &["core", "future", "into_future", "IntoFuture"],
        )
    }

    fn explicit_trait<'i>(
        &self,
        implementation: &'i rust::Impl,
        definition: &[&str],
    ) -> Option<&'i rust::Path> {
        if !is_explicit_positive_impl(implementation) {
            return None;
        }
        let path = implementation.trait_.as_ref()?;
        let summary = self.paths.get(&path.id)?;
        (summary.kind == rust::ItemKind::Trait
            && summary
                .path
                .iter()
                .map(String::as_str)
                .eq(definition.iter().copied()))
        .then_some(path)
    }

    /// # Errors
    /// Rejects a scope if any parameter, bound or predicate is unsupported.
    pub fn generics(&self, generics: &rust::Generics) -> Result<NativeGenerics, Unsupported> {
        Ok(NativeGenerics {
            parameters: generics
                .params
                .iter()
                .map(|parameter| self.parameter(parameter))
                .collect::<Result<_, _>>()?,
            predicates: generics
                .where_predicates
                .iter()
                .map(|predicate| self.predicate(predicate))
                .collect::<Result<_, _>>()?,
        })
    }

    fn parameter(
        &self,
        parameter: &rust::GenericParamDef,
    ) -> Result<GenericParameter, Unsupported> {
        match &parameter.kind {
            rust::GenericParamDefKind::Lifetime { outlives } => Ok(GenericParameter::Lifetime {
                name: parameter.name.clone(),
                outlives: outlives.clone(),
            }),
            rust::GenericParamDefKind::Type {
                bounds,
                default,
                is_synthetic: false,
            } => Ok(GenericParameter::Type {
                name: parameter.name.clone(),
                bounds: self.bounds(bounds)?,
                default: self.optional_type(default.as_ref())?,
            }),
            rust::GenericParamDefKind::Type { .. } => {
                Err(Unsupported("unsupported synthetic native type parameter"))
            }
            rust::GenericParamDefKind::Const { .. } => {
                Err(Unsupported("unsupported native const parameter"))
            }
        }
    }

    fn predicate(&self, predicate: &rust::WherePredicate) -> Result<Predicate, Unsupported> {
        Ok(match predicate {
            rust::WherePredicate::BoundPredicate {
                type_,
                bounds,
                generic_params,
            } => Predicate::Bound {
                for_lifetimes: lifetime_binders(generic_params)?,
                subject: self.type_(type_)?,
                bounds: self.bounds(bounds)?,
            },
            rust::WherePredicate::LifetimePredicate { lifetime, outlives } => Predicate::Lifetime {
                lifetime: lifetime.clone(),
                outlives: outlives.clone(),
            },
            rust::WherePredicate::EqPredicate { lhs, rhs } => Predicate::Equality {
                lhs: self.type_(lhs)?,
                rhs: self.equality_rhs(rhs)?,
            },
        })
    }

    fn bounds(&self, bounds: &[rust::GenericBound]) -> Result<Vec<Bound>, Unsupported> {
        bounds
            .iter()
            .map(|bound| {
                Ok(match bound {
                    rust::GenericBound::TraitBound {
                        trait_,
                        generic_params,
                        modifier,
                    } => Bound::Trait {
                        for_lifetimes: lifetime_binders(generic_params)?,
                        trait_: self.path(trait_)?,
                        modifier: match modifier {
                            rust::TraitBoundModifier::None => BoundModifier::None,
                            rust::TraitBoundModifier::Maybe => BoundModifier::Maybe,
                            rust::TraitBoundModifier::MaybeConst => BoundModifier::MaybeConst,
                        },
                    },
                    rust::GenericBound::Outlives(lifetime) => Bound::Outlives {
                        lifetime: lifetime.clone(),
                    },
                    rust::GenericBound::Use(_) => {
                        return Err(Unsupported("unsupported native precise capture bound"));
                    }
                })
            })
            .collect()
    }

    fn equality_rhs(&self, term: &rust::Term) -> Result<NativeType, Unsupported> {
        match term {
            rust::Term::Type(type_) => self.type_(type_),
            rust::Term::Constant(_) => Err(Unsupported("unsupported native constant equality")),
        }
    }

    fn path(&self, path: &rust::Path) -> Result<AppliedPath, Unsupported> {
        let summary = self
            .paths
            .get(&path.id)
            .ok_or(Unsupported("missing canonical native path"))?;
        Ok(AppliedPath {
            path: self
                .public_path
                .and_then(|resolve| resolve(path))
                .map_or_else(|| canonical_segments(&summary.path), Ok)?,
            arguments: self.optional_arguments(path.args.as_deref())?,
        })
    }

    fn optional_arguments(
        &self,
        args: Option<&rust::GenericArgs>,
    ) -> Result<Option<TypeArguments>, Unsupported> {
        args.map(|args| self.arguments(args)).transpose()
    }

    fn arguments(&self, args: &rust::GenericArgs) -> Result<TypeArguments, Unsupported> {
        Ok(match args {
            rust::GenericArgs::AngleBracketed { args, constraints } => {
                TypeArguments::AngleBracketed {
                    arguments: args
                        .iter()
                        .map(|argument| self.argument(argument))
                        .collect::<Result<_, _>>()?,
                    bindings: constraints
                        .iter()
                        .map(|constraint| self.associated_binding(constraint))
                        .collect::<Result<_, _>>()?,
                }
            }
            rust::GenericArgs::Parenthesized { inputs, output } => TypeArguments::Parenthesized {
                inputs: self.types(inputs)?,
                output: self.optional_type(output.as_ref())?.map(Box::new),
            },
            rust::GenericArgs::ReturnTypeNotation => {
                return Err(Unsupported("unsupported native return type notation"));
            }
        })
    }

    fn argument(&self, argument: &rust::GenericArg) -> Result<TypeArgument, Unsupported> {
        match argument {
            rust::GenericArg::Lifetime(name) => Ok(TypeArgument::Lifetime { name: name.clone() }),
            rust::GenericArg::Type(type_) => Ok(TypeArgument::Type {
                type_: self.type_(type_)?,
            }),
            rust::GenericArg::Const(_) | rust::GenericArg::Infer => {
                Err(Unsupported("unsupported native type argument"))
            }
        }
    }

    fn associated_binding(
        &self,
        constraint: &rust::AssocItemConstraint,
    ) -> Result<AssociatedBinding, Unsupported> {
        Ok(AssociatedBinding {
            name: constraint.name.clone(),
            arguments: self.optional_arguments(constraint.args.as_deref())?,
            requirement: match &constraint.binding {
                rust::AssocItemConstraintKind::Equality(term) => AssociatedRequirement::Equality {
                    type_: self.equality_rhs(term)?,
                },
                rust::AssocItemConstraintKind::Constraint(bounds) => {
                    AssociatedRequirement::Bounds {
                        bounds: self.bounds(bounds)?,
                    }
                }
            },
        })
    }

    fn optional_type(&self, type_: Option<&rust::Type>) -> Result<Option<NativeType>, Unsupported> {
        type_.map(|type_| self.type_(type_)).transpose()
    }

    fn types(&self, types: &[rust::Type]) -> Result<Vec<NativeType>, Unsupported> {
        types.iter().map(|type_| self.type_(type_)).collect()
    }

    /// Convert an impl's output after a simultaneous substitution of its type
    /// binders. Replacement types are already in the caller's scope: applying
    /// the impl substitutions to those again would corrupt binder swaps.
    ///
    /// # Errors
    /// Rejects an unrepresentable output or replacement type.
    pub fn type_with_parameters<'b>(
        &self,
        type_: &rust::Type,
        parameter: impl Fn(&str) -> Option<&'b rust::Type>,
    ) -> Result<NativeType, Unsupported> {
        let type_parameter = |name: &str| parameter(name).map(|type_| self.type_(type_));
        Converter {
            paths: self.paths,
            public_path: self.public_path,
            type_parameter: Some(&type_parameter),
            type_path: self.type_path,
        }
        .type_(type_)
    }

    /// # Errors
    /// Rejects unresolved identities or types outside this candidate model.
    pub fn type_(&self, type_: &rust::Type) -> Result<NativeType, Unsupported> {
        Ok(match type_ {
            rust::Type::ResolvedPath(path) => {
                if let Some(type_) = self.type_path.and_then(|resolve| resolve(path)) {
                    return type_;
                }
                NativeType::Path {
                    path: self.path(path)?,
                }
            }
            rust::Type::Generic(name) => {
                if let Some(type_) = self.type_parameter.and_then(|replace| replace(name)) {
                    return type_;
                }
                NativeType::Parameter { name: name.clone() }
            }
            rust::Type::Primitive(name) => NativeType::Primitive { name: name.clone() },
            rust::Type::Tuple(elements) => NativeType::Tuple {
                elements: self.types(elements)?,
            },
            rust::Type::Slice(element) => NativeType::Slice {
                element: Box::new(self.type_(element)?),
            },
            rust::Type::BorrowedRef {
                lifetime,
                is_mutable,
                type_,
            } => NativeType::Reference {
                lifetime: lifetime.clone(),
                mutability: if *is_mutable {
                    ReferenceMutability::Mutable
                } else {
                    ReferenceMutability::Shared
                },
                pointee: Box::new(self.type_(type_)?),
            },
            rust::Type::RawPointer { is_mutable, type_ } => NativeType::RawPointer {
                mutability: if *is_mutable {
                    PointerMutability::Mutable
                } else {
                    PointerMutability::Const
                },
                pointee: Box::new(self.type_(type_)?),
            },
            rust::Type::QualifiedPath {
                name,
                args,
                self_type,
                trait_,
            } => NativeType::Associated {
                name: name.clone(),
                arguments: self.optional_arguments(args.as_deref())?,
                self_type: Box::new(self.type_(self_type)?),
                trait_: trait_.as_ref().map(|path| self.path(path)).transpose()?,
            },
            rust::Type::DynTrait(dynamic) => NativeType::Dynamic {
                traits: dynamic
                    .traits
                    .iter()
                    .map(|trait_| {
                        Ok(QuantifiedTrait {
                            for_lifetimes: lifetime_binders(&trait_.generic_params)?,
                            trait_: self.path(&trait_.trait_)?,
                        })
                    })
                    .collect::<Result<_, Unsupported>>()?,
                lifetime: dynamic.lifetime.clone(),
            },
            rust::Type::FunctionPointer(_)
            | rust::Type::Array { .. }
            | rust::Type::Pat { .. }
            | rust::Type::ImplTrait(_)
            | rust::Type::Infer => return Err(Unsupported("unsupported native type")),
        })
    }
}

pub(crate) fn is_explicit_positive_impl(implementation: &rust::Impl) -> bool {
    !implementation.is_negative
        && !implementation.is_synthetic
        && !implementation.is_unsafe
        && implementation.blanket_impl.is_none()
}

pub(crate) fn has_requirements(generics: &rust::Generics) -> bool {
    !generics.where_predicates.is_empty()
        || generics
            .params
            .iter()
            .any(|parameter| match &parameter.kind {
                rust::GenericParamDefKind::Type { bounds, .. } => !bounds.is_empty(),
                rust::GenericParamDefKind::Lifetime { outlives } => !outlives.is_empty(),
                rust::GenericParamDefKind::Const { .. } => false,
            })
}

// This syntax walk only determines whether to report a requirements gap.
// Admission still requires a single, direct lifetime on the return carrier.
#[derive(Clone, Copy)]
struct ReceiverRegion<'a> {
    named: Option<&'a str>,
    elided: bool,
}

impl<'a> ReceiverRegion<'a> {
    fn new(named: Option<&'a str>) -> Self {
        Self {
            named,
            elided: true,
        }
    }

    fn matches(self, lifetime: &str) -> bool {
        (self.elided && lifetime == "'_") || self.named == Some(lifetime)
    }

    fn in_type(self, type_: &rust::Type) -> bool {
        match type_ {
            rust::Type::BorrowedRef {
                lifetime, type_, ..
            } => self.matches(lifetime.as_deref().unwrap_or("'_")) || self.in_type(type_),
            rust::Type::ResolvedPath(path) => self.in_arguments(path.args.as_deref()),
            rust::Type::QualifiedPath {
                args,
                self_type,
                trait_,
                ..
            } => {
                self.in_type(self_type)
                    || self.in_arguments(args.as_deref())
                    || trait_
                        .as_ref()
                        .is_some_and(|path| self.in_arguments(path.args.as_deref()))
            }
            rust::Type::Tuple(elements) => elements.iter().any(|element| self.in_type(element)),
            rust::Type::Slice(type_)
            | rust::Type::Array { type_, .. }
            | rust::Type::RawPointer { type_, .. }
            | rust::Type::Pat { type_, .. } => self.in_type(type_),
            rust::Type::DynTrait(object) => {
                object
                    .lifetime
                    .as_deref()
                    .is_some_and(|lifetime| self.matches(lifetime))
                    || object
                        .traits
                        .iter()
                        .any(|bound| self.in_arguments(bound.trait_.args.as_deref()))
            }
            rust::Type::ImplTrait(bounds) => bounds.iter().any(|bound| self.in_bound(bound)),
            rust::Type::FunctionPointer(pointer) => {
                // Function signatures bind elided lifetimes independently.
                let region = Self {
                    elided: false,
                    ..self
                };
                region.named.is_some()
                    && (pointer.sig.inputs.iter().any(|(_, ty)| region.in_type(ty))
                        || pointer
                            .sig
                            .output
                            .as_ref()
                            .is_some_and(|ty| region.in_type(ty)))
            }
            rust::Type::Generic(_) | rust::Type::Primitive(_) | rust::Type::Infer => false,
        }
    }

    fn in_arguments(self, arguments: Option<&rust::GenericArgs>) -> bool {
        match arguments {
            Some(rust::GenericArgs::AngleBracketed { args, constraints }) => {
                args.iter().any(|argument| match argument {
                    rust::GenericArg::Lifetime(lifetime) => self.matches(lifetime),
                    rust::GenericArg::Type(type_) => self.in_type(type_),
                    rust::GenericArg::Const(_) | rust::GenericArg::Infer => false,
                }) || constraints.iter().any(|constraint| {
                    self.in_arguments(constraint.args.as_deref())
                        || match &constraint.binding {
                            rust::AssocItemConstraintKind::Equality(rust::Term::Type(type_)) => {
                                self.in_type(type_)
                            }
                            rust::AssocItemConstraintKind::Constraint(bounds) => {
                                bounds.iter().any(|bound| self.in_bound(bound))
                            }
                            rust::AssocItemConstraintKind::Equality(rust::Term::Constant(_)) => {
                                false
                            }
                        }
                })
            }
            Some(rust::GenericArgs::Parenthesized { inputs, output }) => {
                // The Fn trait's callable syntax has the same elision boundary.
                let region = Self {
                    elided: false,
                    ..self
                };
                region.named.is_some()
                    && (inputs.iter().any(|ty| region.in_type(ty))
                        || output.as_ref().is_some_and(|ty| region.in_type(ty)))
            }
            Some(rust::GenericArgs::ReturnTypeNotation) | None => false,
        }
    }

    fn in_bound(self, bound: &rust::GenericBound) -> bool {
        match bound {
            rust::GenericBound::TraitBound { trait_, .. } => self.in_arguments(trait_.args.as_deref()),
            rust::GenericBound::Outlives(lifetime) => self.matches(lifetime),
            rust::GenericBound::Use(captures) => captures.iter().any(|capture| {
                matches!(capture, rust::PreciseCapturingArg::Lifetime(lifetime) if self.matches(lifetime))
            }),
        }
    }
}

// Only inspect signature syntax; a use-site proof still checks concrete
// generic substitutions. In the signature itself no other region may be
// introduced by nested arguments, references, or object bounds.
fn is_region_free_syntax(type_: &rust::Type) -> bool {
    fn arguments_are_region_free(args: Option<&rust::GenericArgs>) -> bool {
        match args {
            None => true,
            Some(rust::GenericArgs::AngleBracketed { args, constraints }) => {
                constraints.is_empty()
                    && args.iter().all(|argument| {
                        matches!(argument, rust::GenericArg::Type(type_) if is_region_free_syntax(type_))
                    })
            }
            _ => false,
        }
    }

    match type_ {
        rust::Type::Primitive(_) | rust::Type::Generic(_) => true,
        rust::Type::Tuple(elements) => elements.iter().all(is_region_free_syntax),
        rust::Type::Slice(type_) | rust::Type::RawPointer { type_, .. } => {
            is_region_free_syntax(type_)
        }
        rust::Type::ResolvedPath(path) => arguments_are_region_free(path.args.as_deref()),
        rust::Type::QualifiedPath {
            args,
            self_type,
            trait_,
            ..
        } => {
            is_region_free_syntax(self_type)
                && arguments_are_region_free(args.as_deref())
                && trait_
                    .as_ref()
                    .is_none_or(|trait_| arguments_are_region_free(trait_.args.as_deref()))
        }
        rust::Type::DynTrait(dynamic) => {
            dynamic
                .lifetime
                .as_deref()
                .is_none_or(|lifetime| lifetime == "'static")
                && dynamic.traits.iter().all(|trait_| {
                    trait_.generic_params.is_empty()
                        && arguments_are_region_free(trait_.trait_.args.as_deref())
                })
        }
        _ => false,
    }
}

fn lifetime_binders(
    parameters: &[rust::GenericParamDef],
) -> Result<Vec<LifetimeBinder>, Unsupported> {
    parameters
        .iter()
        .map(|parameter| match &parameter.kind {
            rust::GenericParamDefKind::Lifetime { outlives } => Ok(LifetimeBinder {
                name: parameter.name.clone(),
                outlives: outlives.clone(),
            }),
            _ => Err(Unsupported("expected higher-ranked native lifetime binder")),
        })
        .collect()
}

fn canonical_segments(path: &[String]) -> Result<Vec<String>, Unsupported> {
    if path.is_empty() || path.iter().any(String::is_empty) {
        return Err(Unsupported("missing canonical native path segments"));
    }
    Ok(path.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segments(path: &str) -> Vec<String> {
        path.split("::").map(str::to_owned).collect()
    }

    fn paths() -> HashMap<rust::Id, rust::ItemSummary> {
        use rust::ItemKind::{Struct, Trait, TypeAlias};

        [
            (1, "server::Serve", Struct),
            (2, "tower_service::Service", Trait),
            (3, "server::IncomingStream", Struct),
            (4, "core::marker::Send", Trait),
            (5, "core::future::into_future::IntoFuture", Trait),
            (6, "std::io::error::Result", TypeAlias),
            (7, "other::IntoFuture", Trait),
        ]
        .into_iter()
        .map(|(id, path, kind)| {
            let summary = rust::ItemSummary {
                crate_id: u32::from(id != 1 && id != 3),
                path: segments(path),
                kind,
            };
            (rust::Id(id), summary)
        })
        .collect()
    }

    fn path(
        id: u32,
        args: Vec<rust::GenericArg>,
        constraints: Vec<rust::AssocItemConstraint>,
    ) -> rust::Path {
        let args = (!args.is_empty() || !constraints.is_empty())
            .then(|| Box::new(rust::GenericArgs::AngleBracketed { args, constraints }));
        // This spelling is intentionally not a stable identity.
        rust::Path {
            path: "imported_alias".into(),
            id: rust::Id(id),
            args,
        }
    }

    fn lifetime() -> rust::GenericParamDef {
        rust::GenericParamDef {
            name: "'connection".into(),
            kind: rust::GenericParamDefKind::Lifetime { outlives: vec![] },
        }
    }

    fn parameter(name: &str) -> rust::Type {
        rust::Type::Generic(name.into())
    }

    fn applied_service(response: rust::Type) -> rust::Path {
        use rust::{AssocItemConstraint, AssocItemConstraintKind, GenericArg};

        let stream = rust::Type::ResolvedPath(path(
            3,
            vec![
                GenericArg::Lifetime("'connection".into()),
                GenericArg::Type(parameter("L")),
            ],
            vec![],
        ));
        let binding = AssocItemConstraint {
            name: "Response".into(),
            args: None,
            binding: AssocItemConstraintKind::Equality(rust::Term::Type(response)),
        };
        path(2, vec![GenericArg::Type(stream)], vec![binding])
    }

    fn trait_bound(
        trait_: rust::Path,
        generic_params: Vec<rust::GenericParamDef>,
    ) -> rust::GenericBound {
        rust::GenericBound::TraitBound {
            trait_,
            generic_params,
            modifier: rust::TraitBoundModifier::None,
        }
    }

    fn function(response: rust::Type) -> rust::Function {
        let names = ["L", "M", "S"];
        let return_args = names
            .map(|name| rust::GenericArg::Type(parameter(name)))
            .to_vec();
        rust::Function {
            sig: rust::FunctionSignature {
                inputs: ["listener", "make_service"]
                    .into_iter()
                    .zip(names)
                    .map(|(name, binder)| (name.into(), parameter(binder)))
                    .collect(),
                output: Some(rust::Type::ResolvedPath(path(1, return_args, vec![]))),
                is_c_variadic: false,
            },
            generics: rust::Generics {
                params: names
                    .into_iter()
                    .map(|name| rust::GenericParamDef {
                        name: name.into(),
                        kind: rust::GenericParamDefKind::Type {
                            bounds: vec![],
                            default: None,
                            is_synthetic: false,
                        },
                    })
                    .collect(),
                where_predicates: vec![rust::WherePredicate::BoundPredicate {
                    type_: parameter("M"),
                    bounds: vec![trait_bound(applied_service(response), vec![lifetime()])],
                    generic_params: vec![],
                }],
            },
            header: rust::FunctionHeader {
                is_const: false,
                is_unsafe: false,
                is_async: false,
                abi: rust::Abi::Rust,
            },
            has_body: true,
            default_unstable: None,
        }
    }

    fn await_implementation(function: &rust::Function) -> rust::Impl {
        let mut generics = function.generics.clone();
        let mut service = applied_service(parameter("S"));
        let Some(rust::GenericArgs::AngleBracketed { constraints, .. }) =
            service.args.as_deref_mut()
        else {
            panic!("fixture should apply a trait argument");
        };
        constraints.clear();
        generics
            .where_predicates
            .push(rust::WherePredicate::BoundPredicate {
                type_: rust::Type::QualifiedPath {
                    name: "Future".into(),
                    args: None,
                    self_type: Box::new(parameter("M")),
                    trait_: Some(service),
                },
                bounds: vec![trait_bound(path(4, vec![], vec![]), vec![])],
                generic_params: vec![lifetime()],
            });
        rust::Impl {
            is_unsafe: false,
            generics,
            provided_trait_methods: vec![],
            trait_: Some(path(5, vec![], vec![])),
            for_: function.sig.output.clone().unwrap(),
            items: vec![],
            is_negative: false,
            is_synthetic: false,
            blanket_impl: None,
        }
    }

    #[test]
    fn construction_and_await_have_distinct_bounds() {
        let paths = paths();
        let converter = Converter::new(&paths);
        let function = function(parameter("S"));
        let implementation = await_implementation(&function);
        let output = rust::Type::ResolvedPath(path(
            6,
            vec![rust::GenericArg::Type(rust::Type::Tuple(vec![]))],
            vec![],
        ));
        let callable = converter
            .callable(&segments("server::serve"), &function)
            .unwrap();
        let awaitable = converter.await_candidate(&implementation, &output).unwrap();
        assert_eq!(callable.execution, Execution::Sync);
        assert_eq!(callable.output.as_ref(), Some(&awaitable.self_type));
        assert_eq!(
            awaitable.trait_.path,
            segments("core::future::into_future::IntoFuture"),
        );
        assert!(matches!(
            &awaitable.output,
            NativeType::Path { path: AppliedPath {
                path, arguments: Some(TypeArguments::AngleBracketed {
                    arguments, bindings,
                }),
            }} if path == &segments("std::io::error::Result") && bindings.is_empty()
                && arguments.as_slice() == [TypeArgument::Type {
                    type_: NativeType::Tuple { elements: vec![] },
                }]
        ));
        assert_make_service(&callable);
        assert_await_and_round_trip(callable, awaitable);
    }

    fn assert_make_service(callable: &CallableCandidate) {
        let [
            Predicate::Bound {
                for_lifetimes: lifetimes,
                bounds,
                ..
            },
        ] = callable.generics.predicates.as_slice()
        else {
            panic!("construction should retain its make-service bound");
        };
        assert_eq!(lifetimes.as_slice(), &[]);
        let [
            Bound::Trait {
                for_lifetimes,
                trait_,
                ..
            },
        ] = bounds.as_slice()
        else {
            panic!("the quantifier applies to the make-service trait bound");
        };
        assert_eq!(for_lifetimes[0].name, "'connection");
        assert_eq!(trait_.path, segments("tower_service::Service"));
        let Some(TypeArguments::AngleBracketed {
            arguments,
            bindings,
        }) = &trait_.arguments
        else {
            panic!("expected applied service");
        };
        assert!(matches!(
            arguments.as_slice(),
            [TypeArgument::Type { type_: NativeType::Path { path } }]
                if path.path == segments("server::IncomingStream")
                    && matches!(
                        &path.arguments,
                        Some(TypeArguments::AngleBracketed { arguments, .. })
                            if matches!(arguments.as_slice(), [
                                TypeArgument::Lifetime { name: lifetime },
                                TypeArgument::Type { type_: NativeType::Parameter {
                                    name: listener,
                                } },
                            ] if lifetime == "'connection" && listener == "L")
                    )
        ));
        assert!(matches!(
            bindings.as_slice(),
            [AssociatedBinding {
                name, requirement: AssociatedRequirement::Equality {
                    type_: NativeType::Parameter { name: response },
                }, ..
            }] if name == "Response" && response == "S"
        ));
    }

    fn assert_await_and_round_trip(callable: CallableCandidate, awaitable: IntoFutureCandidate) {
        let [
            construction,
            Predicate::Bound {
                for_lifetimes,
                subject:
                    NativeType::Associated {
                        name,
                        self_type,
                        trait_: Some(trait_),
                        ..
                    },
                bounds,
            },
        ] = awaitable.generics.predicates.as_slice()
        else {
            panic!("await should retain the additional projected future bound");
        };
        assert_eq!(construction, &callable.generics.predicates[0]);
        assert_eq!(for_lifetimes[0].name, "'connection");
        assert_eq!(name, "Future");
        assert!(matches!(
            &**self_type, NativeType::Parameter { name } if name == "M"
        ));
        assert_eq!(trait_.path, segments("tower_service::Service"));
        assert!(matches!(
            bounds.as_slice(), [Bound::Trait { trait_, for_lifetimes, .. }]
                if trait_.path == segments("core::marker::Send")
                    && for_lifetimes.is_empty()
        ));

        let model = NativeRequirements {
            constructors: BTreeMap::from([("/deps/server/serve".into(), callable)]),
            into_future: BTreeMap::from([("/deps/server/Serve".into(), vec![awaitable])]),
            borrowed_future_methods: BTreeMap::new(),
        };
        let yaml = crate::write_native_requirements(&model).unwrap();
        let wire = crate::yaml_parse::parse(&yaml).unwrap();
        assert_eq!(wire["format"], "terrane-native-requirements/1");
        assert!(
            wire["requirements"]
                .get("borrowed_future_methods")
                .is_none()
        );
        let round_trip = crate::read_native_requirements(&yaml).unwrap();
        assert_eq!(round_trip, model);
    }

    #[test]
    fn substituted_type_keeps_recursive_path_override() {
        let paths = paths();
        let alias_parameter = |name: &str| {
            (name == "E").then(|| {
                Ok(NativeType::Primitive {
                    name: "bool".into(),
                })
            })
        };
        let resolve = |applied: &rust::Path| {
            (applied.id == rust::Id(6)).then(|| {
                Converter::new(&paths)
                    .with_native_parameters(&alias_parameter)
                    .type_(&rust::Type::Tuple(vec![parameter("E")]))
            })
        };
        let replacement = rust::Type::ResolvedPath(path(
            1,
            vec![rust::GenericArg::Type(rust::Type::ResolvedPath(path(
                6,
                vec![],
                vec![],
            )))],
            vec![],
        ));
        let converted = Converter::new(&paths)
            .with_type_paths(&resolve)
            .type_with_parameters(&parameter("A"), |name| {
                (name == "A").then_some(&replacement)
            })
            .unwrap();
        assert_eq!(
            converted,
            NativeType::Path {
                path: AppliedPath {
                    path: segments("server::Serve"),
                    arguments: Some(TypeArguments::AngleBracketed {
                        arguments: vec![TypeArgument::Type {
                            type_: NativeType::Tuple {
                                elements: vec![NativeType::Primitive {
                                    name: "bool".into()
                                }],
                            },
                        }],
                        bindings: Vec::new(),
                    }),
                },
            },
        );
    }

    #[test]
    fn rejects_unresolved_or_unsupported_nested_bounds() {
        let paths = paths();
        let converter = Converter::new(&paths);
        let identity = segments("server::serve");
        let missing = rust::Type::ResolvedPath(path(99, vec![], vec![]));
        let unresolved = function(missing);
        assert_eq!(
            converter.callable(&identity, &unresolved),
            Err(Unsupported("missing canonical native path"))
        );
        assert_eq!(
            converter.callable(&identity, &function(rust::Type::Infer)),
            Err(Unsupported("unsupported native type"))
        );
        let mut scoped = function(parameter("S"));
        let type_parameter = scoped.generics.params[0].clone();
        let rust::WherePredicate::BoundPredicate { generic_params, .. } =
            &mut scoped.generics.where_predicates[0]
        else {
            panic!("fixture should contain a bound");
        };
        generic_params.push(type_parameter);
        assert_eq!(
            converter.callable(&identity, &scoped),
            Err(Unsupported("expected higher-ranked native lifetime binder"))
        );
    }

    #[test]
    fn rejects_into_future_lookalikes_and_bad_bounds() {
        let paths = paths();
        let converter = Converter::new(&paths);
        let function = function(parameter("S"));
        let mut implementation = await_implementation(&function);
        let output = rust::Type::Tuple(vec![]);
        implementation
            .generics
            .where_predicates
            .push(rust::WherePredicate::BoundPredicate {
                type_: parameter("M"),
                bounds: vec![rust::GenericBound::Use(vec![])],
                generic_params: vec![],
            });
        assert_eq!(
            converter.await_candidate(&implementation, &output),
            Err(Unsupported("unsupported native precise capture bound"))
        );
        implementation.trait_ = Some(path(7, vec![], vec![]));
        assert_eq!(
            converter.await_candidate(&implementation, &output),
            Err(Unsupported("expected an explicit native IntoFuture impl"))
        );
    }
}
