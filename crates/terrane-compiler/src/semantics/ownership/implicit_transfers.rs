//! Whole-binding transfers in destination-directed expressions. Ordinary reads of
//! places (including field and element snapshots) do not invalidate their owners.
use super::{super::prelude::*, ungrouped_expression};

pub(in crate::semantics) struct ImplicitTransfers<'a> {
    pub(in crate::semantics) package: &'a SemanticPackage,
    pub(in crate::semantics) unit: &'a SemanticUnit,
}

impl<'a> ImplicitTransfers<'a> {
    pub(in crate::semantics) fn new(package: &'a SemanticPackage, unit: &'a SemanticUnit) -> Self {
        Self { package, unit }
    }

    fn binding_at(&self, value: &SyntaxNode) -> Option<&TypedBinding> {
        let span = value.span;
        (value.kind == SyntaxKind::Name).then_some(())?;
        let identity = self
            .unit
            .flow_binding_ids
            .get(&(span.file, span.start, span.end))?;
        self.unit.binding_by_span(*identity)
    }

    fn decision(
        &self,
        value: &SyntaxNode,
        binding: &TypedBinding,
        destination: Option<&ValueType>,
        project: impl FnOnce(DestinationRead, &ValueType, &ValueType) -> DestinationRead,
    ) -> Option<DestinationRead> {
        let Some(destination) = destination else {
            return Some(DestinationRead::Consuming);
        };
        let actual = self.unit.inferred_value_type(value)?;
        let read = destination_read(
            self.package,
            self.unit,
            value,
            binding,
            &actual,
            destination,
            || {
                self.unit.completion_capture_slots.contains(&binding.span)
                    || self.unit.may_be_unassigned(binding.span, true)
            },
        );
        Some(project(read, &actual, destination))
    }

    pub(in crate::semantics) fn at_node(
        &self,
        node: &SyntaxNode,
        record: &mut impl FnMut(Span, Span),
    ) {
        owned_operands(self.package, self.unit, node, &mut |value, destination| {
            let value = ungrouped_expression(value);
            let Some(binding) = self.binding_at(value) else {
                return;
            };
            if self
                .decision(value, binding, destination, |read, _, _| read)
                .is_some_and(DestinationRead::transfers)
            {
                record(value.span, binding.span);
            }
        });
    }

    // A semantic last use permits a transfer. Only the explanation needs
    // to distinguish a carrier that lowering still clones at that point.
    fn explain_carrier(
        &self,
        node: &SyntaxNode,
        value: &SyntaxNode,
        binding: &TypedBinding,
        read: DestinationRead,
        actual: &ValueType,
        expected: &ValueType,
    ) -> DestinationRead {
        let reuse = match read {
            DestinationRead::LastUse => None,
            DestinationRead::Preserve(witness) => Some(witness),
            _ => return read,
        };
        let (source, target) = match (actual, expected) {
            (ValueType::Function(.., source), ValueType::Function(.., target))
            | (ValueType::AsyncFunction(.., source), ValueType::AsyncFunction(.., target)) => {
                (source, target)
            }
            (ValueType::Function(..) | ValueType::AsyncFunction(..), _) => {
                return DestinationRead::Other;
            }
            _ => return read,
        };
        // Joined, narrowed and projected carriers have their own conversion paths.
        if self
            .unit
            .async_callable_joined_reads
            .contains_key(&value.span)
            || self
                .unit
                .flow_binding_types
                .get(&binding.span)
                .unwrap_or(&binding.value_type)
                != actual
            || self.unit.checked_invocation_at(node.span).is_some()
        {
            return DestinationRead::Other;
        }
        let mode = source.modes.written;
        let clones = if target.accepts_carrier(mode, source.requires_throwing_abi()) {
            target.clones_named_carrier()
        } else {
            CallableEffects::clones_adapter_capture(self.package, self.unit, mode, Some(actual))
        };
        if clones {
            DestinationRead::CallableClone(reuse)
        } else if source.borrowed_environment {
            DestinationRead::Other
        } else {
            read
        }
    }
}

