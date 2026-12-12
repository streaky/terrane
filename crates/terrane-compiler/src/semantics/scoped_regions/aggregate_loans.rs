//! Source references can outlive their original observers when stored in values.
use super::super::{ownership, prelude::*, types::ungrouped_expression};
use super::{binding_identity_at, liveness::Flow};

pub(in crate::semantics) fn contains_loan(ty: &ValueType) -> bool {
    match ty {
        ValueType::Reference(_) | ValueType::MutableReference(_) => true,
        ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects) => {
            effects.borrowed_environment
        }
        ValueType::Optional(inner) => contains_loan(inner),
        ValueType::Union(arms) => arms.iter().any(contains_loan),
        ValueType::List(item)
        | ValueType::Tuple(item, _)
        | ValueType::Set(item)
        | ValueType::UnorderedSet(item)
        | ValueType::SharedReference(item) => contains_loan(item.value_type_ref()),
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            contains_loan(key.value_type_ref()) || contains_loan(value.value_type_ref())
        }
        ValueType::Object(identity) => {
            identity.type_arguments.iter().any(contains_loan)
                || identity.application.as_deref().is_some_and(contains_loan)
        }
        _ => false,
    }
}

/// A reference passed to an owned slot is copied, not stored as a loan.
pub(super) fn stores_loan(ty: &ValueType) -> bool {
    match ty {
        ValueType::List(item) | ValueType::Map(_, item) | ValueType::UnorderedMap(_, item) => {
            contains_loan(item.value_type_ref())
        }
        ValueType::MutableReference(inner) | ValueType::SharedReference(inner) => {
            stores_loan(inner.value_type_ref())
        }
        _ => false,
    }
}

/// A partial write updates the observer as well as every backing store that
/// can reach it. It never replaces the other elements of those stores.
pub(super) fn write_targets(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    receiver: &SyntaxNode,
) -> Vec<Span> {
    let Some(root) = super::root_name(receiver) else {
        return Vec::new();
    };
    let mut targets: Vec<_> = binding_identity_at(unit, root).into_iter().collect();
    if matches!(
        infer_value_type(unit, root, &unit.typed_bindings),
        Ok(Some(ValueType::MutableReference(_)))
    ) {
        for provenance in ownership::reaching_reference_provenances(
            package,
            unit,
            root,
            &unit.reference_provenance,
            &unit.reference_assignment_provenance,
            &unit.reference_return_lenders,
        ) {
            if !targets.contains(&provenance.owner) {
                targets.push(provenance.owner);
            }
        }
    }
    targets
}

pub(super) fn carries_loan(unit: &SemanticUnit, value: &SyntaxNode) -> bool {
    let value = if value.kind == SyntaxKind::Argument {
        value.children.last().unwrap_or(value)
    } else {
        value
    };
    infer_value_type(unit, value, &unit.typed_bindings)
        .is_ok_and(|ty| ty.as_ref().is_some_and(contains_loan))
}

pub(super) fn destination_carries_loan(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    target: &SyntaxNode,
) -> bool {
    super::super::bindings::declared_bindings_at_node(unit, node)
        .next()
        .map_or_else(
            || carries_loan(unit, target),
            |binding| contains_loan(&binding.value_type),
        )
}

