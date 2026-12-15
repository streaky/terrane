//! Authored helper calls transfer loans through their result and writer inputs.
#[path = "helper_loans/async_storage.rs"]
mod async_storage;
#[path = "helper_loans/interface_slots.rs"]
mod interface_slots;
pub(in crate::semantics) use async_storage::record_async_callable_storage;

use super::{aggregate_loans, liveness::Flow};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Index;

use crate::{
    Span,
    invocation::InvocationMode,
    semantics::{
        calls::resolve_call_parameter,
        diagnostics::unary_operator_text,
        expressions::{call_base_designator, infer_value_type},
        generics::select_unit_callable_contract,
        member_inference::infer_member_call_type,
        model::{
            CallableParameterType, DescriptorContract, FunctionContract, ObjectIdentity,
            ObjectKind, ParameterContract, SemanticPackage, SemanticUnit, ValueType,
        },
        namespaces::{
            function_contract_for_call_with_safety, instance_call_identity,
            method_contract_with_safety,
        },
        objects::{effective_object_fields, effective_object_methods},
        scopes::find_binding_initializer,
    },
    syntax::{SyntaxKind, SyntaxNode, call_is_unsafe},
};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum HelperLoanInput {
    Parameter(usize),
    ReceiverContents,
    ReceiverPlace,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum HelperLoanWriter {
    Parameter(usize),
    Receiver,
}

impl HelperLoanWriter {
    pub(super) fn previous_contents(self) -> HelperLoanInput {
        match self {
            Self::Parameter(index) => HelperLoanInput::Parameter(index),
            Self::Receiver => HelperLoanInput::ReceiverContents,
        }
    }
}

#[derive(Debug, Default, Eq, PartialEq)]
pub(crate) struct HelperLoans {
    pub(crate) result: BTreeSet<HelperLoanInput>,
    // Which input contents each writer may contain after completion. The
    // writer's own input tracks old contents, not the lifetime of its storage:
    // a caller's mutable reborrow retains that lifetime even after replacement.
    pub(super) writes: BTreeMap<HelperLoanWriter, BTreeSet<HelperLoanInput>>,
    // Include intermediate stores as well: their lifetimes must typecheck even
    // when a later replacement removes them from the caller-visible effect.
    pub(super) stored: BTreeMap<HelperLoanWriter, BTreeSet<HelperLoanInput>>,
}

impl HelperLoans {
    pub(crate) fn parameter_stores(
        &self,
    ) -> impl Iterator<Item = (usize, &BTreeSet<HelperLoanInput>)> {
        self.stored
            .iter()
            .filter_map(|(&destination, sources)| match destination {
                HelperLoanWriter::Parameter(index) => Some((index, sources)),
                HelperLoanWriter::Receiver => None,
            })
    }

    pub(crate) fn receiver_stores(&self) -> Option<&BTreeSet<HelperLoanInput>> {
        self.stored.get(&HelperLoanWriter::Receiver)
    }
}

#[derive(Debug, Default)]
pub(crate) struct HelperLoanSummaries {
    bodies: BTreeMap<Span, HelperLoans>,
    async_closures: BTreeMap<Span, usize>,
    slots: BTreeMap<(ObjectIdentity, Span), HelperLoans>,
    pub(super) has_async_execution_loans: bool,
}

impl Index<&Span> for HelperLoanSummaries {
    type Output = HelperLoans;

    fn index(&self, function: &Span) -> &Self::Output {
        &self.bodies[function]
    }
}

impl HelperLoanSummaries {
    fn dispatch(&self, receiver: &ObjectIdentity, function: Span) -> Option<&HelperLoans> {
        self.slots
            .get(&(receiver.base(), function))
            .or_else(|| self.bodies.get(&function))
    }
}

impl SemanticPackage {
    pub(in crate::semantics) fn aggregate_helper_loans(&self) -> &HelperLoanSummaries {
        self.aggregate_helper_loans
            .get_or_init(|| summarize(self).into())
    }

    pub(crate) fn aggregate_helper_loan_summary(&self, function: Span) -> Option<&HelperLoans> {
        self.aggregate_helper_loans().bodies.get(&function)
    }

    /// A read may last through an immediate await, but not beyond completion.
    /// The caller checks that the execution itself is bounded.
    pub(in crate::semantics) fn observes_reference_argument(
        &self,
        unit: &SemanticUnit,
        callee: &SyntaxNode,
        contract: &FunctionContract,
        index: usize,
    ) -> bool {
        self.observes_inputs(unit, callee, contract, &[HelperLoanInput::Parameter(index)])
    }

    pub(in crate::semantics) fn observes_reference_receiver(
        &self,
        unit: &SemanticUnit,
        callee: &SyntaxNode,
        contract: &FunctionContract,
    ) -> bool {
        !contract.is_async
            && self.observes_inputs(
                unit,
                callee,
                contract,
                &[
                    HelperLoanInput::ReceiverPlace,
                    HelperLoanInput::ReceiverContents,
                ],
            )
    }

    fn observes_inputs(
        &self,
        unit: &SemanticUnit,
        callee: &SyntaxNode,
        contract: &FunctionContract,
        inputs: &[HelperLoanInput],
    ) -> bool {
        if contract.return_type.as_ref().is_some_and(|ty| {
            super::field_has_native_loan(self, ty)
                || (ty.is_ordinary_reference()
                    && unit
                        .reference_return_lenders
                        .get(&(contract.span.file, contract.span.start, contract.span.end))
                        .is_none_or(|&lender| inputs.contains(&HelperLoanInput::Parameter(lender))))
        }) {
            return false;
        }
        let receiver = call_base_designator(callee)
            .filter(|head| head.kind == SyntaxKind::MemberExpression && !contract.is_static)
            .and_then(|head| head.children.first());
        let Some(summary) = direct_summary(unit, self.aggregate_helper_loans(), contract, receiver)
        else {
            return !has_result_loans(self, contract)
                && !contract
                    .parameters
                    .iter()
                    .filter_map(writer_item)
                    .any(|ty| aggregate_loans::may_contain_loan(self, ty, true));
        };
        inputs.iter().all(|input| {
            !summary.result.contains(input)
                && !summary.stored.values().any(|stored| stored.contains(input))
        })
    }

    /// An erased callable has no body summary. Its signature must rule out
    /// both a borrowed result and any output slot able to retain the loan.
    pub(in crate::semantics) fn callable_observes_argument(
        &self,
        parameters: &[CallableParameterType],
        result: &ValueType,
    ) -> bool {
        let may_retain = |ty| {
            aggregate_loans::may_contain_loan(self, ty, true)
                || super::field_has_native_loan(self, ty)
        };
        !may_retain(result)
            && !parameters.iter().any(|parameter| {
                matches!(parameter.value_type_ref(),
                ValueType::MutableReference(item) | ValueType::SharedReference(item)
                    if may_retain(item.value_type_ref()))
            })
    }

    pub(crate) fn aggregate_dispatch_loan_summary(
        &self,
        receiver: &ObjectIdentity,
        function: Span,
    ) -> Option<&HelperLoans> {
        self.aggregate_helper_loans().dispatch(receiver, function)
    }
}

pub(in crate::semantics) fn record_async_result_lenders(package: &mut SemanticPackage) -> bool {
    let mut lenders = BTreeMap::new();
    let mut writer_lenders = BTreeMap::new();
    for unit in &package.units {
        for contract in unit.local_functions().filter(|contract| {
            contract.is_async
                && (contract.owner.is_none() || contract.is_static)
                && (contract.return_type.as_ref().is_some_and(|result| {
                    has_explicit_loans(result, &|identity| {
                        class_has_concrete_field_loans(package, identity)
                    })
                }) || contract
                    .parameters
                    .iter()
                    .filter_map(writer_item)
                    .any(|item| aggregate_loans::may_contain_loan(package, item, true)))
        }) {
            if let Some(summary) = package.aggregate_helper_loan_summary(contract.span) {
                let stores: Vec<_> = summary
                    .parameter_stores()
                    .flat_map(|(writer, sources)| {
                        sources.iter().filter_map(move |source| match *source {
                            HelperLoanInput::Parameter(input) if writer != input => {
                                Some((writer, input))
                            }
                            _ => None,
                        })
                    })
                    .collect();
                if !stores.is_empty() {
                    writer_lenders.insert(contract.span, stores);
                }
                if !contract.return_type.as_ref().is_some_and(|result| {
                    has_explicit_loans(result, &|identity| {
                        class_has_concrete_field_loans(package, identity)
                    })
                }) {
                    continue;
                }
                let mut indices: Vec<_> = summary
                    .result
                    .iter()
                    .filter_map(|input| match input {
                        HelperLoanInput::Parameter(index) => Some(*index),
                        _ => None,
                    })
                    .collect();
                if let Some(&index) = unit.reference_return_lenders.get(&(
                    contract.span.file,
                    contract.span.start,
                    contract.span.end,
                )) && !indices.contains(&index)
                {
                    indices.push(index);
                    indices.sort_unstable();
                }
                lenders.insert(contract.span, indices);
            }
        }
    }
    if lenders.is_empty() && writer_lenders.is_empty() {
        return false;
    }
    for unit in &mut package.units {
        for contract in unit
            .functions
            .iter_mut()
            .chain(unit.function_aliases.values_mut())
            .chain(unit.function_contracts_by_span.values_mut())
            .chain(
                unit.checked_calls
                    .get_mut()
                    .into_iter()
                    .flat_map(super::super::calls::CheckedCalls::closed_mut),
            )
        {
            if let Some(indices) = lenders.get(&contract.span) {
                contract.async_result_lenders = Some(indices.clone());
            }
            if let Some(stores) = writer_lenders.get(&contract.span) {
                contract.async_writer_lenders.clone_from(stores);
            }
        }
    }
    true
}

fn class_declaration(object: &DescriptorContract) -> bool {
    object.kind == ObjectKind::Class
        && object.identity.type_arguments.is_empty()
        && object.identity.application.is_none()
}

fn any_instance_field<'a>(
    package: &'a SemanticPackage,
    object: &'a DescriptorContract,
    mut predicate: impl FnMut(&'a crate::semantics::ObjectField) -> bool,
) -> bool {
    let mut matches =
        |field: &'a crate::semantics::ObjectField| !field.is_static && predicate(field);
    if object.base.is_none() && object.traits.is_empty() {
        object.fields.iter().any(matches)
    } else {
        // Keep the same precedence as the layout: an overridden declaration
        // does not contribute storage, even through a nested `uses` chain.
        effective_object_fields(package, object)
            .into_iter()
            .any(|field| matches(field.field))
    }
}

fn concrete_field_loan_classes(package: &SemanticPackage) -> BTreeSet<Span> {
    let declarations = || {
        package
            .units
            .iter()
            .flat_map(|unit| {
                unit.descriptors
                    .iter()
                    .filter(move |object| object.span.file == unit.source.id())
            })
            .filter(|object| class_declaration(object))
    };
    let mut containers = BTreeMap::<_, Vec<_>>::new();
    let mut pending = Vec::new();
    for object in declarations() {
        let owner = object.identity.nominal_key();
        if let Some(base) = &object.base {
            // Inheritance can require a common lifetime independently of
            // whether the child is present in the base dispatch carrier.
            containers
                .entry(base.nominal_key())
                .or_default()
                .push(owner);
        }
        // Once this owner is a seed, no other field can affect its membership.
        if any_instance_field(package, object, |field| {
            walk_explicit_loans(&field.value_type, &mut |nested| {
                containers
                    .entry(nested.nominal_key())
                    .or_default()
                    .push(owner);
                false
            })
        }) {
            pending.push(owner);
        }
    }
    for (base, child) in package.class_dispatch_edges() {
        containers
            .entry(child.identity.nominal_key())
            .or_default()
            .push(base.nominal_key());
    }
    // Propagate from actual loans to their enclosing declarations. Recursion
    // through collections is legal: a cycle needs a binder only if it can
    // reach a concrete loan, and every marked declaration is processed once.
    let mut marked = BTreeSet::new();
    while let Some(class) = pending.pop() {
        if marked.insert(class)
            && let Some(parents) = containers.remove(&class)
        {
            pending.extend(parents);
        }
    }
    declarations()
        .filter(|object| marked.contains(&object.identity.nominal_key()))
        .map(|object| object.span)
        .collect()
}

/// A field's concrete references name a lifetime on the physical class
/// carrier. References introduced by substituting a source type parameter
/// instead travel in the corresponding Rust type argument.
pub(crate) fn class_has_concrete_field_loans(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
) -> bool {
    let contains = |classes: &BTreeSet<Span>| {
        package
            .find_nominal_descriptor(identity, |object| {
                class_declaration(object) && classes.contains(&object.span)
            })
            .is_some()
    };
    let Some(index) = &package.descriptor_index else {
        // Partial declaration inventories have no index to cache against.
        return contains(&concrete_field_loan_classes(package));
    };
    contains(
        index
            .concrete_field_loan_classes
            .get_or_init(|| concrete_field_loan_classes(package).into()),
    )
}

/// Type positions for source loans supported by the Rust signature renderer.
pub(crate) fn has_explicit_loans(
    ty: &ValueType,
    mut nominal_loans: &impl Fn(&ObjectIdentity) -> bool,
) -> bool {
    walk_explicit_loans(ty, &mut nominal_loans)
}

pub(crate) fn has_invariant_loans(package: &SemanticPackage, ty: &ValueType) -> bool {
    walk_loan_positions(ty, &mut |ty| {
        matches!(ty, ValueType::SharedReference(item) | ValueType::MutableReference(item)
        if has_explicit_loans(item.value_type_ref(), &|identity| {
            class_has_concrete_field_loans(package, identity)
        }))
    })
}

/// A retained shared cell preserves the lifetime of its payload. Reading a
/// reference out of that cell into ordinary storage does not retain the cell.
pub(crate) fn retains_shared_loan(
    package: &SemanticPackage,
    source: &ValueType,
    destination: Option<&ValueType>,
) -> bool {
    let mut retained = false;
    super::super::capabilities::walk_value_type(source, &mut |ty| {
        if !retained
            && let ValueType::SharedReference(item) = ty
            && has_explicit_loans(item.value_type_ref(), &|id| {
                class_has_concrete_field_loans(package, id)
            })
        {
            // Concrete receiver storage carries its field lifetime on Self.
            if let Some(target) = destination {
                super::super::capabilities::walk_value_type(target, &mut |part| {
                    retained |= part == ty;
                });
            } else {
                retained = true;
            }
        }
    });
    retained
}

fn walk_explicit_loans<'a>(
    ty: &'a ValueType,
    nominal_loans: &mut impl FnMut(&'a ObjectIdentity) -> bool,
) -> bool {
    walk_loan_positions(ty, &mut |part| match part {
        ValueType::Reference(_) | ValueType::MutableReference(_) => true,
        ValueType::Object(identity) => nominal_loans(identity),
        _ => false,
    })
}

fn walk_loan_positions<'a>(
    ty: &'a ValueType,
    visit: &mut impl FnMut(&'a ValueType) -> bool,
) -> bool {
    visit(ty)
        || match ty {
            ValueType::Optional(inner) => walk_loan_positions(inner, visit),
            ValueType::List(item)
            | ValueType::Tuple(item, _)
            | ValueType::Set(item)
            | ValueType::UnorderedSet(item)
            | ValueType::Reference(item)
            | ValueType::MutableReference(item)
            | ValueType::SharedReference(item) => walk_loan_positions(item.value_type_ref(), visit),
            ValueType::Map(key, value)
            | ValueType::Entry(key, value)
            | ValueType::UnorderedMap(key, value) => {
                walk_loan_positions(key.value_type_ref(), visit)
                    || walk_loan_positions(value.value_type_ref(), visit)
            }
            ValueType::Object(identity) => {
                identity
                    .type_arguments
                    .iter()
                    .any(|argument| walk_loan_positions(argument, visit))
                    || identity
                        .application
                        .as_deref()
                        .is_some_and(|argument| walk_loan_positions(argument, visit))
            }
            _ => false,
        }
}

type NominalKey<'a> = (&'a str, &'a str, bool);

struct ClassSlots<'a> {
    loan_fields: BTreeSet<NominalKey<'a>>,
}