/// Query just the selected operand. In particular, an absent operand is not
/// evidence of a borrow: observations and native adaptations have other paths.
pub(crate) fn ownership_read(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    value: &SyntaxNode,
    binding: &TypedBinding,
) -> Option<DestinationRead> {
    let mut read = None;
    owned_operands(package, unit, node, &mut |operand, destination| {
        if ungrouped_expression(operand).span == value.span {
            let transfers = ImplicitTransfers::new(package, unit);
            read = transfers.decision(value, binding, destination, |read, actual, expected| {
                transfers.explain_carrier(node, value, binding, read, actual, expected)
            });
        }
    });
    if read.is_none()
        && node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
        && let Some(mut loans) = super::argument_loans(package, unit, node, callee, arguments)
    {
        return loans.find_map(|(operand, loan)| {
            (ungrouped_expression(operand).span == value.span).then_some(())?;
            Some(match loan? {
                ReferenceAuthority::ReadOnly => DestinationRead::Borrow,
                ReferenceAuthority::Exclusive => DestinationRead::BorrowMut,
            })
        });
    }
    read
}

/// Visit a consuming receiver/callee (`None`) or a value supplied to an
/// owned destination (`Some`). A value argument can still be preserved;
/// capture planning must decide that before slot-dependent last-use analysis.
pub(in crate::semantics) fn owned_operands(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    record: &mut impl FnMut(&SyntaxNode, Option<&ValueType>),
) {
    match node.kind {
        SyntaxKind::Binding | SyntaxKind::Assignment => {
            if let Some(target) = node.assignment_target()
                && target.kind == SyntaxKind::IndexExpression
                && let [receiver, key] = target.children.as_slice()
                && ungrouped_expression(key).kind == SyntaxKind::Name
                && let Ok(Some(ValueType::Map(item, _) | ValueType::UnorderedMap(item, _))) =
                    infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
            {
                record(key, Some(item.value_type_ref()));
            }
            if let Some(target) = node.assignment_target()
                && let Some(value) = node
                    .children
                    .last()
                    .filter(|value| value.span != target.span)
                && ungrouped_expression(value).kind == SyntaxKind::Name
            {
                if let Some(binding) = unit.binding_by_span(node.span) {
                    record(value, Some(&binding.value_type));
                } else if let Some(ty) = unit.inferred_value_type(target) {
                    // An assignment through a writer replaces its pointee.
                    let destination = match &ty {
                        ValueType::MutableReference(item) => item.value_type_ref(),
                        ty => ty,
                    };
                    record(value, Some(destination));
                }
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
                record(value, Some(destination));
            }
        }
        SyntaxKind::CallExpression => call_operands(package, unit, node, record),
        _ => {}
    }
}

pub(super) fn consumes_receiver(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    ty: &ValueType,
) -> bool {
    !package.native_value_is_copyable(ty)
        && !matches!(ty, ValueType::Object(identity)
            if package.projection.item(&identity.namespace, &identity.name).is_some()
                && value_type_is_cloneable(package, unit, ty))
}

