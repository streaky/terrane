//! Publish paired native callable declarations and their established compiler operations.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, OnceLock};

use rustdoc_types::{Function, Id, ItemSummary};
use serde::{Deserialize, Serialize};
use terrane_interface_ir::native::{
    BindingError, CallableSignature, CheckedCallableSurface, DeclarationId, NativeBinding,
    NativePlan, NativeScalar, NativeTarget, PublicCallable, ResolvedBuildId, bind_checked_callable,
};
use terrane_interface_ir::{
    BoundMacro, NativeMacroBinding, PublicMacro,
    native::operations::{NativeExecution, NativeFailure},
};
use terrane_interface_ir::{
    Function as InterfaceFunction, Param, Receiver as PublicReceiver, Type,
};

use super::{
    ChainRole, ProjectedConditionalFactory, ProjectedDestinationResult, ProjectedEnumOperation,
    ProjectedFunction, ProjectedGenericParameter, ProjectedItem, ProjectedKind, ProjectedParameter,
    ProjectedScopedAwait, ProjectedType, Projection, Receiver, binding_signature,
};
use crate::semantics::{FunctionContract, native_declarations::BindingDeclarations};

/// Only ordinary borrowed inherent members enter this slice. Their owner may
/// be applied by the caller, but the method has no independent type selection.
pub(super) fn eligible_signature(
    native: &Function,
    paths: &HashMap<Id, ItemSummary>,
    projected: &ProjectedFunction,
) -> bool {
    matches!(
        projected.receiver,
        Some(Receiver::Borrow | Receiver::MutableBorrow)
    ) && !projected.is_async
        && projected.error.is_none()
        && CheckedCallableSurface::from_rust(native, paths, true).is_some()
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum CallableKind {
    Function,
    Method,
    Static,
    Constructor,
    UnsafeFunction,
    UnsafeMethod,
    UnsafeStatic,
    Protocol,
    ProvidedProtocol,
}

impl CallableKind {
    fn classify(associated: bool, receiver: Option<Receiver>, is_unsafe: bool) -> Self {
        match (associated, receiver.is_some(), is_unsafe) {
            (false, _, false) => Self::Function,
            (false, _, true) => Self::UnsafeFunction,
            (true, true, false) => Self::Method,
            (true, true, true) => Self::UnsafeMethod,
            (true, false, false) => Self::Static,
            (true, false, true) => Self::UnsafeStatic,
        }
    }

    const fn is_free(self) -> bool {
        matches!(self, Self::Function | Self::UnsafeFunction)
    }

    const fn is_protocol(self) -> bool {
        matches!(self, Self::Protocol | Self::ProvidedProtocol)
    }
}

type Owners<T> = BTreeMap<String, BTreeMap<String, BTreeMap<String, T>>>;

/// The producer's ordered caller-visible slots. Multiple physical types may
/// share a namespace/name; retain both their order and the exact binding slot.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct ItemSlots {
    pub(super) nominal_rust_path: Option<String>,
    pub(super) free: Option<CallSlot>,
    pub(super) constructor: Option<CallSlot>,
    pub(super) members: BTreeMap<String, Vec<CallSlot>>,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "the serialized slot index retains distinct selection and binding flags"
)]
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct CallSlot {
    pub(super) kind: CallableKind,
    pub(super) is_static: bool,
    pub(super) is_unsafe: bool,
    pub(super) native_owner: Option<String>,
    pub(super) has_explicit_path: bool,
    index: Option<usize>,
    scalar: bool,
}

impl CallSlot {
    fn new(
        function: &ProjectedFunction,
        kind: CallableKind,
        index: Option<usize>,
        scalar: bool,
    ) -> Self {
        Self {
            kind,
            index,
            scalar,
            is_static: matches!(kind, CallableKind::Static | CallableKind::UnsafeStatic),
            is_unsafe: function.is_unsafe,
            native_owner: function.native_owner.clone(),
            has_explicit_path: function.native_path.is_some(),
        }
    }
}