/// Dependencies on storage are resolved at the definition event, not when a
/// later use occurs. Retargeting an observer does not retarget existing values.
pub(super) fn collect_sources(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    sources: &mut BTreeSet<Span>,
    owners: &mut BTreeSet<Span>,
) {
    let value = ungrouped_expression(value);
    if value.kind == SyntaxKind::Argument {
        if let Some(value) = value.children.last() {
            collect_sources(package, unit, value, sources, owners);
        }
        return;
    }
    // An owned result (e.g. `bag.length`) uses the loan now, but does not
    // retain it in the destination. Do not traverse its operands as sources.
    if !carries_loan(unit, value) {
        return;
    }
    match value.kind {
        // The CFG records the environment at the closure creation step.
        SyntaxKind::AnonymousFunction => {
            sources.insert(value.span);
        }
        SyntaxKind::Name => {
            sources.extend(binding_identity_at(unit, value));
        }
        SyntaxKind::UnaryExpression
            if matches!(
                unary_operator_text(unit, value).as_deref(),
                Some("ref" | "mutable ref")
            ) =>
        {
            let operand = value.children.last().map(ungrouped_expression);
            if let Some(operand) = operand {
                collect_sources(package, unit, operand, sources, owners);
            }
            let observer = operand.and_then(super::root_name).filter(|root| {
                matches!(
                    infer_value_type(unit, root, &unit.typed_bindings),
                    Ok(Some(
                        ValueType::Reference(_) | ValueType::MutableReference(_)
                    ))
                )
            });
            if let Some(root) = observer {
                // A projected field may be owned even though its root is a reborrow.
                sources.extend(binding_identity_at(unit, root));
            } else if let Some(provenance) = unit
                .reference_provenance
                .get(&(value.span.start, value.span.end))
            {
                owners.insert(provenance.owner);
            }
        }
        SyntaxKind::UnaryExpression
            if matches!(
                unary_operator_text(unit, value).as_deref(),
                Some("move" | "shared ref")
            ) =>
        {
            if let Some(operand) = value.children.last() {
                collect_sources(package, unit, operand, sources, owners);
            }
        }
        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression => {
            if let Some(receiver) = value.children.first() {
                collect_sources(package, unit, receiver, sources, owners);
            }
        }
        SyntaxKind::InitializationExpression => {
            if let Some(result) = value.children.get(2) {
                collect_sources(package, unit, result, sources, owners);
            }
        }
        SyntaxKind::CallExpression => {
            if let Some(provenance) = ownership::expression_provenance(
                package,
                unit,
                value,
                &unit.reference_provenance,
                &unit.reference_return_lenders,
            ) {
                owners.insert(provenance.owner);
            }
            if let [callee, arguments] = value.children.as_slice() {
                if callee.kind == SyntaxKind::MemberExpression
                    && let Some(receiver) = callee.children.first()
                {
                    collect_sources(package, unit, receiver, sources, owners);
                }
                for argument in &arguments.children {
                    collect_sources(package, unit, argument, sources, owners);
                }
            }
        }
        _ => {}
    }
}

fn is_function(node: &SyntaxNode) -> bool {
    matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    )
}

fn collect_consumptions(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    consumptions: &mut BTreeMap<Span, Span>,
) {
    if is_function(node) {
        return;
    }
    if node.kind == SyntaxKind::UnaryExpression
        && let Some(operand) = node.children.last()
    {
        let place = match unary_operator_text(unit, node).as_deref() {
            Some("move") => Some(ungrouped_expression(operand)),
            Some("await") => ownership::native_await_consumed_name(unit, node, operand),
            _ => None,
        };
        if let Some(place) = place.filter(|place| place.kind == SyntaxKind::Name)
            && let Some(owner) = binding_identity_at(unit, place)
        {
            consumptions.insert(node.span, owner);
        }
    }
    for child in &node.children {
        collect_consumptions(unit, child, consumptions);
    }
}

fn visit(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    if is_function(node) {
        let mut consumptions = BTreeMap::new();
        for child in &node.children {
            collect_consumptions(unit, child, &mut consumptions);
        }
        if !consumptions.is_empty()
            && let Some((consumption, owner)) =
                Flow::aggregate_consumption_conflict(package, unit, node, &consumptions)
        {
            let name = unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == owner)
                .map_or("<unknown>", |binding| binding.name.as_str());
            return Err(failure(
                &unit.source,
                "T0059",
                format!(
                    "reference to owner `{name}` remains in use after this mutation, move, or replacement"
                ),
                consumption,
            ));
        }
    }
    for child in &node.children {
        visit(package, unit, child)?;
    }
    Ok(())
}

pub(in crate::semantics) fn validate(
    package: &SemanticPackage,
    unit: &SemanticUnit,
) -> Result<(), SemanticFailure> {
    if unit.reference_provenance.is_empty()
        || !unit.typed_bindings.iter().any(|binding| {
            !matches!(
                binding.value_type,
                ValueType::Reference(_) | ValueType::MutableReference(_)
            ) && contains_loan(&binding.value_type)
        })
    {
        return Ok(());
    }
    visit(package, unit, &unit.tree.root)
}
