//! Native binding contracts are separate from the public callable interface.
//! Neither the binding nor its declaration key depends on documentation or bodies.

use std::collections::HashMap;

use rustdoc_types::{Abi, Id, ItemSummary, Type as RustType};
use serde::{Deserialize, Serialize};
use terrane_ir_interop::receiver::{NativeReceiver, classify, split_self};

use crate::{Function, Generic, Param, Receiver, Type};

pub mod operations;
pub mod requirements;

/// Identity in the caller-visible graph, not a Rust path or an item-table index.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclarationId {
    namespace: String,
    owner: Option<String>,
    name: String,
}

impl DeclarationId {
    pub fn function(namespace: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            namespace: namespace.into(),
            owner: None,
            name: name.into(),
        }
    }

    pub fn method(
        namespace: impl Into<String>,
        owner: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            namespace: namespace.into(),
            owner: Some(owner.into()),
            name: name.into(),
        }
    }

    #[must_use]
    pub fn matches_function(&self, namespace: &str, name: &str) -> bool {
        self.namespace == namespace && self.owner.is_none() && self.name == name
    }

    #[must_use]
    pub fn matches_method(&self, namespace: &str, owner: &str, name: &str) -> bool {
        self.namespace == namespace && self.owner.as_deref() == Some(owner) && self.name == name
    }
}

/// Opaque identity supplied by resolution of the exact native build. A package
/// name, version, Rustdoc item ID or projection-demand key is not sufficient.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ResolvedBuildId(String);

impl ResolvedBuildId {
    pub fn new(identity: impl Into<String>) -> Self {
        Self(identity.into())
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Structural fingerprint of a callable's public contract. Equality checks the
/// actual semantic fields rather than relying on a hash of rendered source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallableSignature {
    pub receiver: Receiver,
    pub generics: Vec<Generic>,
    pub params: Vec<Param>,
    pub result: Option<Type>,
    pub throws: Option<Type>,
    pub is_async: bool,
}

impl From<&Function> for CallableSignature {
    fn from(function: &Function) -> Self {
        Self {
            receiver: function.receiver,
            generics: function.generics.clone(),
            params: function.params.clone(),
            result: function.result.clone(),
            throws: function.throws.clone(),
            is_async: function.is_async,
        }
    }
}

/// A callable's semantic declaration, independent of the operation plan.
/// Producers with additional typed signature information may retain it in
/// `Signature` rather than erase it to fit the portable interface model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicCallable<Signature = CallableSignature> {
    pub id: DeclarationId,
    pub signature: Signature,
}

impl PublicCallable {
    #[must_use]
    pub fn new(id: DeclarationId, function: &Function) -> Self {
        Self::from_signature(id, function.into())
    }

    /// Verify a selected binding against the current declaration and native build.
    /// A failure is final for this crossing, not a request to rediscover a binding.
    ///
    /// # Errors
    /// Returns the first missing or mismatched component of the handoff.
    pub fn bind<'a>(
        &self,
        build: &ResolvedBuildId,
        binding: Option<&'a NativeBinding>,
    ) -> Result<&'a NativeBinding, BindingError> {
        self.bind_plan(build, binding)
    }
}

impl<Signature> PublicCallable<Signature> {
    /// Attach a resolved declaration identity to its canonical semantic
    /// signature. Do not include source positions, documentation or bodies.
    pub fn from_signature(id: DeclarationId, signature: Signature) -> Self {
        Self { id, signature }
    }
}

impl<Signature: Eq> PublicCallable<Signature> {
    /// Verify a producer plan without reconstructing its native operations.
    ///
    /// # Errors
    /// Returns the first missing, mismatched, or invalid component.
    pub fn bind_plan<'a, Plan: NativePlan<Signature>>(
        &self,
        build: &ResolvedBuildId,
        binding: Option<&'a NativeBinding<Plan, Signature>>,
    ) -> Result<&'a NativeBinding<Plan, Signature>, BindingError> {
        let binding = binding.ok_or(BindingError::Missing)?;
        if binding.declaration.id != self.id {
            return Err(BindingError::DeclarationMismatch);
        }
        if binding.declaration.signature != self.signature {
            return Err(BindingError::SignatureMismatch);
        }
        if &binding.build != build {
            return Err(BindingError::BuildMismatch);
        }
        if !binding.plan.supports_declaration(self) {
            return Err(BindingError::Unsupported);
        }
        Ok(binding)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingError {
    Missing,
    DeclarationMismatch,
    SignatureMismatch,
    BuildMismatch,
    Unsupported,
}