impl<'a> ClassSlots<'a> {
    fn new(package: &'a SemanticPackage) -> Self {
        let mut index = Self {
            loan_fields: BTreeSet::new(),
        };
        for unit in &package.units {
            for object in unit.descriptors.iter().filter(|object| {
                object.span.file == unit.source.id()
                    && (class_declaration(object) || object.kind == ObjectKind::Trait)
            }) {
                if (object.kind == ObjectKind::Class
                    && class_has_concrete_field_loans(package, &object.identity))
                    || any_instance_field(package, object, |field| {
                        aggregate_loans::may_contain_loan(package, &field.value_type, true)
                    })
                {
                    index.loan_fields.insert(object.identity.nominal_key());
                }
            }
        }
        index
    }

    fn collect(
        &self,
        package: &SemanticPackage,
        contracts: &BTreeMap<Span, &FunctionContract>,
    ) -> Vec<(ObjectIdentity, Span, Vec<Span>)> {
        let mut slots = Vec::new();
        let candidates = contracts
            .values()
            .filter(|method| {
                method.owner_identity.is_some()
                    && !method.is_static
                    && !matches!(method.name.as_str(), "construct" | "destruct")
                    && summarizable_contract(package, method, self)
            })
            .map(|method| (method.name.as_str(), method.is_unsafe))
            .collect::<BTreeSet<_>>();
        if candidates.is_empty() {
            return slots;
        }
        for unit in &package.units {
            for class in unit.descriptors.iter().filter(|object| {
                object.span.file == unit.source.id()
                    && class_declaration(object)
                    && package.class_has_dispatch_variants(&object.identity)
            }) {
                let mut descendants = None;
                for contract in effective_object_methods(unit, class)
                    .into_iter()
                    .filter(|method| {
                        !method.is_static
                            && candidates.contains(&(method.name.as_str(), method.is_unsafe))
                    })
                {
                    let descendants = descendants
                        .get_or_insert_with(|| package.class_dispatch_descendants(&class.identity));
                    // A no-op base can have exact shared authority even though
                    // an override uses its written mutable receiver to store loans.
                    let mut implementations = BTreeSet::from([contract.span]);
                    let mut relevant = summarizable_contract(package, contract, self);
                    for child in descendants.iter() {
                        if let Some(method) = method_contract_with_safety(
                            package,
                            &child.identity,
                            &contract.name,
                            false,
                            contract.is_unsafe,
                        ) && implementations.insert(method.span)
                        {
                            relevant |= summarizable_contract(package, method, self);
                        }
                    }
                    if relevant && implementations.len() > 1 {
                        slots.push((
                            class.identity.clone(),
                            contract.span,
                            implementations.into_iter().collect(),
                        ));
                    }
                }
            }
        }
        slots
    }
}