fn call_operands(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    record: &mut impl FnMut(&SyntaxNode, Option<&ValueType>),
) {
    let [callee, arguments] = call.children.as_slice() else {
        return;
    };
    let unsafe_call = crate::syntax::call_is_unsafe(call);
    if let Some((receiver, ty, member)) = super::super::diagnostics::typed_member_call(unit, callee)
        && super::super::diagnostics::member_invocation_mode_at(
            package, unit, receiver, &ty, &member,
        ) == InvocationMode::Consuming
        && ungrouped_expression(receiver).kind == SyntaxKind::Name
        && consumes_receiver(package, unit, &ty)
    {
        record(receiver, None);
    }
    let callee_place = ungrouped_expression(callee);
    if callee_place.kind == SyntaxKind::Name
        && let Some(ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects)) =
            unit.inferred_value_type(callee_place)
        && effects.modes.written == InvocationMode::Consuming
    {
        record(callee_place, None);
    }
    if !arguments.children.iter().any(|argument| {
        argument
            .children
            .last()
            .is_some_and(|value| ungrouped_expression(value).kind == SyntaxKind::Name)
    }) {
        return;
    }
    let symbol = package.resolve_name_at(unit, callee.span.start, node_text(&unit.source, callee));
    let identity = symbol.as_ref().map(|symbol| symbol.compiler_identity());
    if identity.is_some_and(|identity| {
        identity == "/core/output::print" || identity.starts_with("intrinsic:")
    }) {
        return;
    }
    if collection_operands(unit, call, callee, arguments, identity, record) {
        return;
    }
    let Some(contract) =
        super::super::calls::selected_callable_contract(package, unit, call, unsafe_call)
    else {
        if let Some(
            ValueType::Function(parameters, ..) | ValueType::AsyncFunction(parameters, ..),
        ) = unit.inferred_value_type(callee)
        {
            for (parameter, value) in super::indirect_arguments(arguments, &parameters) {
                record(value, Some(parameter.value_type_ref()));
            }
        }
        return;
    };
    let projected = super::native_invocation(package, unit, call);
    for (index, parameter, value) in unit.call_arguments(call, &contract).flatten() {
        if borrowed_text_parameter(package, unit, &contract, index)
            || super::native_loan(unit, call.span, projected, index).is_some()
        {
            continue;
        }
        if let Some(destination) = parameter.element_value_type_ref() {
            record(value, Some(destination));
        }
    }
}

fn collection_operands(
    unit: &SemanticUnit,
    call: &SyntaxNode,
    callee: &SyntaxNode,
    arguments: &SyntaxNode,
    identity: Option<&str>,
    record: &mut impl FnMut(&SyntaxNode, Option<&ValueType>),
) -> bool {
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
                            record(input, Some(&ValueType::Entry(key.clone(), value.clone())));
                        }
                        continue;
                    }
                    value.value_type_ref()
                }
                _ => return false,
            };
            record(input, Some(destination));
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
            record(input, Some(key.value_type_ref()));
        }
        let item = match (&ty, operation.as_str()) {
            (ValueType::List(item), "append" | "set")
            | (ValueType::Map(_, item) | ValueType::UnorderedMap(_, item), "set")
            | (ValueType::Set(item) | ValueType::UnorderedSet(item), "add") => Some(item),
            _ => None,
        };
        if let Some(item) = item
            && let Some(value) =
                super::super::collections::collection_mutator_value_argument(&operation, arguments)
                    .and_then(|argument| argument.children.last())
        {
            record(value, Some(item.value_type_ref()));
        }
        return true;
    }
    false
}

pub(in crate::semantics) fn copies(package: &SemanticPackage, ty: &ValueType) -> bool {
    match ty {
        ValueType::Optional(inner) => copies(package, inner),
        ValueType::Reference(_) => true,
        _ => {
            super::super::capabilities::rust_value_is_copy(ty)
                || package.native_value_is_copyable(ty)
        }
    }
}