impl std::fmt::Display for BindingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Missing => "missing native binding",
            Self::DeclarationMismatch => "native binding belongs to a different declaration",
            Self::SignatureMismatch => "native binding has a stale public signature",
            Self::BuildMismatch => "native binding belongs to a different resolved build",
            Self::Unsupported => "native binding has an unsupported or inconsistent call plan",
        })
    }
}

impl std::error::Error for BindingError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum NativeTarget {
    Function(String),
    InherentMethod { owner: String, name: String },
}

impl NativeTarget {
    fn supports(&self, id: &DeclarationId, receiver: Receiver) -> bool {
        match self {
            Self::Function(path) => {
                receiver == Receiver::Free && id.owner.is_none() && !path.is_empty()
            }
            Self::InherentMethod { owner, name } => {
                receiver != Receiver::Free
                    && id.owner.is_some()
                    && !owner.is_empty()
                    && !name.is_empty()
            }
        }
    }
}

/// Exact Rust primitive identity for an owned argument slot (never a generic
/// substitution, alias guess, loan or invariant type argument).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NativeScalar {
    I8,
    I16,
    I32,
    I64,
    I128,
    Isize,
    U8,
    U16,
    U32,
    U64,
    U128,
    Usize,
    Bool,
    F32,
    F64,
}

impl NativeScalar {
    #[must_use]
    pub fn from_rust_name(name: &str) -> Option<Self> {
        Some(match name {
            "i8" => Self::I8,
            "i16" => Self::I16,
            "i32" => Self::I32,
            "i64" => Self::I64,
            "i128" => Self::I128,
            "isize" => Self::Isize,
            "u8" => Self::U8,
            "u16" => Self::U16,
            "u32" => Self::U32,
            "u64" => Self::U64,
            "u128" => Self::U128,
            "usize" => Self::Usize,
            "bool" => Self::Bool,
            "f32" => Self::F32,
            "f64" => Self::F64,
            _ => return None,
        })
    }

    #[must_use]
    pub fn rust_name(self) -> &'static str {
        match self {
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::I128 => "i128",
            Self::Isize => "isize",
            Self::U8 => "u8",
            Self::U16 => "u16",
            Self::U32 => "u32",
            Self::U64 => "u64",
            Self::U128 => "u128",
            Self::Usize => "usize",
            Self::Bool => "bool",
            Self::F32 => "f32",
            Self::F64 => "f64",
        }
    }

    fn public_input(self) -> (&'static str, ArgumentConversion) {
        match self {
            Self::Bool => ("bool", ArgumentConversion::Identity),
            Self::F32 => ("float32", ArgumentConversion::Identity),
            Self::F64 => ("float64", ArgumentConversion::Identity),
            integer => ("int", ArgumentConversion::CheckedInteger(integer)),
        }
    }
}

/// Evidence obtained from the selected, written Rust declaration. The
/// resolver still owns export visibility, inherent dispatch and eligibility
/// of the enclosing impl, including any obligations on its owner.
pub struct CheckedCallableSurface<'a> {
    receiver: Receiver,
    inputs: &'a [(String, RustType)],
    output: Option<NativeScalar>,
}