pub(super) fn writer_item(parameter: &ParameterContract) -> Option<&ValueType> {
    match parameter.value_type.as_ref()? {
        ValueType::MutableReference(item) | ValueType::SharedReference(item) => {
            Some(item.value_type_ref())
        }
        _ => None,
    }
}

fn has_receiver_writer(contract: &FunctionContract, classes: &ClassSlots<'_>) -> bool {
    !contract.is_static
        && contract.exact_invocation_mode == InvocationMode::Mutable
        && contract
            .owner_identity
            .as_ref()
            .is_some_and(|owner| classes.loan_fields.contains(&owner.nominal_key()))
}

fn has_result_loans(package: &SemanticPackage, contract: &FunctionContract) -> bool {
    contract
        .return_type
        .as_ref()
        .is_some_and(|ty| aggregate_loans::may_contain_loan(package, ty, true))
}

fn has_execution_loan_inputs(package: &SemanticPackage, contract: &FunctionContract) -> bool {
    contract.is_async
        && ((contract.owner.is_some() && !contract.is_static)
            || contract.parameters.iter().any(|parameter| {
                parameter
                    .value_type
                    .as_ref()
                    .is_some_and(|ty| aggregate_loans::may_contain_loan(package, ty, true))
            }))
}

fn writer_destinations<'a>(
    package: &'a SemanticPackage,
    contract: &'a FunctionContract,
    classes: &ClassSlots<'_>,
) -> impl Iterator<Item = HelperLoanWriter> + 'a {
    let receiver = has_receiver_writer(contract, classes).then_some(HelperLoanWriter::Receiver);
    contract
        .parameters
        .iter()
        .enumerate()
        .filter_map(move |(index, parameter)| {
            writer_item(parameter)
                .filter(|ty| aggregate_loans::may_contain_loan(package, ty, true))
                .map(|_| HelperLoanWriter::Parameter(index))
        })
        .chain(receiver)
}