/// A source declaration can be read even if its implementation is missing.
/// Scalar methods need only the portable signature; the other declarations
/// still carry Terrane-specific contract facts.
pub(crate) enum PublishedSignature<'a> {
    Scalar(&'a CallableSignature),
    Contract(&'a FunctionContract, &'a [(String, String)]),
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct Handoff {
    methods: Owners<Vec<ScalarCallable>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    slots: BTreeMap<String, BTreeMap<String, Vec<ItemSlots>>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    operations: BTreeMap<CallableKind, Owners<Vec<Callable>>>,
    macros: BTreeMap<String, BTreeMap<String, Macro>>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) destination_functions: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    factories: Vec<(String, String)>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Macro {
    declaration: PublicMacro,
    binding: Option<NativeMacroBinding>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScalarCallable {
    pub(crate) declaration: PublicCallable,
    native_owner: Option<String>,
    binding: Option<Arc<NativeBinding>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum DeclarationSignature {
    Portable(CallableSignature),
    Compiler(Arc<str>),
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Callable {
    declaration: PublicCallable<DeclarationSignature>,
    pub(super) source: Arc<FunctionContract>,
    /// Nominal references resolved while building the declaration, including
    /// applied and anonymous types that have no independent inventory item.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) imports: Vec<(String, String)>,
    #[serde(skip)]
    operation_fingerprint: OnceLock<Arc<str>>,
    slot_fingerprint: Arc<str>,
    #[serde(skip)]
    source_fingerprint: OnceLock<Arc<str>>,
    #[serde(skip)]
    portable_signature_matches: OnceLock<bool>,
    binding: Option<NativeBinding<NativeOperation, DeclarationSignature>>,
}

impl PartialEq for Callable {
    fn eq(&self, other: &Self) -> bool {
        self.declaration == other.declaration
            && self.source == other.source
            && self.imports == other.imports
            && self.slot_fingerprint == other.slot_fingerprint
            && self.binding == other.binding
    }
}

impl Eq for Callable {}

#[derive(Clone, Copy, Debug)]
pub(crate) enum BoundNativeCall<'a> {
    Scalar(&'a Arc<NativeBinding>),
    Operation(&'a NativeOperation),
}

impl<'a> BoundNativeCall<'a> {
    pub(crate) fn operation(self) -> Option<&'a NativeOperation> {
        match self {
            Self::Scalar(_) => None,
            Self::Operation(operation) => Some(operation),
        }
    }

    pub(crate) fn target_path(self) -> Option<&'a str> {
        Some(&self.operation()?.target_path)
    }
}

/// The only native facts retained on an ordinary checked call. In particular,
/// neither Rustdoc discovery data nor candidate proofs enter the emitter.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NativeInvocation {
    pub(crate) target_path: String,
    pub(crate) name: String,
    pub(crate) native_owner: Option<String>,
    pub(crate) receiver: Option<Receiver>,
    pub(crate) receiver_lifetime: Option<String>,
    pub(crate) parameters: Vec<ProjectedParameter>,
    pub(crate) result: ProjectedType,
    pub(crate) generic_parameters: Vec<ProjectedGenericParameter>,
    pub(crate) operation_owner_generics: Vec<ProjectedGenericParameter>,
    pub(crate) rust_generic_arguments: Vec<ProjectedType>,
    pub(crate) execution: NativeExecution,
    pub(crate) failure: NativeFailure<Option<String>>,
    pub(crate) chain_role: Option<ChainRole>,
    pub(crate) enum_operation: Option<ProjectedEnumOperation>,
    pub(crate) dispatch: NativeDispatch,
    pub(crate) is_unsafe: bool,
    pub(crate) destination_selected: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) enum NativeDispatch {
    Direct,
    Qualified,
    ScopedAwait,
}

impl NativeInvocation {
    pub(crate) fn native_path(&self) -> Option<&str> {
        (self.dispatch == NativeDispatch::Qualified).then_some(&self.target_path)
    }

    pub(crate) fn chain_producer(&self) -> bool {
        matches!(self.chain_role, Some(ChainRole::Root | ChainRole::Continue))
    }

    pub(crate) fn immediate(&self) -> bool {
        self.execution == NativeExecution::Immediate
    }

    pub(crate) fn is_async(&self) -> bool {
        matches!(
            self.execution,
            NativeExecution::Future | NativeExecution::IntoFuture { deferred: true }
        )
    }

    /// A provided async method owns read arguments until completion, but an
    /// exclusive loan must still address the caller's storage.
    pub(crate) fn provided_loan(&self, index: usize) -> Option<&ProjectedParameter> {
        self.parameters
            .get(index)
            .filter(|p| p.preserves_borrowed_storage() && (!self.is_async() || p.mutable_borrow))
    }

    pub(crate) fn native_failure(&self) -> NativeFailure<Option<&str>> {
        match &self.failure {
            NativeFailure::Infallible => NativeFailure::Infallible,
            NativeFailure::Result(error) => NativeFailure::Result(error.as_deref()),
            NativeFailure::OptionalResult(error) => NativeFailure::OptionalResult(error.as_deref()),
        }
    }

    pub(crate) fn fallible(&self) -> bool {
        self.failure != NativeFailure::Infallible
    }
}

/// Selection-only requirements. A selected call shares just the invocation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NativeOperation {
    kind: CallableKind,
    pub(crate) invocation: Arc<NativeInvocation>,
    pub(crate) receiver_bounds: Vec<String>,
    pub(crate) destination_result: Option<ProjectedDestinationResult>,
    pub(crate) conditional_factory: Option<Arc<ProjectedConditionalFactory>>,
    pub(crate) scoped_await: Option<Arc<ProjectedScopedAwait>>,
    pub(crate) from_conversion: bool,
    compiler_signature: Arc<str>,
}

impl NativeOperation {
    pub(crate) fn is_protocol(&self) -> bool {
        self.kind.is_protocol()
    }
}

impl std::ops::Deref for NativeOperation {
    type Target = NativeInvocation;

    fn deref(&self) -> &Self::Target {
        &self.invocation
    }
}

impl NativePlan<DeclarationSignature> for NativeOperation {
    fn supports_declaration(&self, public: &PublicCallable<DeclarationSignature>) -> bool {
        let associated = !self.kind.is_free();
        let valid_kind = match self.kind {
            CallableKind::Protocol | CallableKind::ProvidedProtocol => self.receiver.is_some(),
            CallableKind::Constructor => self.receiver.is_none() && !self.is_unsafe,
            kind => kind == CallableKind::classify(associated, self.receiver, self.is_unsafe),
        };
        let valid_factory = self.conditional_factory.as_ref().is_none_or(|_| {
            self.kind.is_free()
                && self.execution == NativeExecution::Immediate
                && !self.fallible()
                && matches!(public.signature, DeclarationSignature::Compiler(_))
        });
        let valid_scoped_await = self.scoped_await.as_ref().is_none_or(|evidence| {
            self.kind == CallableKind::Method
                && self.receiver == Some(Receiver::Borrow)
                && self.execution == NativeExecution::Future
                && self.conditional_factory.is_none()
                && scoped_method_target(evidence, self.native_owner.as_deref()).as_deref()
                    == Some(self.target_path.as_str())
                && matches!(public.signature, DeclarationSignature::Compiler(_))
        });
        !self.target_path.is_empty()
            && (self.dispatch == NativeDispatch::ScopedAwait) == self.scoped_await.is_some()
            && self.destination_selected == self.destination_result.is_some()
            && valid_kind
            && valid_factory
            && valid_scoped_await
            && match &public.signature {
                // The complete portable shape is checked against `Callable::source`
                // in `bind_operation`; a native operation alone cannot reconstruct it.
                DeclarationSignature::Portable(signature) => {
                    signature.params.len() == self.parameters.len()
                }
                DeclarationSignature::Compiler(fingerprint) => {
                    &self.compiler_signature == fingerprint
                }
            }
    }
}

impl Handoff {
    pub(crate) fn is_empty(&self) -> bool {
        self.slots.is_empty()
            && self.macros.is_empty()
            && self.operations.is_empty()
            && self.methods.is_empty()
    }

    pub(crate) fn produce(projection: &Projection) -> Self {
        let mut output = Self::default();
        let build = projection.resolved_build_id();
        let declarations = BindingDeclarations::new(projection);
        for item in projection
            .dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
        {
            let mut slots = ItemSlots {
                nominal_rust_path: match &item.kind {
                    ProjectedKind::ForeignType { .. }
                    | ProjectedKind::Enum { .. }
                    | ProjectedKind::Interface(_) => Some(item.rust_path.clone()),
                    _ => None,
                },
                free: None,
                constructor: None,
                members: BTreeMap::new(),
            };
            if let ProjectedKind::Macro(signature) = item.kind {
                if signature.result == terrane_interface_ir::MacroResult::DestinationOrScoped {
                    output
                        .destination_functions
                        .insert(format!("{}::{}", item.namespace, item.name));
                }
                let declaration = PublicMacro::new(&item.namespace, &item.name, signature);
                let binding = NativeMacroBinding::expression(
                    &item.namespace,
                    &item.name,
                    build.clone(),
                    &item.rust_path,
                );
                output
                    .macros
                    .entry(item.namespace.clone())
                    .or_default()
                    .insert(
                        item.name.clone(),
                        Macro {
                            declaration,
                            binding: Some(binding),
                        },
                    );
            } else {
                output.publish_item_members(&declarations, build, item, &mut slots);
            }
            output
                .slots
                .entry(item.namespace.clone())
                .or_default()
                .entry(item.name.clone())
                .or_default()
                .push(slots);
        }
        output
    }

    fn publish_item_members(
        &mut self,
        declarations: &BindingDeclarations<'_>,
        build: &ResolvedBuildId,
        item: &ProjectedItem,
        slots: &mut ItemSlots,
    ) {
        let (methods, static_methods, constructor) = match &item.kind {
            ProjectedKind::Function(function) => {
                slots.free = Some(self.publish(
                    declarations,
                    build,
                    item,
                    function,
                    CallableKind::classify(false, function.receiver, function.is_unsafe),
                    None,
                ));
                return;
            }
            ProjectedKind::ForeignType {
                methods,
                static_methods,
                constructor,
                ..
            } => (
                methods.as_slice(),
                static_methods.as_slice(),
                constructor.as_ref(),
            ),
            ProjectedKind::Enum {
                methods,
                static_methods,
                ..
            } => (methods.as_slice(), static_methods.as_slice(), None),
            ProjectedKind::Interface(interface) => {
                for method in &interface.methods {
                    let kind = if method.provided {
                        CallableKind::ProvidedProtocol
                    } else {
                        CallableKind::Protocol
                    };
                    let slot = self.publish(
                        declarations,
                        build,
                        item,
                        &method.function,
                        kind,
                        method.owner_rust_path.as_deref(),
                    );
                    slots
                        .members
                        .entry(method.function.name.clone())
                        .or_default()
                        .push(slot);
                }
                return;
            }
            ProjectedKind::Macro(_) => unreachable!("macro published independently"),
        };
        for method in methods.iter().chain(static_methods) {
            let slot = if method.uses_checked_handoff() {
                self.publish_scalar(build, item, method)
            } else {
                self.publish(
                    declarations,
                    build,
                    item,
                    method,
                    CallableKind::classify(true, method.receiver, method.is_unsafe),
                    None,
                )
            };
            slots
                .members
                .entry(method.name.clone())
                .or_default()
                .push(slot);
        }
        if let Some(constructor) = constructor {
            slots.constructor = Some(self.publish(
                declarations,
                build,
                item,
                constructor,
                CallableKind::Constructor,
                None,
            ));
        }
    }

    fn native_scalar(ty: &ProjectedType) -> NativeScalar {
        match ty {
            ProjectedType::RustInt(name) => NativeScalar::from_rust_name(name),
            ProjectedType::Int => Some(NativeScalar::I64),
            ProjectedType::Bool => Some(NativeScalar::Bool),
            ProjectedType::Float32 => Some(NativeScalar::F32),
            ProjectedType::Float => Some(NativeScalar::F64),
            _ => None,
        }
        .expect("admitted Rustdoc primitive")
    }

    fn publish_scalar(
        &mut self,
        build: &ResolvedBuildId,
        item: &ProjectedItem,
        method: &ProjectedFunction,
    ) -> CallSlot {
        let receiver = match method.receiver {
            Some(Receiver::Borrow) => PublicReceiver::Shared,
            Some(Receiver::MutableBorrow) => PublicReceiver::Mutable,
            _ => unreachable!("admitted checked native receiver"),
        };
        let declaration = PublicCallable::new(
            DeclarationId::method(&item.namespace, &item.name, &method.name),
            &InterfaceFunction {
                receiver,
                generics: Vec::new(),
                params: method
                    .parameters
                    .iter()
                    .map(|parameter| Param {
                        name: parameter.name.clone(),
                        ty: Type::Named(parameter.ty.terrane_name()),
                    })
                    .collect(),
                result: (method.result != ProjectedType::None)
                    .then(|| Type::Named(method.result.terrane_name())),
                throws: None,
                is_async: false,
                body: None,
            },
        );
        let binding = bind_checked_callable(
            &declaration,
            build.clone(),
            NativeTarget::InherentMethod {
                owner: method
                    .native_owner
                    .clone()
                    .expect("inherent method has an owner"),
                name: method.name.clone(),
            },
            receiver,
            method
                .parameters
                .iter()
                .map(|parameter| (parameter.name.as_str(), Self::native_scalar(&parameter.ty))),
            (method.result != ProjectedType::None).then(|| Self::native_scalar(&method.result)),
        );
        let entries = self
            .methods
            .entry(item.namespace.clone())
            .or_default()
            .entry(item.name.clone())
            .or_default()
            .entry(method.name.clone())
            .or_default();
        let index = entries.len();
        entries.push(ScalarCallable {
            declaration,
            binding: binding.ok().map(Arc::new),
            native_owner: method.native_owner.clone(),
        });
        CallSlot::new(method, CallableKind::Method, Some(index), true)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "pair the public contract with its exact native invocation once at publication"
    )]
    fn publish(
        &mut self,
        declarations: &BindingDeclarations<'_>,
        build: &ResolvedBuildId,
        item: &ProjectedItem,
        operation: &ProjectedFunction,
        kind: CallableKind,
        protocol_owner: Option<&str>,
    ) -> CallSlot {
        let free = kind.is_free();
        if free && operation.conditional_factory.is_some() {
            self.factories
                .push((item.namespace.clone(), item.name.clone()));
        }
        if operation.destination_result.is_some() {
            let mut name = format!("{}::{}", item.namespace, item.name);
            if !free {
                name.push('.');
                name.push_str(&operation.name);
            }
            self.destination_functions.insert(name);
        }
        let mut imports = BTreeMap::new();
        let Ok(source) = declarations.contract(item, operation, kind, &mut imports) else {
            return CallSlot::new(operation, kind, None, false);
        };
        let compiler_signature: Arc<str> = binding_signature::compiler_fingerprint(
            &source,
            operation.conditional_factory.as_deref(),
            operation.scoped_await.as_deref(),
        )
        .into();
        let signature = (!kind.is_protocol()
            && operation.conditional_factory.is_none()
            && operation.scoped_await.is_none())
        .then(|| {
            binding_signature::signature(
                &source,
                &operation.generic_parameters,
                kind == CallableKind::Constructor,
            )
        })
        .flatten()
        .map_or_else(
            || DeclarationSignature::Compiler(compiler_signature.clone()),
            DeclarationSignature::Portable,
        );
        let (owner, name, id) = if free {
            (
                "",
                &item.name,
                DeclarationId::function(&item.namespace, &item.name),
            )
        } else {
            (
                item.name.as_str(),
                &operation.name,
                DeclarationId::method(&item.namespace, &item.name, &operation.name),
            )
        };
        let declaration = PublicCallable::from_signature(id, signature);
        let target_path = operation
            .scoped_await
            .as_deref()
            .and_then(|evidence| scoped_method_target(evidence, operation.native_owner.as_deref()))
            .or_else(|| operation.native_path.clone())
            .unwrap_or_else(|| {
                if free || kind == CallableKind::Constructor {
                    item.rust_path.clone()
                } else {
                    let owner = protocol_owner
                        .or(operation.native_owner.as_deref())
                        .unwrap_or(&item.rust_path);
                    format!(
                        "{owner}::{}",
                        crate::rust_ir::native_member_name(&operation.name)
                    )
                }
            });
        let dispatch = if operation.scoped_await.is_some() {
            NativeDispatch::ScopedAwait
        } else if operation.native_path.is_some() {
            NativeDispatch::Qualified
        } else {
            NativeDispatch::Direct
        };
        let plan = NativeOperation {
            kind,
            invocation: Arc::new(NativeInvocation {
                target_path,
                dispatch,
                name: operation.name.clone(),
                native_owner: operation.native_owner.clone(),
                receiver: operation.receiver,
                receiver_lifetime: operation.receiver_lifetime.clone(),
                parameters: operation.parameters.clone(),
                result: operation.result.clone(),
                generic_parameters: operation.generic_parameters.clone(),
                operation_owner_generics: operation.operation_owner_generics.clone(),
                rust_generic_arguments: operation.rust_generic_arguments.clone(),
                execution: operation.native_execution(),
                failure: super::native_binding::native_failure(
                    operation.error.clone(),
                    operation.error_optional_depth,
                ),
                chain_role: operation.chain_role,
                enum_operation: operation.enum_operation.clone(),
                is_unsafe: operation.is_unsafe,
                destination_selected: operation.destination_result.is_some(),
            }),
            receiver_bounds: operation.receiver_bounds.clone(),
            destination_result: operation.destination_result.clone(),
            conditional_factory: operation.conditional_factory.clone(),
            scoped_await: operation.scoped_await.clone(),
            from_conversion: super::conversions::is_from_conversion(operation),
            compiler_signature: compiler_signature.clone(),
        };
        let slot_fingerprint: Arc<str> = binding_signature::slot_fingerprint(&plan).into();
        let binding = NativeBinding::from_plan(&declaration, build.clone(), plan).ok();
        let entries = self
            .operations
            .entry(kind)
            .or_default()
            .entry(item.namespace.clone())
            .or_default()
            .entry(owner.to_owned())
            .or_default()
            .entry(name.clone())
            .or_default();
        let index = entries.len();
        entries.push(Callable {
            declaration,
            binding,
            source: Arc::new(source),
            imports: imports.into_iter().collect(),
            operation_fingerprint: OnceLock::from(slot_fingerprint.clone()),
            slot_fingerprint,
            source_fingerprint: OnceLock::from(compiler_signature),
            portable_signature_matches: OnceLock::from(true),
        });
        CallSlot::new(operation, kind, Some(index), false)
    }

    pub(super) fn item_slots(&self, namespace: &str, name: &str) -> &[ItemSlots] {
        self.slots
            .get(namespace)
            .and_then(|items| items.get(name))
            .map_or(&[], Vec::as_slice)
    }

    pub(super) fn nominal_slots(&self, item: &ProjectedItem) -> Option<&ItemSlots> {
        self.item_slots(&item.namespace, &item.name)
            .iter()
            .find(|slots| slots.nominal_rust_path.as_ref() == Some(&item.rust_path))
    }

    /// Demand is applied to names before reading the corresponding declaration.
    /// Keep same-name overloads in the producer's order, including closed owners.
    pub(crate) fn member_declarations<'a>(
        &'a self,
        item: &'a ProjectedItem,
        include: impl Fn(&str) -> bool + Copy,
    ) -> impl Iterator<Item = (&'a str, CallableKind, Option<PublishedSignature<'a>>)> {
        self.nominal_slots(item).into_iter().flat_map(move |slots| {
            let constructor = slots.constructor.iter().map(|slot| ("construct", slot));
            let methods = slots
                .members
                .iter()
                .filter(move |(name, _)| include(name))
                .flat_map(|(name, entries)| entries.iter().map(move |slot| (name.as_str(), slot)));
            constructor.chain(methods).map(move |(name, slot)| {
                let signature = self.member_signature(item, name, slot);
                (name, slot.kind, signature)
            })
        })
    }

    pub(super) fn member_signature(
        &self,
        item: &ProjectedItem,
        name: &str,
        slot: &CallSlot,
    ) -> Option<PublishedSignature<'_>> {
        let index = slot.index?;
        if slot.scalar {
            let entry = self.scalar_entry(&item.namespace, &item.name, name, index)?;
            Some(PublishedSignature::Scalar(&entry.declaration.signature))
        } else {
            let entries = self.candidates(&item.namespace, Some(&item.name), name, slot.kind)?;
            let entry = entries.get(index)?;
            Some(PublishedSignature::Contract(&entry.source, &entry.imports))
        }
    }

    // A nominal may exist only as an application inside another operation.
    // Only published, bindable signatures contribute native type evidence.
    pub(super) fn collect_signature_types<'a>(
        &'a self,
        build: &ResolvedBuildId,
        namespace: &str,
        name: &str,
        candidates: &mut Vec<&'a ProjectedType>,
    ) {
        for (kind, namespaces) in &self.operations {
            let Some(owners) = namespaces.get(namespace) else {
                continue;
            };
            for (owner, members) in owners {
                let owner = (!owner.is_empty()).then_some(owner.as_str());
                for (member, entries) in members {
                    for entry in entries {
                        let Ok(BoundNativeCall::Operation(operation)) =
                            entry.bind_operation(build, namespace, owner, member, *kind)
                        else {
                            continue;
                        };
                        for parameter in &operation.parameters {
                            super::collect_nested_projected_types(&parameter.ty, name, candidates);
                        }
                        super::collect_nested_projected_types(&operation.result, name, candidates);
                    }
                }
            }
        }
    }

    pub(super) fn declared_errors(&self) -> impl Iterator<Item = (&str, &str)> {
        self.operations
            .values()
            .flat_map(BTreeMap::values)
            .flat_map(BTreeMap::values)
            .flat_map(BTreeMap::values)
            .flatten()
            .flat_map(|entry| &entry.source.thrown_types)
            .filter_map(|ty| match ty {
                crate::semantics::ValueType::Object(error) => {
                    Some((error.namespace.as_str(), error.name.as_str()))
                }
                _ => None,
            })
    }

    /// Discover conditional completions from the verified handoff, not Rustdoc.
    pub(crate) fn factories<'a>(
        &'a self,
        build: &'a ResolvedBuildId,
    ) -> impl Iterator<Item = (&'a NativeOperation, &'a ProjectedConditionalFactory)> {
        self.factories.iter().filter_map(move |(namespace, name)| {
            let slot = self
                .item_slots(namespace, name)
                .iter()
                .find_map(|item| item.free.as_ref())?;
            let operation = self
                .bind_slot(build, namespace, None, name, slot)
                .ok()?
                .operation()?;
            Some((operation, operation.conditional_factory.as_deref()?))
        })
    }

    fn scalar_entry(
        &self,
        namespace: &str,
        owner: &str,
        name: &str,
        index: usize,
    ) -> Option<&ScalarCallable> {
        self.methods
            .get(namespace)?
            .get(owner)?
            .get(name)?
            .get(index)
    }

    pub(super) fn bind_slot(
        &self,
        build: &ResolvedBuildId,
        namespace: &str,
        owner: Option<&str>,
        name: &str,
        slot: &CallSlot,
    ) -> Result<BoundNativeCall<'_>, BindingError> {
        let index = slot.index.ok_or(BindingError::Missing)?;
        if slot.scalar {
            let owner = owner.ok_or(BindingError::DeclarationMismatch)?;
            let entry = self
                .scalar_entry(namespace, owner, name, index)
                .ok_or(BindingError::Missing)?;
            return entry.bind(build, namespace, owner, name, slot.native_owner.as_deref());
        }
        let entry = self
            .candidates(namespace, owner, name, slot.kind)
            .and_then(|entries| entries.get(index))
            .ok_or(BindingError::Missing)?;
        let bound = entry.bind_operation(build, namespace, owner, name, slot.kind)?;
        let operation = bound.operation().expect("non-scalar binding");
        if operation.native_owner != slot.native_owner
            || (operation.dispatch == NativeDispatch::Qualified) != slot.has_explicit_path
                && operation.dispatch != NativeDispatch::ScopedAwait
        {
            return Err(BindingError::DeclarationMismatch);
        }
        Ok(bound)
    }

    fn candidates(
        &self,
        namespace: &str,
        owner: Option<&str>,
        name: &str,
        kind: CallableKind,
    ) -> Option<&[Callable]> {
        self.operations
            .get(&kind)?
            .get(namespace)?
            .get(owner.unwrap_or_default())?
            .get(name)
            .map(Vec::as_slice)
    }

    pub(crate) fn free_declaration(
        &self,
        namespace: &str,
        name: &str,
    ) -> Option<&FunctionContract> {
        self.free_callable(namespace, name)
            .map(|entry| entry.source.as_ref())
    }

    pub(super) fn free_callable(&self, namespace: &str, name: &str) -> Option<&Callable> {
        [CallableKind::Function, CallableKind::UnsafeFunction]
            .into_iter()
            .find_map(|kind| self.candidates(namespace, None, name, kind)?.first())
    }

    pub(crate) fn bind_macro(
        &self,
        build: &ResolvedBuildId,
        namespace: &str,
        name: &str,
        signature: terrane_interface_ir::MacroSignature,
    ) -> Result<BoundMacro<'_>, BindingError> {
        let entry = self
            .macros
            .get(namespace)
            .and_then(|bindings| bindings.get(name))
            .ok_or(BindingError::Missing)?;
        if !entry.declaration.id.matches_function(namespace, name) {
            return Err(BindingError::DeclarationMismatch);
        }
        if entry.declaration.signature != signature {
            return Err(BindingError::SignatureMismatch);
        }
        entry.declaration.bind(build, entry.binding.as_ref())
    }
}

