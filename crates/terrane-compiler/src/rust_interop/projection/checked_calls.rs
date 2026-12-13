//! Publish paired native callable declarations and their established compiler operations.
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, OnceLock};

use rustdoc_types::{Function, Id, ItemSummary};
use serde::{Deserialize, Serialize};
use terrane_interface_ir::native::{
    ArgumentConversion, BindingError, CallableSignature, CheckedCallableSurface, DeclarationId,
    NativeBinding, NativePlan, NativeScalar, NativeTarget, PublicCallable, ResolvedBuildId,
    ResultConversion, bind_checked_callable,
};
use terrane_interface_ir::{BoundMacro, NativeMacroBinding, PublicMacro};
use terrane_interface_ir::{
    Function as InterfaceFunction, Param, Receiver as PublicReceiver, Type,
};

use super::{
    ProjectedFunction, ProjectedItem, ProjectedKind, ProjectedParameter, ProjectedType, Projection,
    Receiver, binding_signature,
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
        && projected.result == ProjectedType::None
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
    fn for_operation(operation: &ProjectedFunction, associated: bool) -> Self {
        match (
            associated,
            operation.receiver.is_some(),
            operation.is_unsafe,
        ) {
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
pub(super) struct CallSlot {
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

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct Handoff {
    methods: Owners<Vec<ScalarCallable>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    slots: BTreeMap<String, BTreeMap<String, Vec<ItemSlots>>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    operations: BTreeMap<CallableKind, Owners<Vec<Callable>>>,
    macros: BTreeMap<String, BTreeMap<String, Macro>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Macro {
    declaration: PublicMacro,
    binding: Option<NativeMacroBinding>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScalarCallable {
    pub(crate) declaration: PublicCallable,
    native_owner: Option<String>,
    binding: Option<NativeBinding>,
    #[serde(skip)]
    operation: OnceLock<Arc<ProjectedFunction>>,
}

impl PartialEq for ScalarCallable {
    fn eq(&self, other: &Self) -> bool {
        self.declaration == other.declaration
            && self.binding == other.binding
            && self.native_owner == other.native_owner
    }
}

impl Eq for ScalarCallable {}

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
    source: Arc<FunctionContract>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native_owner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native_path: Option<String>,
    slot_fingerprint: Arc<str>,
    #[serde(skip)]
    source_fingerprint: OnceLock<Arc<str>>,
    #[serde(skip)]
    portable_signature_matches: OnceLock<bool>,
    binding: Option<NativeBinding<CompilerPlan, DeclarationSignature>>,
}

impl PartialEq for Callable {
    fn eq(&self, other: &Self) -> bool {
        self.declaration == other.declaration
            && self.source == other.source
            && self.native_owner == other.native_owner
            && self.native_path == other.native_path
            && self.slot_fingerprint == other.slot_fingerprint
            && self.binding == other.binding
    }
}

impl Eq for Callable {}

#[derive(Clone, Copy, Debug)]
pub(crate) struct BoundNativeCall<'a> {
    pub(crate) operation: &'a Arc<ProjectedFunction>,
    pub(crate) target_path: Option<&'a Arc<str>>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct CompilerPlan {
    kind: CallableKind,
    target_path: Arc<str>,
    operation: Arc<ProjectedFunction>,
    compiler_signature: Arc<str>,
    #[serde(skip)]
    operation_fingerprint: OnceLock<Arc<str>>,
}

impl PartialEq for CompilerPlan {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
            && self.target_path == other.target_path
            && self.operation == other.operation
            && self.compiler_signature == other.compiler_signature
    }
}

impl Eq for CompilerPlan {}

impl NativePlan<DeclarationSignature> for CompilerPlan {
    fn supports_declaration(&self, public: &PublicCallable<DeclarationSignature>) -> bool {
        let associated = !self.kind.is_free();
        let valid_kind = match self.kind {
            CallableKind::Protocol | CallableKind::ProvidedProtocol => {
                self.operation.receiver.is_some()
            }
            CallableKind::Constructor => {
                self.operation.receiver.is_none() && !self.operation.is_unsafe
            }
            kind => kind == CallableKind::for_operation(&self.operation, associated),
        };
        let valid_factory = self.operation.conditional_factory.as_ref().is_none_or(|_| {
            self.kind.is_free()
                && !self.operation.is_async
                && !self.operation.into_future
                && self.operation.error.is_none()
                && matches!(public.signature, DeclarationSignature::Compiler(_))
        });
        let valid_scoped_await = self.operation.scoped_await.as_ref().is_none_or(|_| {
            self.kind == CallableKind::Method
                && self.operation.receiver == Some(Receiver::Borrow)
                && self.operation.is_async
                && !self.operation.into_future
                && self.operation.conditional_factory.is_none()
                && scoped_method_target(&self.operation).as_deref()
                    == Some(self.target_path.as_ref())
                && matches!(public.signature, DeclarationSignature::Compiler(_))
        });
        !self.target_path.is_empty()
            && valid_kind
            && valid_factory
            && valid_scoped_await
            && match &public.signature {
                // The complete portable shape is checked against `Callable::source`
                // in `bind_operation`; a native operation alone cannot reconstruct it.
                DeclarationSignature::Portable(signature) => {
                    signature.params.len() == self.operation.parameters.len()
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
                    CallableKind::for_operation(function, false),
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
                    CallableKind::for_operation(method, true),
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
                result: None,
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
            method.parameters.iter().map(|parameter| {
                let scalar = match &parameter.ty {
                    ProjectedType::RustInt(name) => NativeScalar::from_rust_name(name),
                    ProjectedType::Int => Some(NativeScalar::I64),
                    ProjectedType::Bool => Some(NativeScalar::Bool),
                    ProjectedType::Float32 => Some(NativeScalar::F32),
                    ProjectedType::Float => Some(NativeScalar::F64),
                    _ => None,
                }
                .expect("admitted Rustdoc primitive input");
                (parameter.name.as_str(), scalar)
            }),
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
            binding: binding.ok(),
            native_owner: method.native_owner.clone(),
            operation: OnceLock::new(),
        });
        CallSlot::new(method, CallableKind::Method, Some(index), true)
    }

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
        let Ok(source) = declarations.contract(item, operation, kind) else {
            return CallSlot::new(operation, kind, None, false);
        };
        let compiler_signature: Arc<str> =
            binding_signature::compiler_fingerprint(&source, operation).into();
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
        let target_path = scoped_method_target(operation)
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
        let slot_fingerprint: Arc<str> = binding_signature::slot_fingerprint(operation).into();
        let binding = NativeBinding::from_plan(
            &declaration,
            build.clone(),
            CompilerPlan {
                kind,
                target_path: target_path.into(),
                operation: Arc::new(operation.clone()),
                compiler_signature: compiler_signature.clone(),
                operation_fingerprint: OnceLock::from(slot_fingerprint.clone()),
            },
        )
        .ok();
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
            native_owner: operation.native_owner.clone(),
            native_path: operation.native_path.clone(),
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
                .methods
                .get(namespace)
                .and_then(|owners| owners.get(owner))
                .and_then(|members| members.get(name))
                .and_then(|entries| entries.get(index))
                .ok_or(BindingError::Missing)?;
            return entry
                .bind(build, namespace, owner, name, slot.native_owner.as_deref())
                .map(|operation| BoundNativeCall {
                    operation,
                    target_path: None,
                });
        }
        let entry = self
            .candidates(namespace, owner, name, slot.kind)
            .and_then(|entries| entries.get(index))
            .ok_or(BindingError::Missing)?;
        if entry.native_owner != slot.native_owner
            || entry.native_path.is_some() != slot.has_explicit_path
        {
            return Err(BindingError::DeclarationMismatch);
        }
        entry.bind_operation(build, namespace, owner, name, slot.kind)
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

    pub(super) fn has_free_declaration(&self, namespace: &str, name: &str) -> bool {
        [CallableKind::Function, CallableKind::UnsafeFunction]
            .into_iter()
            .any(|kind| {
                self.candidates(namespace, None, name, kind)
                    .is_some_and(|entries| !entries.is_empty())
            })
    }

    #[cfg(test)]
    pub(crate) fn bind_selected(
        &self,
        build: &ResolvedBuildId,
        namespace: &str,
        owner: Option<&str>,
        function: &ProjectedFunction,
        kind: CallableKind,
    ) -> Result<BoundNativeCall<'_>, BindingError> {
        if function.uses_checked_handoff()
            && kind == CallableKind::Method
            && let Some(owner) = owner
        {
            return self
                .scalar_declaration_for(namespace, owner, function)
                .ok_or(BindingError::Missing)?
                .bind(
                    build,
                    namespace,
                    owner,
                    &function.name,
                    function.native_owner.as_deref(),
                )
                .map(|operation| BoundNativeCall {
                    operation,
                    target_path: None,
                });
        }
        let exact = self
            .selected(namespace, owner, function, kind)
            .ok_or(BindingError::Missing)?;
        exact.bind_operation(build, namespace, owner, &function.name, kind)
    }

    pub(crate) fn declaration_for(
        &self,
        namespace: &str,
        owner: Option<&str>,
        function: &ProjectedFunction,
        kind: CallableKind,
    ) -> Option<&FunctionContract> {
        Some(
            self.selected(namespace, owner, function, kind)?
                .source
                .as_ref(),
        )
    }

    fn selected(
        &self,
        namespace: &str,
        owner: Option<&str>,
        function: &ProjectedFunction,
        kind: CallableKind,
    ) -> Option<&Callable> {
        let mut slots = self
            .candidates(namespace, owner, &function.name, kind)?
            .iter()
            .filter(|callable| {
                callable.native_path == function.native_path
                    && callable.native_owner == function.native_owner
            });
        let first = slots.next()?;
        let Some(second) = slots.next() else {
            return Some(first);
        };
        let fingerprint = binding_signature::slot_fingerprint(function);
        [first, second]
            .into_iter()
            .chain(slots)
            .find(|callable| callable.slot_fingerprint.as_ref() == fingerprint)
    }

    pub(crate) fn scalar_declaration_for(
        &self,
        namespace: &str,
        owner: &str,
        function: &ProjectedFunction,
    ) -> Option<&ScalarCallable> {
        if !function.uses_checked_handoff() {
            return None;
        }
        self.methods
            .get(namespace)?
            .get(owner)?
            .get(&function.name)?
            .iter()
            .find(|callable| callable.native_owner == function.native_owner)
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
    /// The common bridge takes compiler types, not wire IR. Prepare that view
    /// once per callable, and check the pairing before returning it every time.
    fn bind(
        &self,
        build: &ResolvedBuildId,
        namespace: &str,
        owner: &str,
        name: &str,
        native_owner: Option<&str>,
    ) -> Result<&Arc<ProjectedFunction>, BindingError> {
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
        let binding = self.declaration.bind(build, self.binding.as_ref())?;
        // The slot and the binding are published independently. A closed
        // application can share its Terrane name and signature with another.
        if !matches!(binding.target(), NativeTarget::InherentMethod { owner, name: target_name }
            if Some(owner.as_str()) == native_owner && target_name == name)
        {
            return Err(BindingError::DeclarationMismatch);
        }
        Ok(self
            .operation
            .get_or_init(|| Arc::new(bridge_operation(&self.declaration, binding))))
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
        let operation_fingerprint = plan
            .operation_fingerprint
            .get_or_init(|| binding_signature::slot_fingerprint(&plan.operation).into());
        if operation_fingerprint != &self.slot_fingerprint {
            return Err(BindingError::DeclarationMismatch);
        }
        let source_fingerprint = self.source_fingerprint.get_or_init(|| {
            binding_signature::compiler_fingerprint(&self.source, &plan.operation).into()
        });
        if source_fingerprint != &plan.compiler_signature {
            return Err(BindingError::SignatureMismatch);
        }
        if let DeclarationSignature::Portable(signature) = &self.declaration.signature
            && !*self.portable_signature_matches.get_or_init(|| {
                binding_signature::signature(
                    &self.source,
                    &plan.operation.generic_parameters,
                    kind == CallableKind::Constructor,
                )
                .as_ref()
                    == Some(signature)
            })
        {
            return Err(BindingError::SignatureMismatch);
        }
        Ok(BoundNativeCall {
            operation: &plan.operation,
            target_path: Some(&plan.target_path),
        })
    }
}

fn scoped_method_target(operation: &ProjectedFunction) -> Option<String> {
    let evidence = operation.scoped_await.as_ref()?;
    let name = evidence.method.method.path.last()?;
    let owner = operation.native_owner.as_deref()?;
    Some(format!(
        "{owner}::{}",
        crate::rust_ir::native_member_name(name)
    ))
}

fn bridge_operation(declaration: &PublicCallable, binding: &NativeBinding) -> ProjectedFunction {
    let NativeTarget::InherentMethod { owner, name } = binding.target() else {
        unreachable!("validated checked member target")
    };
    let parameters = declaration
        .signature
        .params
        .iter()
        .zip(binding.arguments())
        .map(|(parameter, conversion)| {
            let ty = match conversion {
                ArgumentConversion::CheckedInteger(integer) => {
                    ProjectedType::RustInt(integer.rust_name().to_owned())
                }
                ArgumentConversion::Identity => match &parameter.ty {
                    Type::Named(name) if name == "bool" => ProjectedType::Bool,
                    Type::Named(name) if name == "float32" => ProjectedType::Float32,
                    Type::Named(name) if name == "float64" => ProjectedType::Float,
                    _ => unreachable!("validated checked member identity input"),
                },
            };
            ProjectedParameter {
                name: parameter.name.clone(),
                ty,
                borrow_lifetime: None,
                borrowed: false,
                mutable_borrow: false,
                borrowed_str: false,
                generic_parameter: None,
                generic_bounds: Vec::new(),
                generic_interface: None,
                associated_type: None,
            }
        })
        .collect();
    let receiver = match binding.receiver() {
        PublicReceiver::Shared => Receiver::Borrow,
        PublicReceiver::Mutable => Receiver::MutableBorrow,
        _ => unreachable!("validated checked member receiver"),
    };
    let result = match binding.result() {
        ResultConversion::Unit => ProjectedType::None,
    };
    ProjectedFunction {
        checked_native: true,
        conditional_factory: None,
        scoped_await: None,
        native_owner: Some(owner.clone()),
        native_path: None,
        name: name.clone(),
        parameters,
        generic_parameters: Vec::new(),
        receiver_bounds: Vec::new(),
        operation_owner_generics: Vec::new(),
        rust_generic_arguments: Vec::new(),
        result,
        destination_result: None,
        error: None,
        is_async: false,
        is_unsafe: false,
        into_future: false,
        execution_requirements: None,
        enum_operation: None,
        error_optional_depth: 0,
        chain_role: None,
        receiver_lifetime: None,
        receiver: Some(receiver),
    }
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
                .operation
                .error
                .as_deref(),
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
            let bound = handoff.bind_selected(
                build,
                namespace,
                Some("Owner"),
                &second,
                CallableKind::Method,
            )?;
            Ok((
                bound.target_path.unwrap().as_ref().to_owned(),
                bound.operation.native_execution(),
                bound
                    .operation
                    .native_failure()
                    .error_type()
                    .map(str::to_owned),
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
        assert!(
            decoded
                .declaration_for(namespace, Some("Owner"), &second, CallableKind::Method)
                .unwrap()
                .throws
        );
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
                .map(|bound| bound.target_path.unwrap().as_ref().to_owned())
        };
        assert_eq!(bind(entry), Ok("witness::Owner::view".into()));
        entry.binding = candidate(&mut incompatible, namespace).binding.take();
        assert_eq!(bind(entry), Err(BindingError::SignatureMismatch));
    }
}