fn summarizable_contract(
    package: &SemanticPackage,
    contract: &FunctionContract,
    classes: &ClassSlots<'_>,
) -> bool {
    has_result_loans(package, contract)
        || writer_destinations(package, contract, classes)
            .next()
            .is_some()
}

// When an implementation is opaque, never let its absence prove that a
// slot discarded old contents or did not retain a possible lender.
fn opaque_summary(
    package: &SemanticPackage,
    contract: &FunctionContract,
    classes: &ClassSlots<'_>,
) -> HelperLoans {
    let mut inputs: BTreeSet<_> = contract
        .parameters
        .iter()
        .enumerate()
        .filter_map(|(index, parameter)| {
            parameter
                .value_type
                .as_ref()
                .is_some_and(|ty| aggregate_loans::may_contain_loan(package, ty, true))
                .then_some(HelperLoanInput::Parameter(index))
        })
        .collect();
    if contract.owner.is_some() && !contract.is_static {
        inputs.insert(HelperLoanInput::ReceiverContents);
        if contract.written_invocation_mode != InvocationMode::Consuming {
            inputs.insert(HelperLoanInput::ReceiverPlace);
        }
    }
    let mut summary = HelperLoans::default();
    if has_result_loans(package, contract) {
        summary.result.clone_from(&inputs);
    }
    for writer in writer_destinations(package, contract, classes) {
        let mut sources = inputs.clone();
        sources.remove(&writer.previous_contents());
        if writer == HelperLoanWriter::Receiver {
            sources.remove(&HelperLoanInput::ReceiverPlace);
        }
        summary.stored.insert(writer, sources.clone());
        sources.insert(writer.previous_contents());
        summary.writes.insert(writer, sources);
    }
    summary
}

