//! Whole-binding transfers in destination-directed expressions. Ordinary reads of
//! places (including field and element snapshots) do not invalidate their owners.
use super::{super::prelude::*, ungrouped_expression};

pub(in crate::semantics) struct ImplicitTransfers<'a> {
    pub(in crate::semantics) package: &'a SemanticPackage,
    pub(in crate::semantics) unit: &'a SemanticUnit,
    bindings: BTreeMap<Span, &'a TypedBinding>,
    availability_slots: BTreeSet<Span>,
}

impl<'a> ImplicitTransfers<'a> {
    pub(in crate::semantics) fn new(package: &'a SemanticPackage, unit: &'a SemanticUnit) -> Self {
        let availability_slots = unit
            .flow_availability
            .iter()
            .filter_map(|(key, availability)| {
                (*availability == FlowAvailability::MayBeUnassigned)
                    .then(|| unit.flow_binding_ids.get(key).copied())
                    .flatten()
            })
            .collect();
        let bindings = unit
            .typed_bindings
            .iter()
            .map(|binding| (binding.span, binding))
            .collect();
        Self {
            package,
            unit,
            bindings,
            availability_slots,
        }
    }

    fn binding_at(&self, value: &SyntaxNode) -> Option<&TypedBinding> {
        let span = value.span;
        (value.kind == SyntaxKind::Name).then_some(())?;
        let identity = self
            .unit
            .flow_binding_ids
            .get(&(span.file, span.start, span.end))?;
        self.bindings.get(identity).copied()
    }

    fn owned_read(
        &self,
        value: &SyntaxNode,
        destination: &ValueType,
        record: &mut impl FnMut(Span, Span),
    ) {
        let value = ungrouped_expression(value);
        let Some(binding) = self.binding_at(value) else {
            return;
        };
        let Some(actual) = self.unit.inferred_value_type(value) else {
            return;
        };
        if destination_read_transfers(
            self.package,
            self.unit,
            value,
            binding,
            &actual,
            destination,
            self.availability_slots.contains(&binding.span)
                || self.unit.completion_capture_slots.contains(&binding.span),
        ) {
            record(value.span, binding.span);
        }
    }

    pub(in crate::semantics) fn at_node(
        &self,
        node: &SyntaxNode,
        record: &mut impl FnMut(Span, Span),
    ) {
        let unit = self.unit;
        match node.kind {
            SyntaxKind::Binding | SyntaxKind::Assignment => {
                if let Some(target) = node.assignment_target()
                    && target.kind == SyntaxKind::IndexExpression
                    && let [receiver, key] = target.children.as_slice()
                    && ungrouped_expression(key).kind == SyntaxKind::Name
                    && let Ok(Some(ValueType::Map(item, _) | ValueType::UnorderedMap(item, _))) =
                        infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
                {
                    self.owned_read(key, item.value_type_ref(), record);
                }
                if let Some(target) = node.assignment_target()
                    && let Some(value) = node
                        .children
                        .last()
                        .filter(|value| value.span != target.span)
                    && ungrouped_expression(value).kind == SyntaxKind::Name
                    && let Some(destination) = self
                        .bindings
                        .get(&node.span)
                        .map(|binding| binding.value_type.clone())
                        .or_else(|| {
                            unit.inferred_value_type(target).map(|ty| {
                                // This assignment writes the pointee, not a new
                                // reference binding.
                                match ty {
                                    ValueType::MutableReference(item) => item.value_type(),
                                    ty => ty,
                                }
                            })
                        })
                {
                    self.owned_read(value, &destination, record);
                }
            }
            SyntaxKind::ReturnStatement => {
                if let Some(value) = node.children.first()
                    && ungrouped_expression(value).kind == SyntaxKind::Name
                    && let Some(destination) = unit
                        .functions_containing(node.span)
                        .min_by_key(|contract| contract.span.end - contract.span.start)
                        .and_then(|contract| contract.return_type.as_ref())
                {
                    self.owned_read(value, destination, record);
                }
            }
            SyntaxKind::CallExpression => self.call_operands(node, record),
            _ => {}
        }
    }

