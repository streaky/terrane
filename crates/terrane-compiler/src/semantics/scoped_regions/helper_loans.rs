//! Authored helper calls transfer loans through their result and writer inputs.
use super::{aggregate_loans, liveness::Flow};
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    Span,
    semantics::{
        calls::resolve_call_parameter,
        expressions::call_base_designator,
        generics::select_unit_callable_contract,
        member_inference::infer_member_call_type,
        model::{
            FunctionContract, ObjectIdentity, ObjectKind, ParameterContract, SemanticPackage,
            SemanticUnit, ValueType,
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

#[derive(Debug, Default, Eq, PartialEq)]
pub(crate) struct HelperLoans {
    pub(crate) result: BTreeSet<HelperLoanInput>,
    // Which parameter contents each writer may contain after completion. The
    // writer's own index denotes preservation of its previous contents.
    pub(super) writes: BTreeMap<usize, BTreeSet<HelperLoanInput>>,
    // Include intermediate stores as well: their lifetimes must typecheck even
    // when a later replacement removes them from the caller-visible effect.
    pub(crate) stored: BTreeMap<usize, BTreeSet<HelperLoanInput>>,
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

fn nominal_key(identity: &ObjectIdentity) -> (&str, &str, bool) {
    (&identity.namespace, &identity.name, identity.is_unsafe)
}

fn direct_instance_classes(package: &SemanticPackage) -> BTreeSet<(&str, &str, bool)> {
    let descriptors = || package.units.iter().flat_map(|unit| &unit.descriptors);
    let dispatched: BTreeSet<_> = descriptors()
        .filter_map(|object| object.base.as_ref().map(nominal_key))
        .collect();
    descriptors()
        .filter(|object| object.kind == ObjectKind::Class)
        .map(|object| nominal_key(&object.identity))
        .filter(|key| !dispatched.contains(key))
        .collect()
}

pub(super) fn writer_item(parameter: &ParameterContract) -> Option<&ValueType> {
    match parameter.value_type.as_ref()? {
        ValueType::MutableReference(item) => Some(item.value_type_ref()),
        _ => None,
    }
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
                                direct_classes.contains(&nominal_key(owner))
                            })))
                    && (contract
                        .return_type
                        .as_ref()
                        .is_some_and(|ty| aggregate_loans::may_contain_loan(ty, true))
                        || contract.parameters.iter().any(|parameter| {
                            writer_item(parameter)
                                .is_some_and(|ty| aggregate_loans::may_contain_loan(ty, true))
                        }))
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
                            .filter(|ty| aggregate_loans::may_contain_loan(ty, true))
                            .map(|_| (index, BTreeSet::new()))
                    })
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
            aggregate_loans::may_contain_loan(ty, symbolic)
                || (specialized.is_none()
                    && member.is_none()
                    && aggregate_loans::may_contain_loan(ty, true))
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
        arguments: actuals,
    })
}