fn join_slot<'a>(implementations: &(impl Iterator<Item = &'a HelperLoans> + Clone)) -> HelperLoans {
    let mut joined = HelperLoans::default();
    for summary in implementations.clone() {
        joined.result.extend(summary.result.iter().copied());
        for (&writer, sources) in &summary.writes {
            joined.writes.entry(writer).or_default().extend(sources);
        }
        for (&writer, sources) in &summary.stored {
            joined.stored.entry(writer).or_default().extend(sources);
        }
    }
    for (&writer, sources) in &mut joined.writes {
        if implementations
            .clone()
            .any(|summary| !summary.writes.contains_key(&writer))
        {
            sources.insert(writer.previous_contents());
        }
    }
    joined
}

fn candidates<'a>(
    unit: &'a SemanticUnit,
    node: &'a SyntaxNode,
    contracts: &BTreeMap<Span, &'a FunctionContract>,
    output: &mut Vec<(&'a SemanticUnit, &'a SyntaxNode, &'a FunctionContract)>,
) {
    if matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    ) && let Some(&contract) = contracts.get(&node.span)
        && let Some(body) = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        && !opaque_body(body)
    {
        output.push((unit, node, contract));
    }
    for child in &node.children {
        candidates(unit, child, contracts, output);
    }
}

fn opaque_body(node: &SyntaxNode) -> bool {
    match node.kind {
        SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock => true,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction => false,
        _ => node.children.iter().any(opaque_body),
    }
}

fn local_contracts(package: &SemanticPackage) -> BTreeMap<Span, &FunctionContract> {
    package
        .units
        .iter()
        .flat_map(|unit| {
            unit.functions
                .iter()
                .filter(move |contract| contract.span.file == unit.source.id())
                .map(|contract| (contract.span, contract))
        })
        .collect()
}

fn needs_loan_summary(
    package: &SemanticPackage,
    contract: &FunctionContract,
    classes: &ClassSlots<'_>,
) -> bool {
    if contract.owner.is_some() && !contract.is_static && contract.name == "destruct" {
        return false;
    }
    has_execution_loan_inputs(package, contract)
        || if contract.captures.is_empty() {
            summarizable_contract(package, contract, classes)
        } else {
            contract.is_async && has_result_loans(package, contract)
        }
}