    fn call_operands(&self, call: &SyntaxNode, record: &mut impl FnMut(Span, Span)) {
        let [callee, arguments] = call.children.as_slice() else {
            return;
        };
        let unit = self.unit;
        let package = self.package;
        let unsafe_call = crate::syntax::call_is_unsafe(call);
        if let Some((receiver, ty, member)) =
            super::super::diagnostics::typed_member_call(unit, callee)
            && super::super::diagnostics::member_invocation_mode_at(
                package, unit, receiver, &ty, &member,
            ) == InvocationMode::Consuming
            && let Some(binding) = self.binding_at(ungrouped_expression(receiver))
            && !package.native_value_is_copyable(&ty)
            && !matches!(&ty, ValueType::Object(identity)
                if package.projection.item(&identity.namespace, &identity.name).is_some()
                    && value_type_is_cloneable(package, unit, &ty))
        {
            record(receiver.span, binding.span);
        }
        let callee_place = ungrouped_expression(callee);
        if let Some(binding) = self.binding_at(callee_place)
            && let Some(
                ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects),
            ) = unit.inferred_value_type(callee_place)
            && effects.modes.written == InvocationMode::Consuming
        {
            record(callee_place.span, binding.span);
        }
        if !arguments.children.iter().any(|argument| {
            argument
                .children
                .last()
                .is_some_and(|value| ungrouped_expression(value).kind == SyntaxKind::Name)
        }) {
            return;
        }
        let symbol =
            package.resolve_name_at(unit, callee.span.start, node_text(&unit.source, callee));
        let identity = symbol.as_ref().map(|symbol| symbol.compiler_identity());
        if identity.is_some_and(|identity| {
            identity == "/core/output::print" || identity.starts_with("intrinsic:")
        }) {
            return;
        }
        if self.collection_operands(call, callee, arguments, identity, record) {
            return;
        }
        let projected =
            super::super::bindings::projected_function_for_call(package, unit, callee, unsafe_call);
        let Some(contract) =
            super::super::calls::selected_callable_contract(package, unit, call, unsafe_call)
        else {
            if let Some(
                ValueType::Function(parameters, ..) | ValueType::AsyncFunction(parameters, ..),
            ) = unit.inferred_value_type(callee)
            {
                let variadic = parameters
                    .last()
                    .filter(|parameter| parameter.is_variadic());
                for (index, argument) in arguments.children.iter().enumerate() {
                    if let Some(value) = argument.children.last()
                        && let Some(parameter) = parameters.get(index).or(variadic)
                    {
                        self.owned_read(value, parameter.value_type_ref(), record);
                    }
                }
            }
            return;
        };
        let mut positional = 0;
        let mut named_seen = false;
        for argument in &arguments.children {
            let name = argument
                .children
                .first()
                .filter(|name| argument.children.len() > 1 && name.kind == SyntaxKind::Name);
            let Ok((index, parameter)) = super::super::calls::resolve_call_parameter(
                unit,
                argument,
                name,
                &contract,
                &mut positional,
                &mut named_seen,
            ) else {
                continue;
            };
            if borrowed_text_parameter(package, unit, &contract, index)
                || projected
                    .and_then(|function| function.parameters.get(index))
                    .is_some_and(|parameter| parameter.borrowed)
            {
                continue;
            }
            if let Some(value) = argument.children.last()
                && let Some(destination) = parameter.element_value_type()
            {
                self.owned_read(value, &destination, record);
            }
        }
    }

    fn collection_operands(
        &self,
        call: &SyntaxNode,
        callee: &SyntaxNode,
        arguments: &SyntaxNode,
        identity: Option<&str>,
        record: &mut impl FnMut(Span, Span),
    ) -> bool {
        let unit = self.unit;
        if callee.kind == SyntaxKind::Name
            && let Some(collection) =
                identity.and_then(|identity| identity.strip_prefix("/core/collections::"))
            && let Some(ty) = unit.inferred_value_type(call)
        {
            for (index, argument) in arguments.children.iter().enumerate() {
                let Some(input) = argument.children.last() else {
                    continue;
                };
                let destination = match (&ty, collection) {
                    (ValueType::List(item), "list")
                    | (ValueType::Tuple(item, _), "tuple")
                    | (ValueType::Set(item), "set")
                    | (ValueType::UnorderedSet(item), "unordered-set") => item.value_type_ref(),
                    (ValueType::Entry(key, value), "entry") => {
                        if index == 0 { key } else { value }.value_type_ref()
                    }
                    (ValueType::Map(key, value), "map")
                    | (ValueType::UnorderedMap(key, value), "unordered-map") => {
                        // A named argument is a value even when that value is
                        // itself an entry. Positional arguments supply entries.
                        if argument.children.len() == 1 {
                            if ungrouped_expression(input).kind == SyntaxKind::Name {
                                self.owned_read(
                                    input,
                                    &ValueType::Entry(key.clone(), value.clone()),
                                    record,
                                );
                            }
                            continue;
                        }
                        value.value_type_ref()
                    }
                    _ => return false,
                };
                self.owned_read(input, destination, record);
            }
            return true;
        }
        if let Ok(Some((_, ty, operation))) =
            super::super::collections::collection_member_call(unit, callee, &unit.typed_bindings)
        {
            if let (ValueType::Map(key, _) | ValueType::UnorderedMap(key, _), "set") =
                (&ty, operation.as_str())
                && let Some(input) = arguments
                    .children
                    .first()
                    .and_then(|arg| arg.children.last())
            {
                self.owned_read(input, key.value_type_ref(), record);
            }
            let item = match (&ty, operation.as_str()) {
                (ValueType::List(item), "append" | "set")
                | (ValueType::Map(_, item) | ValueType::UnorderedMap(_, item), "set")
                | (ValueType::Set(item) | ValueType::UnorderedSet(item), "add") => Some(item),
                _ => None,
            };
            if let Some(item) = item
                && let Some(value) = super::super::collections::collection_mutator_value_argument(
                    &operation, arguments,
                )
                .and_then(|argument| argument.children.last())
            {
                self.owned_read(value, item.value_type_ref(), record);
            }
            return true;
        }
        false
    }
}

