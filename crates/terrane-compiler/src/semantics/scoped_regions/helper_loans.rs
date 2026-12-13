//! Authored helper calls transfer loans through their result and writer inputs.
use super::{aggregate_loans, liveness::Flow};
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    Span,
    invocation::InvocationMode,
    semantics::{
        calls::resolve_call_parameter,
        expressions::call_base_designator,
        generics::select_unit_callable_contract,
        member_inference::infer_member_call_type,
        model::{
            DescriptorContract, FunctionContract, ObjectIdentity, ObjectKind, ParameterContract,
            SemanticPackage, SemanticUnit, ValueType,
        },
        namespaces::function_contract_for_call_with_safety,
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
    // Which input contents each writer may contain after completion. A
    // destination's own input denotes preservation of its previous contents.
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

pub(crate) type HelperLoanSummaries = BTreeMap<Span, HelperLoans>;

impl SemanticPackage {
    pub(in crate::semantics) fn aggregate_helper_loans(&self) -> &HelperLoanSummaries {
        self.aggregate_helper_loans
            .get_or_init(|| summarize(self).into())
    }

    pub(crate) fn aggregate_helper_loan_summary(&self, function: Span) -> Option<&HelperLoans> {
        self.aggregate_helper_loans().get(&function)
    }
}

fn class_declaration(object: &DescriptorContract) -> bool {
    object.kind == ObjectKind::Class
        && object.identity.type_arguments.is_empty()
        && object.identity.application.is_none()
}

fn concrete_field_loan_classes(package: &SemanticPackage) -> BTreeSet<Span> {
    let declarations = || {
        package
            .units
            .iter()
            .flat_map(|unit| &unit.descriptors)
            .filter(|object| class_declaration(object))
    };
    let mut containers = BTreeMap::<_, Vec<_>>::new();
    let mut pending = Vec::new();
    for object in declarations() {
        let owner = object.identity.nominal_key();
        // Once this owner is a seed, no other field can affect its membership.
        if object.fields.iter().any(|field| {
            !field.is_static
                && walk_explicit_loans(&field.value_type, &mut |nested| {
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
    match ty {
        ValueType::Reference(_) | ValueType::MutableReference(_) => true,
        ValueType::Optional(inner) => walk_explicit_loans(inner, nominal_loans),
        ValueType::List(item)
        | ValueType::Tuple(item, _)
        | ValueType::Set(item)
        | ValueType::UnorderedSet(item)
        | ValueType::SharedReference(item) => {
            walk_explicit_loans(item.value_type_ref(), nominal_loans)
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            walk_explicit_loans(key.value_type_ref(), nominal_loans)
                || walk_explicit_loans(value.value_type_ref(), nominal_loans)
        }
        ValueType::Object(identity) => {
            nominal_loans(identity)
                || identity
                    .type_arguments
                    .iter()
                    .any(|argument| walk_explicit_loans(argument, nominal_loans))
                || identity
                    .application
                    .as_deref()
                    .is_some_and(|argument| walk_explicit_loans(argument, nominal_loans))
        }
        _ => false,
    }
}

fn direct_instance_classes(package: &SemanticPackage) -> DirectClasses<'_> {
    let descriptors = || package.units.iter().flat_map(|unit| &unit.descriptors);
    let dispatched: BTreeSet<_> = descriptors()
        .filter_map(|object| object.base.as_ref().map(ObjectIdentity::nominal_key))
        .collect();
    descriptors()
        .filter(|object| object.kind == ObjectKind::Class)
        .filter_map(|object| {
            let key = object.identity.nominal_key();
            (!dispatched.contains(&key)).then(|| {
                let loan_fields = object.fields.iter().any(|field| {
                    !field.is_static
                        && aggregate_loans::may_contain_loan(package, &field.value_type, true)
                });
                (key, loan_fields)
            })
        })
        .collect()
}

pub(super) fn writer_item(parameter: &ParameterContract) -> Option<&ValueType> {
    match parameter.value_type.as_ref()? {
        ValueType::MutableReference(item) | ValueType::SharedReference(item) => {
            Some(item.value_type_ref())
        }
        _ => None,
    }
}

type DirectClasses<'a> = BTreeMap<(&'a str, &'a str, bool), bool>;

fn has_receiver_writer(contract: &FunctionContract, direct_classes: &DirectClasses<'_>) -> bool {
    !contract.is_static
        && contract.exact_invocation_mode == InvocationMode::Mutable
        && contract
            .owner_identity
            .as_ref()
            .is_some_and(|owner| direct_classes.get(&owner.nominal_key()) == Some(&true))
}

fn summarize(package: &SemanticPackage) -> HelperLoanSummaries {
    fn candidates<'a>(
        unit: &'a SemanticUnit,
        node: &'a SyntaxNode,
        contracts: &BTreeMap<Span, &'a FunctionContract>,
        output: &mut Vec<(&'a SemanticUnit, &'a SyntaxNode, &'a FunctionContract)>,
    ) {
        if node.kind == SyntaxKind::FunctionDeclaration
            && let Some(&contract) = contracts.get(&node.span)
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

    let direct_classes = direct_instance_classes(package);
    let mut functions = Vec::new();
    for unit in &package.units {
        if unit.bundled {
            continue;
        }
        let contracts: BTreeMap<_, _> = unit
            .functions
            .iter()
            .filter(|contract| {
                contract.span.file == unit.source.id()
                    && contract.captures.is_empty()
                    // A polymorphic class may dispatch an override instead of
                    // executing this body. Its forwarding ABI and protocol
                    // slots don't expose a single-body loan summary.
                    && (contract.owner.is_none()
                        || contract.is_static
                        || (!matches!(contract.name.as_str(), "construct" | "destruct")
                            && contract.owner_identity.as_ref().is_some_and(|owner| {
                                direct_classes.contains_key(&owner.nominal_key())
                            })))
                    && (contract
                        .return_type
                        .as_ref()
                        .is_some_and(|ty| aggregate_loans::may_contain_loan(package, ty, true))
                        || contract.parameters.iter().any(|parameter| {
                            writer_item(parameter)
                                .is_some_and(|ty| aggregate_loans::may_contain_loan(package, ty, true))
                        })
                        || has_receiver_writer(contract, &direct_classes))
            })
            .map(|contract| (contract.span, contract))
            .collect();
        if !contracts.is_empty() {
            candidates(unit, &unit.tree.root, &contracts, &mut functions);
        }
    }
    let mut summaries = HelperLoanSummaries::new();
    for (_, _, contract) in &functions {
        summaries.insert(
            contract.span,
            HelperLoans {
                writes: contract
                    .parameters
                    .iter()
                    .enumerate()
                    .filter_map(|(index, parameter)| {
                        writer_item(parameter)
                            .filter(|ty| aggregate_loans::may_contain_loan(package, ty, true))
                            .map(|_| (HelperLoanWriter::Parameter(index), BTreeSet::new()))
                    })
                    .chain(
                        has_receiver_writer(contract, &direct_classes)
                            .then(|| (HelperLoanWriter::Receiver, BTreeSet::new())),
                    )
                    .collect(),
                ..HelperLoans::default()
            },
        );
    }
    // The finite may sets start at bottom, including the old-value marker.
    // This lets recursive calls acquire exactly the lenders of returning paths.
    loop {
        let mut changed = false;
        for &(unit, node, contract) in &functions {
            let summary = Flow::summarize_helper(package, unit, node, contract, &summaries);
            if summary != summaries[&contract.span] {
                summaries.insert(contract.span, summary);
                changed = true;
            }
        }
        if !changed {
            return summaries;
        }
    }
}

pub(super) struct HelperCall<'a> {
    pub(super) summary: &'a HelperLoans,
    pub(super) receiver: Option<&'a SyntaxNode>,
    pub(super) arguments: Vec<HelperArgument<'a>>,
}

pub(super) struct HelperArgument<'a> {
    pub(super) input: HelperLoanInput,
    pub(super) value: &'a SyntaxNode,
    pub(super) reference_parameter: bool,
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
    if summaries.is_empty() {
        return None;
    }
    let designator = call_base_designator(callee)?;
    let contract =
        function_contract_for_call_with_safety(package, unit, designator, call_is_unsafe(callee))?;
    // Invocation and completion are distinct for async helpers; a queued
    // task does not yet transfer loans through a writer parameter.
    if contract.is_async {
        return None;
    }
    let summary = summaries.get(&contract.span)?;
    if designator.kind == SyntaxKind::Name && super::binding_identity_at(unit, designator).is_some()
    {
        // A local value can shadow a declaration with the same spelling.
        return None;
    }
    let receiver = (designator.kind == SyntaxKind::MemberExpression)
        .then(|| designator.children.first())
        .flatten();
    Some((contract, summary, receiver))
}

pub(super) fn resolve<'a>(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &'a SyntaxNode,
    summaries: &'a HelperLoanSummaries,
    symbolic: bool,
) -> Option<HelperCall<'a>> {
    let [callee, arguments] = call.children.as_slice() else {
        return None;
    };
    let (contract, summary, receiver) = lookup(package, unit, callee, summaries)?;
    if summary.result.is_empty() && summary.writes.is_empty() {
        return Some(HelperCall {
            summary,
            receiver,
            arguments: Vec::new(),
        });
    }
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
                Some(ValueType::Function(parameters, _, _)) => Some(parameters),
                _ => None,
            }
        })
        .flatten();
    let mut positional = 0;
    let mut named_seen = false;
    let mut actuals = Vec::new();
    if let Some(receiver) = receiver {
        actuals.extend([
            HelperArgument {
                input: HelperLoanInput::ReceiverContents,
                value: receiver,
                reference_parameter: false,
            },
            HelperArgument {
                input: HelperLoanInput::ReceiverPlace,
                value: receiver,
                reference_parameter: true,
            },
        ]);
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
        if ty.is_some_and(|ty| {
            aggregate_loans::may_contain_loan(package, ty, symbolic)
                || (specialized.is_none()
                    && member.is_none()
                    && aggregate_loans::may_contain_loan(package, ty, true))
        }) {
            actuals.push(HelperArgument {
                input: HelperLoanInput::Parameter(index),
                value: argument.children.last().unwrap_or(argument),
                reference_parameter: matches!(
                    ty,
                    Some(ValueType::Reference(_) | ValueType::MutableReference(_))
                ),
            });
        }
    }
    Some(HelperCall {
        summary,
        receiver,
        arguments: actuals,
    })
}