fn summarize(package: &SemanticPackage) -> HelperLoanSummaries {
    let classes = ClassSlots::new(package);
    let contracts_by_span = local_contracts(package);
    let mut functions = Vec::new();
    let mut summaries = HelperLoanSummaries::default();
    for unit in &package.units {
        if unit.bundled {
            continue;
        }
        let contracts: BTreeMap<_, _> = unit
            .functions
            .iter()
            .enumerate()
            .filter(|(_, contract)| {
                if contract.span.file != unit.source.id() {
                    return false;
                }
                summaries.has_async_execution_loans |= has_execution_loan_inputs(package, contract);
                needs_loan_summary(package, contract, &classes)
            })
            .map(|(index, contract)| {
                if contract.is_anonymous && contract.is_async {
                    summaries.async_closures.insert(contract.span, index);
                }
                (contract.span, contract)
            })
            .collect();
        if !contracts.is_empty() {
            candidates(unit, &unit.tree.root, &contracts, &mut functions);
        }
    }
    for (_, _, contract) in &functions {
        summaries.bodies.insert(
            contract.span,
            HelperLoans {
                writes: writer_destinations(package, contract, &classes)
                    .map(|writer| (writer, BTreeSet::new()))
                    .collect(),
                ..HelperLoans::default()
            },
        );
    }
    // Execution-only loans depend on the signature, not on a body summary.
    functions.retain(|&(_, _, contract)| summarizable_contract(package, contract, &classes));
    let mut slots = BTreeMap::<_, BTreeSet<_>>::new();
    for (receiver, method, implementations) in classes
        .collect(package, &contracts_by_span)
        .into_iter()
        .chain(interface_slots::collect(package))
    {
        slots
            .entry((receiver.base(), method))
            .or_default()
            .extend(implementations);
    }
    summaries.slots.extend(
        slots
            .keys()
            .map(|key| (key.clone(), HelperLoans::default())),
    );
    let mut opaque = BTreeMap::new();
    for ((_, method), implementations) in &slots {
        for &implementation in implementations {
            if !summaries.bodies.contains_key(&implementation) {
                opaque.entry(implementation).or_insert_with(|| {
                    let contract = contracts_by_span
                        .get(&implementation)
                        .unwrap_or(&contracts_by_span[method]);
                    opaque_summary(package, contract, &classes)
                });
            }
        }
    }
    // The finite may sets start at bottom, including the old-value marker.
    // This lets recursive calls acquire exactly the lenders of returning paths.
    loop {
        let mut changed = false;
        for (key, implementations) in &slots {
            let joined = join_slot(
                &implementations
                    .iter()
                    .map(|span| summaries.bodies.get(span).unwrap_or_else(|| &opaque[span])),
            );
            let slot = summaries.slots.get_mut(key).expect("indexed dispatch slot");
            if *slot != joined {
                *slot = joined;
                changed = true;
            }
        }
        for &(unit, node, contract) in &functions {
            let summary = Flow::summarize_helper(package, unit, node, contract, &summaries);
            if summary != summaries.bodies[&contract.span] {
                summaries.bodies.insert(contract.span, summary);
                changed = true;
            }
        }
        if !changed {
            return summaries;
        }
    }
}

pub(super) struct HelperCall<'a> {
    pub(super) writes: Vec<HelperWrites<'a>>,
    pub(super) is_async: bool,
    pub(super) receiver: Option<&'a SyntaxNode>,
    pub(super) arguments: Vec<HelperArgument<'a>>,
}

pub(super) struct HelperWrites<'a> {
    pub(super) summary: &'a HelperLoans,
    pub(super) arguments: Vec<HelperArgument<'a>>,
}

#[derive(Clone)]
pub(super) struct HelperArgument<'a> {
    pub(super) input: HelperLoanInput,
    pub(super) value: &'a SyntaxNode,
    // A by-value parameter may retain loans in its contents without lending
    // the caller's argument slot.
    pub(super) reference_parameter: bool,
    pub(super) snapshot_contents: bool,
    pub(super) lends_result: bool,
}

// The initializer alone cannot identify a callable after reassignment. Follow
// every reaching producer, including aliases that took an earlier snapshot.
fn async_value_origins<'a>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    value: &SyntaxNode,
    summaries: &HelperLoanSummaries,
) -> (BTreeMap<Span, &'a FunctionContract>, bool) {
    let mut pending = vec![value];
    let mut visited = BTreeSet::new();
    let mut origins = BTreeMap::new();
    let mut complete = true;
    while let Some(value) = pending.pop() {
        let Some(value) = call_base_designator(value) else {
            complete = false;
            continue;
        };
        if !visited.insert(value.span) {
            continue;
        }
        if value.kind == SyntaxKind::UnaryExpression
            && unary_operator_text(unit, value).as_deref() == Some("move")
        {
            pending.extend(value.children.last());
            continue;
        }
        if value.kind == SyntaxKind::Name && super::binding_identity_at(unit, value).is_some() {
            let Some(reaching) = unit
                .flow_read_bindings
                .get(&(value.span.file, value.span.start, value.span.end))
                .filter(|reaching| !reaching.is_empty())
            else {
                complete = false;
                continue;
            };
            for &producer in reaching {
                if let Some(initializer) = find_binding_initializer(&unit.tree.root, producer) {
                    pending.push(initializer);
                } else {
                    complete = false;
                }
            }
            continue;
        }
        let contract = match value.kind {
            SyntaxKind::AnonymousFunction => summaries
                .async_closures
                .get(&value.span)
                .and_then(|&index| unit.functions.get(index)),
            SyntaxKind::Name | SyntaxKind::StaticMemberExpression => {
                function_contract_for_call_with_safety(package, unit, value, false)
            }
            _ => None,
        };
        if let Some(contract) = contract
            .filter(|contract| contract.is_async && summaries.bodies.contains_key(&contract.span))
        {
            origins.insert(contract.span, contract);
        } else {
            complete = false;
        }
    }
    (origins, complete)
}

fn direct_callee<'a, 'n>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    callee: &'n SyntaxNode,
) -> Option<(&'a FunctionContract, Option<&'n SyntaxNode>)> {
    let designator = call_base_designator(callee)?;
    if indirect_designator(unit, designator) {
        return None;
    }
    let contract =
        function_contract_for_call_with_safety(package, unit, designator, call_is_unsafe(callee))?;
    let receiver = (designator.kind == SyntaxKind::MemberExpression && !contract.is_static)
        .then(|| designator.children.first())
        .flatten();
    Some((contract, receiver))
}