fn copies(package: &SemanticPackage, ty: &ValueType) -> bool {
    match ty {
        ValueType::Optional(inner) => copies(package, inner),
        ValueType::Reference(_) => true,
        _ => {
            super::super::capabilities::rust_value_is_copy(ty)
                || package.native_value_is_copyable(ty)
        }
    }
}

pub(crate) fn destination_read_transfers(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    binding: &TypedBinding,
    actual: &ValueType,
    destination: &ValueType,
    availability_slot: bool,
) -> bool {
    let owned = |ty: &ValueType| {
        !matches!(
            ty,
            ValueType::Reference(_)
                | ValueType::MutableReference(_)
                | ValueType::SharedReference(_)
        )
    };
    if !owned(destination)
        || !owned(actual)
        || binding.scope.is_none()
        || binding.name == "this"
        || package.binding_uses_shared_storage(unit, binding)
        || matches!(actual, ValueType::Scalar(ScalarType::Int))
        || copies(package, actual)
    {
        return false;
    }
    let storage = unit
        .flow_binding_types
        .get(&binding.span)
        .unwrap_or(&binding.value_type);
    let resource = super::super::objects::application_is_resource_owning(package, storage);
    // Conditional storage usually yields a snapshot. Resource and task
    // storage instead take the payload; non-Clone native owners also take.
    if actual == storage
        && availability_slot
        && !resource
        && value_type_is_cloneable(package, unit, storage)
    {
        return false;
    }
    if matches!(actual, ValueType::Object(identity)
        if !resource && object_requires_separation(package, unit, identity))
    {
        return false;
    }
    resource
        || !(super::super::bindings::binding_read_value_is_reused(
            package,
            binding.span,
            value.span,
        ) || reusable_capture_read(unit, value))
}

pub(crate) fn reusable_capture_read(unit: &SemanticUnit, value: &SyntaxNode) -> bool {
    value.kind == SyntaxKind::Name
        && unit
            .functions_containing(value.span)
            .filter(|contract| contract.is_anonymous)
            .min_by_key(|contract| contract.span.end - contract.span.start)
            .is_some_and(|contract| {
                contract.written_invocation_mode != InvocationMode::Consuming
                    && contract
                        .captures
                        .iter()
                        .any(|capture| capture == node_text(&unit.source, value))
            })
}

// These representations snapshot a value even at its final source read.
pub(crate) fn object_requires_separation(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    identity: &ObjectIdentity,
) -> bool {
    let Some(object) = unit
        .descriptors
        .iter()
        .find(|object| object.identity == *identity)
    else {
        return false;
    };
    if object.resource_owning {
        return false;
    }
    let has_destructor = |identity: &ObjectIdentity| {
        super::super::namespaces::method_contract_with_safety(
            package, identity, "destruct", false, false,
        )
        .is_some()
    };
    let descendant_has_destructor = |identity: &ObjectIdentity| {
        package
            .class_dispatch_descendants(identity)
            .iter()
            .any(|child| has_destructor(&child.identity))
    };
    let local_has_destructor = |object: &DescriptorContract| {
        super::super::objects::effective_object_methods(unit, object)
            .iter()
            .any(|method| method.name == "destruct")
    };
    local_has_destructor(object)
        || descendant_has_destructor(identity)
        || (object.kind == ObjectKind::Interface
            && unit.descriptors.iter().any(|candidate| {
                candidate.interfaces.contains(&object.identity)
                    && (local_has_destructor(candidate)
                        || descendant_has_destructor(&candidate.identity))
            }))
}

pub(crate) fn borrowed_text_parameter(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    contract: &FunctionContract,
    index: usize,
) -> bool {
    index == 0
        && (super::super::interpolatable::borrows_key(unit, contract)
            || match contract.owner_identity.as_ref() {
                Some(owner) if owner.namespace == "/core/regex" => matches!(
                    (owner.name.as_str(), contract.name.as_str()),
                    ("regex-pattern", "matches" | "match" | "captures")
                        | ("regex-captures", "named-group")
                ),
                None if contract.name == "compile" => package
                    .namespaces
                    .get("/core/regex")
                    .and_then(|namespace| namespace.symbols.get("compile"))
                    .is_some_and(|symbol| symbol.declaration_span == Some(contract.span)),
                _ => false,
            })
}
