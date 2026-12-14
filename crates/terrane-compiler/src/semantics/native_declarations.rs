use super::prelude::*;
use crate::rust_interop::projection::{
    BindingNominals, ChainRole, ProjectedFunction, ProjectedItem, ProjectedKind,
    ProjectedMemberDemands, ProjectedNamespace, ProjectedType, Projection, Receiver,
    binding_namespace, binding_nominal_namespace, checked_calls::CallableKind as BindingKind,
    projected_member_is_demanded,
};
use terrane_interface_ir::native::CallableSignature;

/// Checker-ready declarations with a dedicated origin, not a Terrane syntax tree.
pub(super) struct NativeDeclarations {
    pub(super) source: SourceFile,
    pub(super) symbols: BTreeMap<String, Symbol>,
    pub(super) functions: Vec<FunctionContract>,
    pub(super) descriptors: Vec<DescriptorContract>,
    pub(super) imports: Vec<Import>,
}

/// Public nominal layout, independent of both native storage and caller spans.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NativeNominal {
    kind: NativeNominalKind,
    generic_parameters: Vec<(String, Option<ObjectIdentity>)>,
    fields: Vec<NativeField>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
enum NativeNominalKind {
    Class,
    Enum,
    Interface,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct NativeField {
    name: String,
    value_type: ValueType,
    is_static: bool,
    has_value: bool,
}

impl NativeNominal {
    /// Source-level instance fields, also used to build the checker's descriptor.
    pub(crate) fn instance_fields(&self) -> impl Iterator<Item = (&str, &ValueType)> {
        self.fields
            .iter()
            .filter(|field| !field.is_static)
            .map(|field| (field.name.as_str(), &field.value_type))
    }
}

struct Producer<'a> {
    projection: &'a Projection,
    plan: &'a ProjectedNamespace<'a>,
    identities: std::cell::OnceCell<BTreeMap<&'a str, ObjectIdentity>>,
    source_id: u32,
    origin: String,
    symbols: BTreeMap<String, Symbol>,
    functions: Vec<FunctionContract>,
    descriptors: Vec<DescriptorContract>,
}

fn object_identity(namespace: &str, name: &str, item: Option<&ProjectedItem>) -> ObjectIdentity {
    let unsafe_ = matches!(item.map(|item| &item.kind), Some(ProjectedKind::Interface(interface)) if interface.is_unsafe);
    ObjectIdentity::new(namespace, name).with_safety(unsafe_)
}

/// Build source-level contracts without consulting bindings or inheriting
/// caller source IDs. Nominal lookup is shared across operations.
pub(crate) struct BindingDeclarations<'a> {
    projection: &'a Projection,
    nominals: std::cell::OnceCell<BindingNominals<'a>>,
}

impl<'a> BindingDeclarations<'a> {
    pub(crate) fn new(projection: &'a Projection) -> Self {
        Self {
            projection,
            nominals: std::cell::OnceCell::new(),
        }
    }

    pub(crate) fn contract(
        &self,
        item: &ProjectedItem,
        function: &ProjectedFunction,
        kind: BindingKind,
    ) -> Result<FunctionContract, String> {
        #[cfg(test)]
        crate::rust_interop::projection::work::typed_declaration_production();
        let plan = binding_namespace(&self.nominals, self.projection, item, function);
        let owner = object_identity(&item.namespace, &item.name, Some(item));
        let kind = match kind {
            BindingKind::Function | BindingKind::UnsafeFunction => CallableKind::Free,
            BindingKind::Method | BindingKind::UnsafeMethod => CallableKind::Method(&owner),
            BindingKind::Static | BindingKind::UnsafeStatic => CallableKind::Static(&owner),
            BindingKind::Constructor => CallableKind::Constructor(&owner),
            BindingKind::Protocol => CallableKind::Protocol(&owner, false),
            BindingKind::ProvidedProtocol => CallableKind::Protocol(&owner, true),
        };
        Producer::new(self.projection, &plan, 0).projected_callable(function, kind)
    }