fn direct_summary<'a>(
    unit: &SemanticUnit,
    summaries: &'a HelperLoanSummaries,
    contract: &FunctionContract,
    receiver: Option<&SyntaxNode>,
) -> Option<&'a HelperLoans> {
    if let Some(receiver) =
        receiver.filter(|_| contract.owner_identity.is_some() && !summaries.slots.is_empty())
    {
        let identity = instance_call_identity(unit, receiver);
        summaries.dispatch(
            identity.as_ref().or(contract.owner_identity.as_ref())?,
            contract.span,
        )
    } else {
        summaries.bodies.get(&contract.span)
    }
}

pub(super) fn lookup<'a, 's, 'n>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    callee: &'n SyntaxNode,
    summaries: &'s HelperLoanSummaries,
) -> Option<(
    &'a FunctionContract,
    &'s HelperLoans,
    Option<&'n SyntaxNode>,
)> {
    if summaries.bodies.is_empty() && summaries.slots.is_empty() {
        return None;
    }
    let (contract, receiver) = direct_callee(package, unit, callee)?;
    let summary = direct_summary(unit, summaries, contract, receiver)?;
    Some((contract, summary, receiver))
}

fn indirect_designator(unit: &SemanticUnit, value: &SyntaxNode) -> bool {
    matches!(
        value.kind,
        SyntaxKind::AnonymousFunction | SyntaxKind::IndexExpression
    ) || (value.kind == SyntaxKind::Name && super::binding_identity_at(unit, value).is_some())
        || (value.kind == SyntaxKind::UnaryExpression
            && unary_operator_text(unit, value).as_deref() == Some("move"))
}

pub(super) fn resolve<'a>(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &'a SyntaxNode,
    summaries: &'a HelperLoanSummaries,
    symbolic: bool,
) -> Option<HelperCall<'a>> {
    let [callee, _] = call.children.as_slice() else {
        return None;
    };
    if let Some((contract, receiver)) = direct_callee(package, unit, callee) {
        let summary = direct_summary(unit, summaries, contract, receiver);
        let execution = contract.is_async && !symbolic;
        if summary.is_none()
            && (!execution
                || !has_execution_loan_inputs(package, contract)
                || crate::semantics::bindings::projected_function_for_call(
                    package,
                    unit,
                    callee,
                    call_is_unsafe(call),
                )
                .is_some())
        {
            return None;
        }
        // Construction retains the inputs of a coroutine independently of
        // whether its body admits a result or writer summary.
        let empty = HelperLoans::default();
        let arguments = if execution
            || summary
                .is_some_and(|summary| !summary.result.is_empty() || !summary.stored.is_empty())
        {
            resolve_arguments(
                package,
                unit,
                call,
                (contract, summary.unwrap_or(&empty), receiver),
                symbolic,
            )?
        } else {
            Vec::new()
        };
        return Some(HelperCall {
            writes: summary
                .filter(|summary| !summary.stored.is_empty())
                .map(|summary| HelperWrites {
                    summary,
                    arguments: arguments.clone(),
                })
                .into_iter()
                .collect(),
            is_async: contract.is_async,
            receiver,
            arguments,
        });
    }
    resolve_indirect(package, unit, call, summaries, symbolic)
}

fn resolve_indirect<'a>(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &'a SyntaxNode,
    summaries: &'a HelperLoanSummaries,
    symbolic: bool,
) -> Option<HelperCall<'a>> {
    let [callee, written_arguments] = call.children.as_slice() else {
        return None;
    };
    let designator = call_base_designator(callee)?;
    // Direct methods have already been resolved. A remaining member may be
    // callable storage; use the field's invocation contract just like an index.
    if !matches!(
        designator.kind,
        SyntaxKind::MemberExpression | SyntaxKind::StaticMemberExpression
    ) && !indirect_designator(unit, designator)
    {
        return None;
    }
    let ValueType::AsyncFunction(parameters, result, _, effects) =
        infer_value_type(unit, callee, &unit.typed_bindings).ok()??
    else {
        return None;
    };
    if !parameters.iter().any(|parameter| {
        aggregate_loans::may_contain_loan(package, parameter.value_type_ref(), true)
    }) {
        return None;
    }
    // Reaching named bodies also describe writes. An erased producer such as
    // a field or an extracted element instead carries its invocation layout.
    let (origins, complete) = async_value_origins(package, unit, callee, summaries);
    let mut writes = Vec::new();
    let mut actuals = BTreeMap::new();
    let mut record = |argument: HelperArgument<'a>| {
        actuals
            .entry((
                argument.value.span,
                argument.input,
                argument.reference_parameter,
                argument.snapshot_contents,
            ))
            .and_modify(|prior: &mut HelperArgument<'_>| {
                prior.lends_result |= argument.lends_result;
            })
            .or_insert(argument);
    };
    for contract in origins.into_values() {
        let summary = &summaries.bodies[&contract.span];
        let arguments =
            resolve_arguments(package, unit, call, (contract, summary, None), symbolic)?;
        if !summary.stored.is_empty() {
            writes.push(HelperWrites {
                summary,
                arguments: arguments.clone(),
            });
        }
        for argument in arguments {
            record(argument);
        }
    }
    if !symbolic || !complete || effects.async_result_lenders.is_some() {
        let lenders =
            effects.invocation_result_lenders(&parameters, result.value_type_ref(), |ty| {
                has_explicit_loans(ty, &|identity| {
                    class_has_concrete_field_loans(package, identity)
                })
            });
        let variadic = parameters
            .last()
            .is_some_and(super::super::model::CallableParameterType::is_variadic);
        for (slot, argument) in written_arguments.children.iter().enumerate() {
            let index = if variadic {
                slot.min(parameters.len() - 1)
            } else {
                slot
            };
            let ty = parameters.get(index)?.value_type_ref();
            if !aggregate_loans::may_contain_loan(package, ty, symbolic) {
                continue;
            }
            let value = argument.children.last().unwrap_or(argument);
            let reference_parameter =
                matches!(ty, ValueType::Reference(_) | ValueType::MutableReference(_));
            let snapshot_contents = !reference_parameter
                && matches!(
                    infer_value_type(unit, value, &unit.typed_bindings),
                    Ok(Some(ValueType::Reference(item) | ValueType::MutableReference(item) | ValueType::SharedReference(item)))
                        if item.value_type_ref() == ty
                );
            record(HelperArgument {
                input: HelperLoanInput::Parameter(index),
                value,
                reference_parameter,
                snapshot_contents,
                lends_result: lenders.contains(&index),
            });
        }
    }
    Some(HelperCall {
        writes,
        is_async: true,
        receiver: None,
        arguments: actuals.into_values().collect(),
    })
}