/// An owned read of a non-Copy payload can preserve its slot only if it
/// can snapshot the entire value, including any native elements.
pub(in crate::semantics) fn slot_read_transfers(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    ty: &ValueType,
) -> bool {
    application_is_resource_owning(package, ty) || !value_type_is_cloneable(package, unit, ty)
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum DestinationRead {
    Consuming,
    LastUse,
    RequiredTransfer,
    Preserve(ReadReuse),
    CallableClone(Option<ReadReuse>),
    Slot,
    Separate,
    Copy,
    Borrow,
    BorrowMut,
    Shared,
    ThroughReference,
    SharedStorage,
    AdaptiveInteger,
    Other,
}

impl DestinationRead {
    fn transfers(self) -> bool {
        matches!(
            self,
            Self::Consuming | Self::LastUse | Self::RequiredTransfer
        )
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
    destination_read(package, unit, value, binding, actual, destination, || {
        availability_slot
    })
    .transfers()
}

fn destination_read(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    binding: &TypedBinding,
    actual: &ValueType,
    destination: &ValueType,
    availability_slot: impl FnOnce() -> bool,
) -> DestinationRead {
    match destination {
        ValueType::Reference(_) => return DestinationRead::Borrow,
        ValueType::MutableReference(_) => return DestinationRead::BorrowMut,
        ValueType::SharedReference(_) => return DestinationRead::Shared,
        _ => {}
    }
    if actual.is_reference() {
        return DestinationRead::ThroughReference;
    }
    if binding.scope.is_none() || binding.name == "this" {
        return DestinationRead::Other;
    }
    if package.binding_uses_shared_storage(unit, binding) {
        return DestinationRead::SharedStorage;
    }
    if matches!(actual, ValueType::Scalar(ScalarType::Int)) {
        return DestinationRead::AdaptiveInteger;
    }
    if copies(package, actual) {
        return DestinationRead::Copy;
    }
    let storage = unit
        .flow_binding_types
        .get(&binding.span)
        .unwrap_or(&binding.value_type);
    if actual == storage && availability_slot() {
        return if slot_read_transfers(package, unit, storage) {
            DestinationRead::RequiredTransfer
        } else {
            DestinationRead::Slot
        };
    }
    let resource = application_is_resource_owning(package, storage);
    if matches!(actual, ValueType::Object(identity)
        if !resource && object_requires_separation(package, unit, identity))
    {
        return DestinationRead::Separate;
    }
    if resource {
        return DestinationRead::RequiredTransfer;
    }
    binding_read_reuse(package, binding.span, value.span)
        .or_else(|| reusable_capture(unit, value).map(ReadReuse::Capture))
        .map_or(DestinationRead::LastUse, DestinationRead::Preserve)
}

pub(crate) fn reusable_capture_read(unit: &SemanticUnit, value: &SyntaxNode) -> bool {
    reusable_capture(unit, value).is_some()
}

fn reusable_capture(unit: &SemanticUnit, value: &SyntaxNode) -> Option<Span> {
    (value.kind == SyntaxKind::Name).then_some(())?;
    unit.functions_containing(value.span)
        .filter(|contract| contract.is_anonymous)
        .min_by_key(|contract| contract.span.end - contract.span.start)
        .filter(|contract| {
            contract.written_invocation_mode != InvocationMode::Consuming
                && contract
                    .captures
                    .iter()
                    .any(|capture| capture == node_text(&unit.source, value))
        })
        .map(|contract| contract.span)
}

/// The lowering branch for a preserved name after special carriers, slots,
/// conversions, resource transfers and object separation have been handled.
pub(crate) fn clone_preserved_name(
    destination: &ValueType,
    preserve: impl FnOnce() -> bool,
) -> bool {
    matches!(
        destination,
        ValueType::Scalar(ScalarType::String | ScalarType::Bytes)
            | ValueType::List(_)
            | ValueType::Map(_, _)
            | ValueType::StringList
            | ValueType::TextRangeList
            | ValueType::Set(_)
            | ValueType::Tuple(_, _)
            | ValueType::Range
            | ValueType::Entry(_, _)
            | ValueType::UnorderedMap(_, _)
            | ValueType::UnorderedSet(_)
            | ValueType::Object(_)
    ) && preserve()
}

pub(crate) fn clones_shared_handle(
    package: &SemanticPackage,
    expected: &ElementType,
    actual: &ValueType,
) -> bool {
    matches!(actual, ValueType::SharedReference(actual)
        if super::super::reference_target_types_equal(
            package, expected.value_type_ref(), actual.value_type_ref()))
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