    pub(crate) fn nominal(&self, item: &ProjectedItem) -> Result<Option<NativeNominal>, String> {
        let (kind, fields, constants, generics) = match &item.kind {
            ProjectedKind::ForeignType {
                fields,
                constants,
                generic_parameters,
                ..
            } => (
                NativeNominalKind::Class,
                fields.as_slice(),
                constants.as_slice(),
                generic_parameters.as_slice(),
            ),
            ProjectedKind::Enum {
                constants,
                generic_parameters,
                ..
            } => (
                NativeNominalKind::Enum,
                &[][..],
                constants.as_slice(),
                generic_parameters.as_slice(),
            ),
            ProjectedKind::Interface(_) => {
                (NativeNominalKind::Interface, &[][..], &[][..], &[][..])
            }
            ProjectedKind::Function(_) | ProjectedKind::Macro(_) => return Ok(None),
        };
        #[cfg(test)]
        crate::rust_interop::projection::work::typed_declaration_production();
        let plan = binding_nominal_namespace(
            &self.nominals,
            self.projection,
            item,
            fields
                .iter()
                .map(|field| &field.ty)
                .chain(constants.iter().map(|field| &field.ty)),
        );
        let producer = Producer::new(self.projection, &plan, 0);
        let fields = fields
            .iter()
            .map(|field| (&field.name, &field.ty, false, false))
            .chain(
                constants
                    .iter()
                    .map(|field| (&field.name, &field.ty, true, field.terrane_value.is_some())),
            )
            .map(|(name, ty, is_static, has_value)| {
                Ok(NativeField {
                    name: name.clone(),
                    value_type: producer.value_type(ty, false)?,
                    is_static,
                    has_value,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let generic_parameters = generics
            .iter()
            .map(|generic| {
                let bound = match generic.rust_bounds.as_slice() {
                    [bound] => self
                        .nominals
                        .get_or_init(|| BindingNominals::new(self.projection))
                        .find(bound, "")
                        .map(|item| object_identity(&item.namespace, &item.name, Some(item))),
                    _ => None,
                };
                (generic.name.clone(), bound)
            })
            .collect();
        Ok(Some(NativeNominal {
            kind,
            generic_parameters,
            fields,
        }))
    }
}

pub(super) fn publish(
    projection: &Projection,
    plan: &ProjectedNamespace<'_>,
    demands: &ProjectedMemberDemands,
    source_id: u32,
    path: &str,
) -> Result<NativeDeclarations, String> {
    let mut producer = Producer::new(projection, plan, source_id);
    let mut imports = BTreeMap::new();
    for (name, item) in &plan.nominals {
        if let Some(item) = item.filter(|item| item.namespace != plan.namespace) {
            imports.insert(
                (name.as_str(), item.namespace.as_str(), item.name.as_str()),
                producer.span(name),
            );
        } else {
            producer.nominal(name, *item, demands)?;
        }
    }
    for (name, item) in &plan.reexports {
        let key = (*name, item.namespace.as_str(), item.name.as_str());
        imports.entry(key).or_insert_with(|| producer.span(name));
    }
    for item in &plan.callables {
        let contract = match &item.kind {
            ProjectedKind::Function(function) => producer.callable(function, CallableKind::Free)?,
            ProjectedKind::Macro(_) => {
                let span = producer.span(&item.name);
                producer.symbol(&item.name, span, SymbolKind::Macro, false)?;
                continue;
            }
            _ => unreachable!("the producer selected a callable declaration"),
        };
        producer.symbol(
            &item.name,
            contract.span,
            SymbolKind::Function,
            contract.is_unsafe,
        )?;
        producer.functions.push(contract);
    }
    let source = SourceFile::new(source_id, path.into(), producer.origin);
    let imports = imports
        .into_iter()
        .map(|((alias, target, object), span)| Import {
            source: source.clone(),
            bundled: true,
            namespace: plan.namespace.clone(),
            target: target.to_owned(),
            namespace_wide: false,
            object: object.to_owned(),
            alias: alias.to_owned(),
            span,
        })
        .collect();
    Ok(NativeDeclarations {
        source,
        symbols: producer.symbols,
        functions: producer.functions,
        descriptors: producer.descriptors,
        imports,
    })
}

#[derive(Clone, Copy)]
enum CallableKind<'a> {
    Free,
    Constructor(&'a ObjectIdentity),
    Method(&'a ObjectIdentity),
    Static(&'a ObjectIdentity),
    Protocol(&'a ObjectIdentity, bool),
}

impl<'a> CallableKind<'a> {
    fn owner(self) -> Option<&'a ObjectIdentity> {
        match self {
            Self::Free => None,
            Self::Constructor(owner)
            | Self::Method(owner)
            | Self::Static(owner)
            | Self::Protocol(owner, _) => Some(owner),
        }
    }
}

impl<'a> Producer<'a> {
    fn new(projection: &'a Projection, plan: &'a ProjectedNamespace<'a>, source_id: u32) -> Self {
        // Checker intake uses the already published contracts. Only fresh
        // interface production needs to resolve projected type names.
        Self {
            projection,
            plan,
            identities: std::cell::OnceCell::new(),
            source_id,
            origin: String::new(),
            symbols: BTreeMap::new(),
            functions: Vec::new(),
            descriptors: Vec::new(),
        }
    }

    fn identities(&self) -> &BTreeMap<&'a str, ObjectIdentity> {
        self.identities.get_or_init(|| {
            self.plan
                .nominals
                .iter()
                .map(|(name, item)| {
                    let (namespace, canonical_name) = item
                        .filter(|item| item.namespace != self.plan.namespace)
                        .map_or((self.plan.namespace.as_str(), name.as_str()), |item| {
                            (item.namespace.as_str(), item.name.as_str())
                        });
                    (
                        name.as_str(),
                        object_identity(namespace, canonical_name, *item),
                    )
                })
                .chain(self.plan.reexports.iter().map(|(name, item)| {
                    (
                        *name,
                        object_identity(&item.namespace, &item.name, Some(item)),
                    )
                }))
                .collect()
        })
    }

    /// Origin text is only a display label for diagnostics and declaration jumps.
    /// No semantic property is read back from it.
    fn span(&mut self, name: &str) -> Span {
        let start = self.origin.len();
        self.origin.push_str(name);
        let end = self.origin.len();
        self.origin.push('\n');
        Span::new(self.source_id, start, end)
    }

    fn symbol(
        &mut self,
        name: &str,
        span: Span,
        kind: SymbolKind,
        unsafe_: bool,
    ) -> Result<(), String> {
        let key = if unsafe_ {
            format!("unsafe::{name}")
        } else {
            name.to_owned()
        };
        let namespace = &self.plan.namespace;
        let symbol = Symbol {
            identity: format!("{namespace}::{name}"),
            lowering_identity: None,
            name: name.to_owned(),
            namespace: namespace.clone(),
            visibility: Visibility::Public,
            global: false,
            constant: false,
            kind,
            declaration_span: Some(span),
            binding_span: Some(span),
        };
        if self.symbols.insert(key, symbol).is_some() {
            return Err(format!(
                "duplicate projected declaration `{namespace}::{name}`"
            ));
        }
        Ok(())
    }

    fn nominal(
        &mut self,
        name: &str,
        item: Option<&ProjectedItem>,
        demands: &ProjectedMemberDemands,
    ) -> Result<(), String> {
        let identity = object_identity(&self.plan.namespace, name, item);
        let span = self.span(name);
        let mut descriptor = DescriptorContract {
            name: name.to_owned(),
            span,
            kind: ObjectKind::Class,
            generic_parameters: Vec::new(),
            is_unsafe: identity.is_unsafe,
            resource_owning: false,
            builtin: None,
            categories: vec![TypeCategory::Value, TypeCategory::Object],
            operations: BTreeMap::new(),
            members: BTreeSet::from(["type".to_owned()]),
            methods: BTreeSet::new(),
            invocation_only_methods: BTreeSet::new(),
            static_members: BTreeSet::new(),
            static_methods: BTreeSet::new(),
            base: None,
            interfaces: Vec::new(),
            traits: Vec::new(),
            fields: Vec::new(),
            associated_types: Vec::new(),
            identity,
        };
        if let Some(item) = item {
            self.nominal_members(item, &mut descriptor, demands)?;
        }
        let kind = match descriptor.kind {
            ObjectKind::Interface => SymbolKind::Interface,
            ObjectKind::Enum => SymbolKind::Enum,
            _ => SymbolKind::Class,
        };
        self.symbol(name, span, kind, descriptor.is_unsafe)?;
        self.descriptors.push(descriptor);
        Ok(())
    }

    fn nominal_members(
        &mut self,
        item: &ProjectedItem,
        descriptor: &mut DescriptorContract,
        demands: &ProjectedMemberDemands,
    ) -> Result<(), String> {
        let owner = &descriptor.identity;
        let nominal = self
            .projection
            .interface_inventory
            .nominal(&item.namespace, &item.name)
            .ok_or_else(|| {
                format!(
                    "missing published nominal declaration for `{}`",
                    owner.qualified()
                )
            })?;
        descriptor.kind = match nominal.kind {
            NativeNominalKind::Class => ObjectKind::Class,
            NativeNominalKind::Enum => ObjectKind::Enum,
            NativeNominalKind::Interface => ObjectKind::Interface,
        };
        for (name, bound) in &nominal.generic_parameters {
            descriptor
                .generic_parameters
                .push(GenericParameterContract {
                    name: name.clone(),
                    span: self.span(name),
                    bound: bound.clone(),
                });
        }
        for field in &nominal.fields {
            descriptor.fields.push(self.field(field));
        }
        let (methods, static_methods) = match &item.kind {
            ProjectedKind::ForeignType {
                constructor,
                methods,
                static_methods,
                ..
            } => {
                if let Some(constructor) = constructor {
                    let contract = self.callable(constructor, CallableKind::Constructor(owner))?;
                    self.functions.push(contract);
                }
                (methods, static_methods)
            }
            ProjectedKind::Enum {
                methods,
                static_methods,
                ..
            } => (methods, static_methods),
            ProjectedKind::Interface(interface) => {
                for method in &interface.methods {
                    let mut contract = self.callable(
                        &method.function,
                        CallableKind::Protocol(owner, method.provided),
                    )?;
                    // Rust-owned callback entry moves the erased invocation
                    // into the runtime, even in a cooperative package.
                    if contract.is_async && interface.send {
                        contract.task_transferability = TaskTransferability::RustProven;
                    }
                    descriptor.members.insert(contract.name.clone());
                    descriptor.methods.insert(contract.name.clone());
                    self.functions.push(contract);
                }
                return Ok(());
            }
            _ => unreachable!("the producer selected a nominal declaration"),
        };
        for field in &descriptor.fields {
            if field.is_static {
                &mut descriptor.static_members
            } else {
                &mut descriptor.members
            }
            .insert(field.name.clone());
        }
        for (method, is_static) in methods
            .iter()
            .map(|method| (method, false))
            .chain(static_methods.iter().map(|method| (method, true)))
        {
            if !projected_member_is_demanded(&owner.namespace, &owner.name, &method.name, demands) {
                continue;
            }
            let kind = if is_static {
                CallableKind::Static(owner)
            } else {
                CallableKind::Method(owner)
            };
            let contract = self.callable(method, kind)?;
            let (members, methods) = if is_static {
                (
                    &mut descriptor.static_members,
                    &mut descriptor.static_methods,
                )
            } else {
                (&mut descriptor.members, &mut descriptor.methods)
            };
            members.insert(contract.name.clone());
            methods.insert(contract.name.clone());
            self.functions.push(contract);
        }
        Ok(())
    }

    fn field(&mut self, field: &NativeField) -> ObjectField {
        let NativeField {
            name,
            value_type,
            is_static,
            has_value,
        } = field;
        let span = self.span(name);
        let defaulted = *has_value || canonical_default(value_type).is_some();
        ObjectField {
            name: name.clone(),
            span,
            initializer_span: None,
            required: !*is_static && !defaulted,
            is_static: *is_static,
            metadata: ObjectFieldMetadata {
                external_name: name.clone(),
                defaulted,
                optional: matches!(value_type, ValueType::Optional(_)),
                secret: false,
                visibility: "public".to_owned(),
            },
            value_type: value_type.clone(),
        }
    }

    fn base_callable(&mut self, name: &str, kind: CallableKind<'_>) -> FunctionContract {
        FunctionContract {
            name: name.to_owned(),
            span: self.span(name),
            owner: kind.owner().map(|owner| owner.name.clone()),
            owner_identity: kind.owner().cloned(),
            is_anonymous: false,
            projected_provided: matches!(kind, CallableKind::Protocol(_, true)),
            captures: Vec::new(),
            generic_parameters: Vec::new(),
            parameters: Vec::new(),
            return_type: None,
            exported: matches!(kind, CallableKind::Free),
            thrown_types: Vec::new(),
            escaping_throwables: BTreeSet::new(),
            throws: false,
            is_async: false,
            is_unsafe: false,
            task_transferability: TaskTransferability::Local,
            async_result_lenders: None,
            async_writer_lenders: Vec::new(),
            is_static: matches!(kind, CallableKind::Static(_)),
            static_class_result: StaticClassResult::Declared,
            written_invocation_mode: InvocationMode::Shared,
            exact_invocation_mode: InvocationMode::Shared,
            execution_requirements: crate::execution::ExecutionRequirements::default(),
        }
    }

    fn checked_callable(
        &mut self,
        contract: &mut FunctionContract,
        signature: &CallableSignature,
    ) -> Result<(), String> {
        use terrane_interface_ir::Receiver as PublicReceiver;
        if !signature.generics.is_empty() {
            return Err(
                "checked native method unexpectedly has a public generic binder".to_owned(),
            );
        }
        let mut parameter_names = BTreeSet::new();
        for parameter in &signature.params {
            if !parameter_names.insert(parameter.name.as_str()) {
                return Err(format!("duplicate native parameter `{}`", parameter.name));
            }
            contract.parameters.push(ParameterContract {
                name: parameter.name.clone(),
                span: self.span(&parameter.name),
                value_type: Some(self.public_scalar(&parameter.ty)?),
                optional: false,
                mutable: false,
                variadic: false,
            });
        }
        contract.return_type = signature
            .result
            .as_ref()
            .map(|ty| self.public_scalar(ty))
            .transpose()?;
        contract.thrown_types = signature
            .throws
            .as_ref()
            .map(|ty| self.public_scalar(ty))
            .transpose()?
            .into_iter()
            .collect();
        contract.throws = signature.throws.is_some();
        contract.is_async = signature.is_async;
        contract.is_static = signature.receiver == PublicReceiver::Static;
        let mode = match signature.receiver {
            PublicReceiver::Mutable => InvocationMode::Mutable,
            PublicReceiver::Consuming => InvocationMode::Consuming,
            _ => InvocationMode::Shared,
        };
        contract.written_invocation_mode = mode;
        contract.exact_invocation_mode = mode;
        Ok(())
    }

    fn public_scalar(&self, ty: &terrane_interface_ir::Type) -> Result<ValueType, String> {
        if let terrane_interface_ir::Type::Named(name) = ty
            && let Some(scalar) = ScalarType::from_source_name(name)
        {
            return Ok(ValueType::Scalar(scalar));
        }
        Err(format!(
            "invalid checked native method type `{ty:?}` in {}",
            self.plan.namespace
        ))
    }

    fn callable(
        &mut self,
        function: &ProjectedFunction,
        kind: CallableKind<'_>,
    ) -> Result<FunctionContract, String> {
        // The checked scalar slice has an independent public declaration paired
        // with its binding; no ABI information is needed for checking a signature.
        if let CallableKind::Method(owner) = kind
            && let Some(callable) = self.projection.checked_calls.scalar_declaration_for(
                &owner.namespace,
                &owner.name,
                function,
            )
        {
            let mut contract = self.base_callable(&function.name, kind);
            self.checked_callable(&mut contract, &callable.declaration.signature)?;
            return Ok(contract);
        }
        let owner = kind.owner();
        let namespace = owner.map_or(self.plan.namespace.as_str(), |owner| {
            owner.namespace.as_str()
        });
        let binding_kind = match (kind, function.is_unsafe) {
            (CallableKind::Free, false) => BindingKind::Function,
            (CallableKind::Free, true) => BindingKind::UnsafeFunction,
            (CallableKind::Method(_), false) => BindingKind::Method,
            (CallableKind::Method(_), true) => BindingKind::UnsafeMethod,
            (CallableKind::Static(_), false) => BindingKind::Static,
            (CallableKind::Static(_), true) => BindingKind::UnsafeStatic,
            (CallableKind::Protocol(_, false), _) => BindingKind::Protocol,
            (CallableKind::Protocol(_, true), _) => BindingKind::ProvidedProtocol,
            (CallableKind::Constructor(_), _) => BindingKind::Constructor,
        };
        let mut contract = self
            .projection
            .checked_calls
            .declaration_for(
                namespace,
                owner.map(|owner| owner.name.as_str()),
                function,
                binding_kind,
            )
            .cloned()
            .ok_or_else(|| {
                format!(
                    "missing published declaration for `{namespace}::{}`",
                    function.name
                )
            })?;
        contract.span = self.span(&contract.name);
        contract.owner = owner.map(|owner| owner.name.clone());
        contract.owner_identity = owner.cloned();
        // An open `Self` result follows the selected owner, including its
        // defaults. A different application of the same nominal does not.
        // Restore this checker-only fact on both fresh and cached intake.
        if contract.is_static
            && !function.operation_owner_generics.is_empty()
            && let ProjectedType::Foreign { rust_path, .. } = &function.result
            && function.native_owner.as_ref() == Some(rust_path)
        {
            contract.static_class_result = StaticClassResult::Effective;
        }
        contract.captures.clear();
        contract.escaping_throwables.clear();
        contract.exact_invocation_mode = contract.written_invocation_mode;
        for parameter in &mut contract.parameters {
            parameter.span = self.span(&parameter.name);
        }
        for generic in &mut contract.generic_parameters {
            generic.span = self.span(&generic.name);
        }
        Ok(contract)
    }

    fn projected_callable(
        &mut self,
        function: &ProjectedFunction,
        kind: CallableKind<'_>,
    ) -> Result<FunctionContract, String> {
        let mut contract = self.base_callable(&function.name, kind);
        contract.is_unsafe = !matches!(kind, CallableKind::Protocol(..)) && function.is_unsafe;
        contract.is_async = function.is_async;
        if function.is_async {
            contract.execution_requirements =
                crate::execution::ExecutionRequirements::for_async(true);
        }
        if let Some(error) = &function.error {
            let (namespace, name) = self
                .projection
                .projected_error_identity(error)
                .unwrap_or(("/core/errors", "dependency-error"));
            contract.throws = true;
            contract
                .thrown_types
                .push(ValueType::Object(ObjectIdentity::new(namespace, name)));
        }
        let mode = match function.receiver {
            Some(receiver) if receiver.consumes() => InvocationMode::Consuming,
            Some(Receiver::MutableBorrow) => InvocationMode::Mutable,
            _ if matches!(kind, CallableKind::Constructor(_)) => InvocationMode::Mutable,
            _ => InvocationMode::Shared,
        };
        contract.written_invocation_mode = mode;
        contract.exact_invocation_mode = mode;
        let scoped_result = matches!(function.result, ProjectedType::InvocationScoped { .. });
        let declare_result = match kind {
            CallableKind::Constructor(_) => false,
            CallableKind::Protocol(..) => true,
            _ => {
                (function.destination_result.is_none()
                    || scoped_result
                    || function.receiver.is_some())
                    && !(function.chain_role == Some(ChainRole::Root)
                        && matches!(
                            function.result,
                            ProjectedType::Opaque {
                                anonymous_chain: true,
                                ..
                            }
                        ))
            }
        };
        if declare_result && function.result != ProjectedType::None {
            contract.return_type = Some(self.value_type(&function.result, false)?);
            if matches!(
                kind,
                CallableKind::Method(_) | CallableKind::Static(_) | CallableKind::Protocol(..)
            ) && let ProjectedType::InvocationScoped {
                rust_type,
                lifetimes,
                owned,
                expression_scoped,
                ..
            } = &function.result
                && let Some((namespace, name)) = self.projection.borrowed_scope_owner(owned)
            {
                contract.return_type = Some(ValueType::InvocationScopedNative {
                    rust_type: rust_type.clone(),
                    concrete: false,
                    family: ObjectIdentity::new(namespace, name),
                    lifetimes: lifetimes.clone(),
                    expression_scoped: *expression_scoped,
                    region: None,
                });
            }
        }
        contract.parameters = self.projected_parameters(function, kind, scoped_result)?;
        Ok(contract)
    }

    fn projected_parameters(
        &mut self,
        function: &ProjectedFunction,
        kind: CallableKind<'_>,
        scoped_result: bool,
    ) -> Result<Vec<ParameterContract>, String> {
        let mut parameters = Vec::with_capacity(function.parameters.len());
        let mut parameter_names = BTreeSet::new();
        for parameter in &function.parameters {
            if !parameter_names.insert(parameter.name.as_str()) {
                return Err(format!("duplicate native parameter `{}`", parameter.name));
            }
            let mut value_type = self.value_type(&parameter.ty, false)?;
            if !matches!(kind, CallableKind::Protocol(..))
                && let Some(associated) = &parameter.associated_type
                && matches!(parameter.ty, ProjectedType::Foreign { .. })
                && let ValueType::Object(identity) = value_type
            {
                value_type = ValueType::Object(
                    identity.with_application(self.value_type(&associated.ty, false)?),
                );
            }
            let (borrowed, mutable) = match kind {
                CallableKind::Protocol(_, provided) => {
                    (!provided && parameter.borrowed, parameter.mutable_borrow)
                }
                _ => (
                    parameter.mutable_borrow || (parameter.borrowed && scoped_result),
                    parameter.mutable_borrow,
                ),
            };
            if borrowed {
                value_type = reference(value_type, mutable);
            }
            parameters.push(ParameterContract {
                name: parameter.name.clone(),
                span: self.span(&parameter.name),
                value_type: Some(value_type),
                optional: false,
                mutable: false,
                variadic: false,
            });
        }
        Ok(parameters)
    }

    fn named_identity(&self, path: &str, name: &str) -> Option<ObjectIdentity> {
        let name = self.plan.aliases.get(path).map_or(name, String::as_str);
        self.identities().get(name).cloned()
    }

    fn selector(&self, ty: &ProjectedType) -> Option<ValueType> {
        match ty {
            ProjectedType::RustInt(name) => ScalarType::ALL
                .into_iter()
                .find(|scalar| scalar.rust_type() == Some(name.as_str()))
                .map(ValueType::Scalar),
            ProjectedType::Foreign {
                rust_path,
                base_rust_path,
                name,
                arguments,
            } => {
                let base = self.named_identity(base_rust_path, "")?;
                if arguments.is_empty() {
                    self.named_identity(rust_path, name).map(ValueType::Object)
                } else {
                    let arguments = arguments
                        .iter()
                        .map(|ty| self.selector(ty))
                        .collect::<Option<Vec<_>>>()?;
                    Some(ValueType::Object(base.with_type_arguments(arguments)))
                }
            }
            ProjectedType::Sequence { item, .. } => {
                Some(ValueType::List(ElementType::new(self.selector(item)?)))
            }
            ProjectedType::Optional(inner) => {
                Some(ValueType::Optional(Box::new(self.selector(inner)?)))
            }
            ProjectedType::FixedInt(_)
            | ProjectedType::Float32
            | ProjectedType::Float
            | ProjectedType::Int
            | ProjectedType::Bool
            | ProjectedType::String
            | ProjectedType::BorrowedString
            | ProjectedType::Bytes
            | ProjectedType::BorrowedBytes
            | ProjectedType::None => self.value_type(ty, false).ok(),
            _ => None,
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one closed compiler type model feeds native declaration checking"
    )]
    fn value_type(&self, ty: &ProjectedType, callback_result: bool) -> Result<ValueType, String> {
        let nested = |ty| self.value_type(ty, callback_result);
        let elem = |ty| nested(ty).map(ElementType::new);
        let invalid = || {
            format!(
                "invalid projected declaration type `{}` in {}",
                ty.terrane_name(),
                self.plan.namespace
            )
        };
        Ok(match ty {
            ProjectedType::None => ValueType::Scalar(ScalarType::None),
            ProjectedType::Bool => ValueType::Scalar(ScalarType::Bool),
            ProjectedType::Int | ProjectedType::RustInt(_) => ValueType::Scalar(ScalarType::Int),
            ProjectedType::FixedInt(_) => ValueType::Scalar(
                ScalarType::from_source_name(&ty.terrane_name()).ok_or_else(invalid)?,
            ),
            ProjectedType::Float => ValueType::Scalar(ScalarType::Float64),
            ProjectedType::Float32 => ValueType::Scalar(ScalarType::Float32),
            ProjectedType::Char | ProjectedType::String | ProjectedType::BorrowedString => {
                ValueType::Scalar(ScalarType::String)
            }
            ProjectedType::Bytes | ProjectedType::BorrowedBytes => {
                ValueType::Scalar(ScalarType::Bytes)
            }
            ProjectedType::Generic(name) => ValueType::ProjectedGeneric(name.clone()),
            ProjectedType::Associated(_) => ValueType::ProjectedAssociated,
            ProjectedType::Opaque { .. } => return Err(invalid()),
            ProjectedType::Reference { inner, .. } => nested(inner)?,
            ProjectedType::Optional(inner) => ValueType::Optional(Box::new(nested(inner)?)),
            ProjectedType::AsyncIterationStep(inner) => ValueType::AsyncIterationStep(elem(inner)?),
            ProjectedType::AsyncSinkOutcome => ValueType::AsyncSinkOutcome,
            ProjectedType::Sequence { item, .. } => ValueType::List(elem(item)?),
            ProjectedType::Mapping {
                key,
                value,
                ordered,
                ..
            } => {
                let key = elem(key)?;
                if key.scalar().is_none() {
                    return Err(invalid());
                }
                if *ordered {
                    ValueType::Map(key, elem(value)?)
                } else {
                    ValueType::UnorderedMap(key, elem(value)?)
                }
            }
            ProjectedType::Set { item, ordered, .. } => {
                let item = elem(item)?;
                if item.scalar().is_none() {
                    return Err(invalid());
                }
                if *ordered {
                    ValueType::Set(item)
                } else {
                    ValueType::UnorderedSet(item)
                }
            }
            ProjectedType::Tuple(items) => {
                let head = items
                    .first()
                    .ok_or_else(|| format!("empty projected tuple in {}", self.plan.namespace))?;
                ValueType::Tuple(elem(head)?, None)
            }
            ProjectedType::Foreign {
                rust_path,
                base_rust_path,
                name,
                arguments,
            } => {
                if !arguments.is_empty()
                    && let Some(base) = self.named_identity(base_rust_path, "")
                    && let Some(arguments) = arguments
                        .iter()
                        .map(|ty| self.selector(ty))
                        .collect::<Option<Vec<_>>>()
                {
                    ValueType::Object(base.with_type_arguments(arguments))
                } else {
                    ValueType::Object(self.named_identity(rust_path, name).ok_or_else(invalid)?)
                }
            }
            ProjectedType::OwnedInterface {
                trait_path,
                name,
                associated_type,
                ..
            } => {
                let base = self.named_identity(trait_path, name).ok_or_else(invalid)?;
                ValueType::Object(if let Some(binding) = associated_type {
                    base.with_application(self.value_type(&binding.ty, false)?)
                } else {
                    base
                })
            }
            ProjectedType::InvocationScoped {
                owned,
                name,
                expression_scoped,
                ..
            } => {
                if !callback_result && !owned.contains_open_generic() {
                    if *expression_scoped && matches!(owned.as_ref(), ProjectedType::Optional(_)) {
                        return self
                            .identities()
                            .get(name.as_str())
                            .cloned()
                            .map(ValueType::Object)
                            .ok_or_else(invalid);
                    }
                    if *expression_scoped || matches!(owned.as_ref(), ProjectedType::Foreign { .. })
                    {
                        return nested(owned);
                    }
                }
                ValueType::InvocationScopedNative {
                    rust_type: "host-invocation-scoped-native".to_owned(),
                    concrete: false,
                    family: ObjectIdentity::new("/deps", "invocation-scoped-native"),
                    lifetimes: Vec::new(),
                    expression_scoped: false,
                    region: None,
                }
            }
            ProjectedType::Callback {
                parameters,
                parameter_borrows,
                parameter_rust_types,
                result,
                invocation_mode,
                is_async,
                ..
            } => {
                let parameters = parameters.iter().enumerate().map(|(index, ty)| {
                    let mut value_type = self.value_type(ty, false)?;
                    if parameter_borrows.get(index) == Some(&true) {
                        let mutable = parameter_rust_types.get(index).is_some_and(|rust| matches!(
                            syn::parse_str::<syn::Type>(rust),
                            Ok(syn::Type::Reference(reference)) if reference.mutability.is_some()
                        ));
                        value_type = reference(value_type, mutable);
                    }
                    Ok(CallableParameterType::fixed(ElementType::new(value_type)))
                }).collect::<Result<Vec<_>, String>>()?;
                let result = ElementType::new(self.value_type(result, true)?);
                let mut effects = CallableEffects::infallible();
                effects.modes.written = *invocation_mode;
                effects.modes.exact = *invocation_mode;
                if *is_async {
                    ValueType::AsyncFunction(
                        parameters,
                        result,
                        TaskTransferability::Transferable,
                        effects,
                    )
                } else {
                    ValueType::Function(parameters, result, effects)
                }
            }
        })
    }
}

fn reference(ty: ValueType, mutable: bool) -> ValueType {
    let inner = ElementType::new(ty);
    if mutable {
        ValueType::MutableReference(inner)
    } else {
        ValueType::Reference(inner)
    }
}