impl ProjectedFunction {
    pub(crate) fn uses_checked_handoff(&self) -> bool {
        // Forwarded operations and qualified trait dispatch have their own ABI.
        self.checked_native && self.native_path.is_none()
    }
}

impl ScalarCallable {
    fn bind(
        &self,
        build: &ResolvedBuildId,
        namespace: &str,
        owner: &str,
        name: &str,
        native_owner: Option<&str>,
    ) -> Result<BoundNativeCall<'_>, BindingError> {
        if !self.declaration.id.matches_method(namespace, owner, name)
            || self.native_owner.as_deref() != native_owner
        {
            return Err(BindingError::DeclarationMismatch);
        }
        if !matches!(
            self.declaration.signature.receiver,
            PublicReceiver::Shared | PublicReceiver::Mutable
        ) {
            return Err(BindingError::Unsupported);
        }
        let binding = self.binding.as_ref().ok_or(BindingError::Missing)?;
        self.declaration.bind(build, Some(binding))?;
        // The slot and the binding are published independently. A closed
        // application can share its Terrane name and signature with another.
        if !matches!(binding.target(), NativeTarget::InherentMethod { owner, name: target_name }
            if Some(owner.as_str()) == native_owner && target_name == name)
        {
            return Err(BindingError::DeclarationMismatch);
        }
        Ok(BoundNativeCall::Scalar(binding))
    }
}