impl<'a> CheckedCallableSurface<'a> {
    /// Resolve only safe, synchronous, fixed-arity Rust signatures whose
    /// written scalar slots need the checked call bridge. Reject aliases,
    /// borrowed arguments, typed receivers and caller-selected types.
    #[must_use]
    pub fn from_rust(
        function: &'a rustdoc_types::Function,
        paths: &HashMap<Id, ItemSummary>,
        in_owner: bool,
    ) -> Option<Self> {
        let header = &function.header;
        if header.is_async
            || header.is_unsafe
            || header.is_const
            || header.abi != Abi::Rust
            || function.sig.is_c_variadic
            || !function.generics.params.is_empty()
            || !function.generics.where_predicates.is_empty()
        {
            return None;
        }
        let output = match function.sig.output.as_ref() {
            None => None,
            Some(RustType::Tuple(items)) if items.is_empty() => None,
            Some(ty) => Some(native_scalar(ty)?),
        };
        let inputs = &function.sig.inputs;
        let (receiver, inputs) = if in_owner {
            let (self_type, inputs) = split_self(inputs);
            let receiver = match self_type {
                None => Receiver::Static,
                Some(ty) => match classify(ty, paths)? {
                    NativeReceiver::Borrowed {
                        lifetime: None,
                        mutable,
                    } => {
                        if mutable {
                            Receiver::Mutable
                        } else {
                            Receiver::Shared
                        }
                    }
                    NativeReceiver::Consuming => Receiver::Consuming,
                    NativeReceiver::Boxed | NativeReceiver::Borrowed { .. } => return None,
                },
            };
            (receiver, inputs)
        } else {
            (Receiver::Free, inputs.as_slice())
        };
        for (_, ty) in inputs {
            native_scalar(ty)?;
        }
        Some(Self {
            receiver,
            inputs,
            output,
        })
    }

    #[must_use]
    pub fn receiver(&self) -> Receiver {
        self.receiver
    }

    fn inputs(&self) -> impl ExactSizeIterator<Item = (&str, NativeScalar)> {
        self.inputs.iter().map(|(name, ty)| {
            (
                name.as_str(),
                native_scalar(ty).expect("checked callable surface validated its inputs"),
            )
        })
    }

    /// Bind the selected written Rust signature to a separately produced
    /// public declaration and exact target.
    ///
    /// # Errors
    /// Rejects incompatible declarations or unsupported binding plans.
    pub fn bind_to(
        self,
        public: &PublicCallable,
        build: ResolvedBuildId,
        target: NativeTarget,
    ) -> Result<NativeBinding, BindingError> {
        bind_checked_callable(
            public,
            build,
            target,
            self.receiver(),
            self.inputs(),
            self.output,
        )
    }
}