fn resolve_arguments<'a>(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &'a SyntaxNode,
    (contract, summary, receiver): (&FunctionContract, &HelperLoans, Option<&'a SyntaxNode>),
    symbolic: bool,
) -> Option<Vec<HelperArgument<'a>>> {
    let [callee, arguments] = call.children.as_slice() else {
        return None;
    };
    let specialized = (!contract.generic_parameters.is_empty())
        .then(|| {
            select_unit_callable_contract(Some(package), unit, call, contract, &unit.typed_bindings)
        })
        .flatten();
    // A method on a generic class may be specialized by its receiver even
    // without method-level type parameters.
    let member = (receiver.is_some() && contract.generic_parameters.is_empty())
        .then(|| {
            let designator = call_base_designator(callee)?;
            match infer_member_call_type(unit, designator, &unit.typed_bindings).ok()? {
                Some(
                    ValueType::Function(parameters, _, _)
                    | ValueType::AsyncFunction(parameters, _, _, _),
                ) => Some(parameters),
                _ => None,
            }
        })
        .flatten();
    let mut positional = 0;
    let mut named_seen = false;
    let mut actuals = Vec::new();
    if let Some(receiver) = receiver {
        actuals.push(HelperArgument {
            input: HelperLoanInput::ReceiverContents,
            value: receiver,
            reference_parameter: false,
            snapshot_contents: false,
            lends_result: summary.result.contains(&HelperLoanInput::ReceiverContents),
        });
        if contract.written_invocation_mode != InvocationMode::Consuming {
            actuals.push(HelperArgument {
                input: HelperLoanInput::ReceiverPlace,
                value: receiver,
                reference_parameter: true,
                snapshot_contents: false,
                lends_result: summary.result.contains(&HelperLoanInput::ReceiverPlace),
            });
        }
    }
    for argument in &arguments.children {
        let name = argument
            .children
            .first()
            .filter(|name| name.kind == SyntaxKind::Name && argument.children.len() > 1);
        let (index, parameter) = resolve_call_parameter(
            unit,
            argument,
            name,
            contract,
            &mut positional,
            &mut named_seen,
        )
        .ok()?;
        let ty = specialized
            .as_ref()
            .and_then(|(selected, _)| selected.parameters[index].value_type.as_ref())
            .or_else(|| {
                member
                    .as_ref()
                    .and_then(|parameters| parameters.get(index))
                    .map(crate::semantics::model::CallableParameterType::value_type_ref)
            })
            .or(parameter.value_type.as_ref());
        if let Some(ty) = ty.filter(|ty| {
            aggregate_loans::may_contain_loan(package, ty, symbolic)
                || (specialized.is_none()
                    && member.is_none()
                    && aggregate_loans::may_contain_loan(package, ty, true))
        }) {
            let value = argument.children.last().unwrap_or(argument);
            let reference_parameter =
                matches!(ty, ValueType::Reference(_) | ValueType::MutableReference(_));
            let snapshot_contents = contract.is_async
                && !reference_parameter
                && matches!(
                    infer_value_type(unit, value, &unit.typed_bindings),
                    Ok(Some(ValueType::Reference(item) | ValueType::MutableReference(item) | ValueType::SharedReference(item)))
                        if item.value_type_ref() == ty
                );
            actuals.push(HelperArgument {
                input: HelperLoanInput::Parameter(index),
                value,
                reference_parameter,
                snapshot_contents,
                lends_result: summary.result.contains(&HelperLoanInput::Parameter(index)),
            });
        }
    }
    Some(actuals)
}