impl Callable {
    pub(crate) fn bind_operation(
        &self,
        build: &ResolvedBuildId,
        namespace: &str,
        owner: Option<&str>,
        name: &str,
        kind: CallableKind,
    ) -> Result<BoundNativeCall<'_>, BindingError> {
        let valid_id = owner.map_or_else(
            || self.declaration.id.matches_function(namespace, name),
            |owner| self.declaration.id.matches_method(namespace, owner, name),
        );
        if !valid_id {
            return Err(BindingError::DeclarationMismatch);
        }
        let plan = self
            .declaration
            .bind_plan(build, self.binding.as_ref())?
            .plan();
        if plan.kind != kind {
            return Err(BindingError::DeclarationMismatch);
        }
        let operation_fingerprint = self
            .operation_fingerprint
            .get_or_init(|| binding_signature::slot_fingerprint(plan).into());
        if operation_fingerprint != &self.slot_fingerprint {
            return Err(BindingError::DeclarationMismatch);
        }
        let source_fingerprint = self.source_fingerprint.get_or_init(|| {
            binding_signature::compiler_fingerprint(
                &self.source,
                plan.conditional_factory.as_deref(),
                plan.scoped_await.as_deref(),
            )
            .into()
        });
        if source_fingerprint != &plan.compiler_signature {
            return Err(BindingError::SignatureMismatch);
        }
        if let DeclarationSignature::Portable(signature) = &self.declaration.signature
            && !*self.portable_signature_matches.get_or_init(|| {
                binding_signature::signature(
                    &self.source,
                    &plan.generic_parameters,
                    kind == CallableKind::Constructor,
                )
                .as_ref()
                    == Some(signature)
            })
        {
            return Err(BindingError::SignatureMismatch);
        }
        Ok(BoundNativeCall::Operation(plan))
    }
}