fn native_scalar(ty: &RustType) -> Option<NativeScalar> {
    match ty {
        RustType::Primitive(name) => NativeScalar::from_rust_name(name),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArgumentConversion {
    Identity,
    /// Check the adaptive source integer before invoking the native target.
    CheckedInteger(NativeScalar),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResultConversion {
    Unit,
    Identity,
    WidenInteger(NativeScalar),
}

impl ResultConversion {
    fn for_output(output: Option<NativeScalar>) -> Self {
        match output {
            None => Self::Unit,
            Some(NativeScalar::Bool | NativeScalar::F32 | NativeScalar::F64) => Self::Identity,
            Some(integer) => Self::WidenInteger(integer),
        }
    }

    fn supports(self, result: Option<&Type>) -> bool {
        match (self, result) {
            (Self::Unit, None) => true,
            (Self::Identity, Some(Type::Named(name))) => {
                matches!(name.as_str(), "bool" | "float32" | "float64")
            }
            (Self::WidenInteger(integer), Some(Type::Named(name))) => {
                name == "int" && Self::for_output(Some(integer)) == self
            }
            _ => false,
        }
    }
}

/// A producer-owned operation plan. Validation checks its consistency with
/// the public declaration, not obligations that depend on a particular call.
/// The producer implements this check over semantic plan data alone; it must
/// work after deserialization without reopening Rustdoc or running native proofs.
pub trait NativePlan<Signature = CallableSignature> {
    fn supports_declaration(&self, public: &PublicCallable<Signature>) -> bool;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeBinding<Plan = ScalarCallPlan, Signature = CallableSignature> {
    declaration: PublicCallable<Signature>,
    build: ResolvedBuildId,
    plan: Plan,
}

impl<Plan: NativePlan<Signature>, Signature: Clone> NativeBinding<Plan, Signature> {
    /// Publish a native plan for an independently produced public declaration.
    ///
    /// # Errors
    /// Returns an error if the plan is not compatible with the declaration.
    pub fn from_plan(
        public: &PublicCallable<Signature>,
        build: ResolvedBuildId,
        plan: Plan,
    ) -> Result<Self, BindingError> {
        if !plan.supports_declaration(public) {
            return Err(BindingError::Unsupported);
        }
        Ok(Self {
            declaration: public.clone(),
            build,
            plan,
        })
    }
}

impl<Plan, Signature> NativeBinding<Plan, Signature> {
    pub fn plan(&self) -> &Plan {
        &self.plan
    }
}

/// The checked-scalar subset, without implicit proof or ABI reconstruction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScalarCallPlan {
    target: NativeTarget,
    arguments: Vec<ArgumentConversion>,
    result: ResultConversion,
}

impl NativeBinding {
    #[must_use]
    pub fn target(&self) -> &NativeTarget {
        &self.plan.target
    }

    #[must_use]
    pub fn receiver(&self) -> Receiver {
        self.declaration.signature.receiver
    }

    /// Conversions in native parameter order, excluding the receiver.
    #[must_use]
    pub fn arguments(&self) -> &[ArgumentConversion] {
        &self.plan.arguments
    }

    #[must_use]
    pub fn result(&self) -> ResultConversion {
        self.plan.result
    }
}

impl NativePlan for ScalarCallPlan {
    fn supports_declaration(&self, public: &PublicCallable) -> bool {
        let signature = &public.signature;
        if !self.target.supports(&public.id, signature.receiver)
            || signature.is_async
            || !signature.generics.is_empty()
            || !self.result.supports(signature.result.as_ref())
            || signature.throws.is_some()
            || signature.params.len() != self.arguments.len()
        {
            return false;
        }
        for (param, conversion) in signature.params.iter().zip(&self.arguments) {
            let Type::Named(source) = &param.ty else {
                return false;
            };
            match conversion {
                ArgumentConversion::Identity => {
                    if !matches!(source.as_str(), "bool" | "float32" | "float64") {
                        return false;
                    }
                }
                ArgumentConversion::CheckedInteger(native) => {
                    let (expected, operation) = native.public_input();
                    if source != expected || operation != *conversion {
                        return false;
                    }
                }
            }
        }
        true
    }
}

/// Bind independently projected public parameters against the normalized
/// Rust surface. The resolver supplies the exact target; the scalar evidence
/// must come from the written Rust declaration, not generated Terrane.
///
/// # Errors
/// Rejects incompatible declarations or unsupported binding plans.
pub fn bind_checked_callable<S: AsRef<str>>(
    public: &PublicCallable,
    build: ResolvedBuildId,
    target: NativeTarget,
    receiver: Receiver,
    inputs: impl IntoIterator<Item = (S, NativeScalar)>,
    output: Option<NativeScalar>,
) -> Result<NativeBinding, BindingError> {
    let signature = &public.signature;
    if receiver != signature.receiver
        || !match (output, &signature.result) {
            (None, None) => true,
            (Some(native), Some(Type::Named(name))) => native.public_input().0 == name,
            _ => false,
        }
    {
        return Err(BindingError::SignatureMismatch);
    }
    let mut inputs = inputs.into_iter();
    let mut arguments = Vec::with_capacity(signature.params.len());
    for param in &signature.params {
        let Some((name, native)) = inputs.next() else {
            return Err(BindingError::SignatureMismatch);
        };
        let (source, conversion) = native.public_input();
        if name.as_ref() != param.name || !matches!(&param.ty, Type::Named(name) if name == source)
        {
            return Err(BindingError::SignatureMismatch);
        }
        arguments.push(conversion);
    }
    if inputs.next().is_some() {
        return Err(BindingError::SignatureMismatch);
    }
    NativeBinding::from_plan(
        public,
        build,
        ScalarCallPlan {
            target,
            arguments,
            result: ResultConversion::for_output(output),
        },
    )
}

#[cfg(test)]
mod tests;