fn scoped_method_target(evidence: &ProjectedScopedAwait, owner: Option<&str>) -> Option<String> {
    let name = evidence.method.method.path.last()?;
    let owner = owner?;
    Some(format!(
        "{owner}::{}",
        crate::rust_ir::native_member_name(name)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rust_interop::projection::{
        Containment, NativeInterfaceInventory, ProjectedDependency, ProjectionResolution,
        ProjectionSource, test_support,
    };

    fn qualified_fixture(namespace: &str) -> (Projection, ProjectedFunction) {
        let mut item =
            test_support::projected_foreign_type_item(namespace, "Owner", "witness::Owner", "view");
        let ProjectedKind::ForeignType { methods, .. } = &mut item.kind else {
            unreachable!();
        };
        methods[0].receiver = Some(Receiver::Borrow);
        methods[0].native_path = Some("<witness::Owner as witness::First>::view".to_owned());
        methods[0].result = ProjectedType::BorrowedString;
        let mut second = methods[0].clone();
        second.native_path = Some("<witness::Owner as witness::Second>::view".to_owned());
        second.result = ProjectedType::Optional(Box::new(ProjectedType::BorrowedString));
        second.error = Some("witness::Error".to_owned());
        second.is_async = true;
        second.into_future = true;
        second.error_optional_depth = 1;
        methods.push(second.clone());
        let mut overloaded = second.clone();
        overloaded.result = ProjectedType::Bool;
        overloaded.error = None;
        overloaded.error_optional_depth = 0;
        methods.push(overloaded);
        let projection = Projection {
            cache_identity: String::new(),
            dependency_snapshot: None,
            native_build_identity: ResolvedBuildId::new("witness-build"),
            checked_calls: Handoff::default(),
            interface_inventory: NativeInterfaceInventory::default(),
            content_hash: String::new(),
            dependencies: vec![ProjectedDependency {
                name: "witness".to_owned(),
                package: "witness".to_owned(),
                version: "1.0.0".to_owned(),
                native_alias_identities: BTreeMap::new(),
                items: vec![item],
                declined: Vec::new(),
                associated_implementations: Vec::new(),
                partial_declines: Vec::new(),
            }],
            native_owner_aliases: BTreeMap::new(),
            containment: Containment::Enforced,
            bound_dependencies: Vec::new(),
            source: ProjectionSource::Local,
            probes: Vec::new(),
            probe_wall_time_ms: 0,
            resolution: ProjectionResolution::default(),
            removed: Vec::new(),
        };
        (projection, second)
    }

    fn candidate<'a>(handoff: &'a mut Handoff, namespace: &str) -> &'a mut Callable {
        &mut handoff
            .operations
            .get_mut(&CallableKind::Method)
            .unwrap()
            .get_mut(namespace)
            .unwrap()
            .get_mut("Owner")
            .unwrap()
            .get_mut("view")
            .unwrap()[1]
    }

    #[test]
    fn typed_error_round_trip() {
        let namespace = "/deps/witness";
        let (mut projection, operation) = qualified_fixture(namespace);
        let mut error = test_support::projected_foreign_type_item(
            "/deps/witness/errors",
            "Error",
            "witness::Error",
            "read",
        );
        let ProjectedKind::ForeignType { displayable, .. } = &mut error.kind else {
            unreachable!();
        };
        *displayable = true;
        projection.dependencies[0].items.push(error);

        let wire = serde_json::to_vec(&Handoff::produce(&projection)).unwrap();
        let mut decoded: Handoff = serde_json::from_slice(&wire).unwrap();
        let entry = candidate(&mut decoded, namespace);
        let DeclarationSignature::Portable(signature) = &entry.declaration.signature else {
            panic!("an optional borrowed string and a visible error have portable types");
        };
        assert_eq!(
            signature.throws,
            Some(Type::Named("/deps/witness/errors/Error".to_owned()))
        );
        assert_eq!(
            entry
                .bind_operation(
                    projection.resolved_build_id(),
                    namespace,
                    Some("Owner"),
                    &operation.name,
                    CallableKind::Method,
                )
                .unwrap()
                .operation()
                .unwrap()
                .native_failure()
                .error_type(),
            Some("witness::Error")
        );
    }

    #[test]
    fn qualified_slots_stay_distinct() {
        let namespace = "/deps/witness";
        let (projection, second) = qualified_fixture(namespace);
        let publication = Handoff::produce(&projection);
        let wire = serde_json::to_vec(&publication).unwrap();
        let mut decoded: Handoff = serde_json::from_slice(&wire).unwrap();
        let bind = |handoff: &Handoff, build: &ResolvedBuildId| {
            let slot = &handoff.item_slots(namespace, "Owner")[0].members[&second.name][1];
            let bound = handoff.bind_slot(build, namespace, Some("Owner"), &second.name, slot)?;
            let operation = bound.operation().unwrap();
            Ok((
                bound.target_path().unwrap().to_owned(),
                operation.execution,
                operation.native_failure().error_type().map(str::to_owned),
            ))
        };
        assert_eq!(
            bind(&decoded, projection.resolved_build_id()),
            Ok((
                "<witness::Owner as witness::Second>::view".to_owned(),
                super::super::native_binding::NativeExecution::IntoFuture { deferred: true },
                Some("witness::Error".to_owned()),
            )),
        );
        assert_eq!(
            bind(&decoded, &ResolvedBuildId::new("wrong-build")),
            Err(BindingError::BuildMismatch)
        );
        let mut stale: Handoff = serde_json::from_slice(&wire).unwrap();
        Arc::make_mut(&mut candidate(&mut stale, namespace).source).is_async = false;
        assert_eq!(
            bind(&stale, projection.resolved_build_id()),
            Err(BindingError::SignatureMismatch)
        );
        candidate(&mut decoded, namespace).binding = None;
        assert_eq!(
            bind(&decoded, projection.resolved_build_id()),
            Err(BindingError::Missing)
        );
        let item = &projection.dependencies[0].items[0];
        let slot = &decoded.nominal_slots(item).unwrap().members[&second.name][1];
        assert!(matches!(
            decoded.member_signature(item, &second.name, slot),
            Some(PublishedSignature::Contract(source, _)) if source.throws
        ));
    }

    #[test]
    fn scoped_pairing() {
        use terrane_interface_ir::native::requirements::{
            AppliedPath, BorrowedFutureMethodCandidate, CallableCandidate, Execution,
            FutureCandidate, NativeGenerics, NativeType,
        };

        let namespace = "/deps/witness";
        let (mut projection, _) = qualified_fixture(namespace);
        let wit = |segments: &[&str]| AppliedPath {
            path: segments
                .iter()
                .map(|segment| (*segment).to_owned())
                .collect(),
            arguments: None,
        };
        let generics = NativeGenerics {
            parameters: vec![],
            predicates: vec![],
        };
        let output = NativeType::Primitive {
            name: "bool".into(),
        };
        let owner = NativeType::Path {
            path: wit(&["witness", "Owner"]),
        };
        let raw_future = NativeType::Path {
            path: wit(&["witness", "FutureView"]),
        };
        let evidence = super::super::ProjectedScopedAwait {
            method: BorrowedFutureMethodCandidate {
                owner_generics: generics.clone(),
                impl_generics: generics.clone(),
                self_type: owner,
                method: CallableCandidate {
                    path: wit(&["witness", "Owner", "view"]).path,
                    execution: Execution::Sync,
                    generics: generics.clone(),
                    inputs: vec![],
                    output: Some(raw_future.clone()),
                },
                receiver_lifetime: None,
                future: FutureCandidate {
                    trait_: wit(&["core", "future", "Future"]),
                    self_type: raw_future,
                    generics,
                    output: output.clone(),
                },
            },
            exact_output: output,
        };
        let configure = |projection: &mut Projection, evidence| {
            let ProjectedKind::ForeignType { methods, .. } =
                &mut projection.dependencies[0].items[0].kind
            else {
                unreachable!()
            };
            let method = &mut methods[1];
            method.native_path = None;
            method.native_owner = Some("witness::Owner".into());
            method.into_future = false;
            method.error = None;
            method.error_optional_depth = 0;
            method.result = ProjectedType::Bool;
            method.scoped_await = Some(Arc::new(evidence));
        };
        configure(&mut projection, evidence.clone());
        let bytes = serde_json::to_vec(&Handoff::produce(&projection)).unwrap();
        let mut decoded: Handoff = serde_json::from_slice(&bytes).unwrap();
        let mut other = evidence;
        other.exact_output = NativeType::Primitive { name: "u64".into() };
        configure(&mut projection, other);
        let mut incompatible = Handoff::produce(&projection);
        let entry = candidate(&mut decoded, namespace);
        let bind = |entry: &Callable| {
            entry
                .bind_operation(
                    projection.resolved_build_id(),
                    namespace,
                    Some("Owner"),
                    "view",
                    CallableKind::Method,
                )
                .map(|bound| bound.target_path().unwrap().to_owned())
        };
        assert_eq!(bind(entry), Ok("witness::Owner::view".into()));
        entry.binding = candidate(&mut incompatible, namespace).binding.take();
        assert_eq!(bind(entry), Err(BindingError::SignatureMismatch));
    }
}
