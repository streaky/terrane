//! Source references can outlive their original observers when stored in values.
use super::super::{ownership, prelude::*, types::ungrouped_expression};
use super::helper_loans::{self, HelperLoanSummaries};
use super::{binding_identity_at, liveness::Flow};

pub(in crate::semantics) fn contains_loan(ty: &ValueType) -> bool {
    contains_loan_in(None, ty, false)
}

pub(super) fn may_contain_loan(package: &SemanticPackage, ty: &ValueType, symbolic: bool) -> bool {
    contains_loan_in(Some(package), ty, symbolic)
}

fn contains_loan_in(package: Option<&SemanticPackage>, ty: &ValueType, symbolic: bool) -> bool {
    let contains = |ty: &ValueType| contains_loan_in(package, ty, symbolic);
    match ty {
        ValueType::TypeParameter(_) => symbolic,
        ValueType::Reference(_) | ValueType::MutableReference(_) => true,
        ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects) => {
            effects.borrowed_environment
        }
        ValueType::Optional(inner) => contains(inner),
        ValueType::Union(arms) => arms.iter().any(contains),
        ValueType::List(item)
        | ValueType::Tuple(item, _)
        | ValueType::Set(item)
        | ValueType::UnorderedSet(item)
        | ValueType::SharedReference(item) => contains(item.value_type_ref()),
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            contains(key.value_type_ref()) || contains(value.value_type_ref())
        }
        ValueType::Object(identity) => {
            identity.type_arguments.iter().any(contains)
                || identity.application.as_deref().is_some_and(contains)
                || package.is_some_and(|package| {
                    crate::semantics::class_has_concrete_field_loans(package, identity)
                })
        }
        _ => false,
    }
}

/// A reference passed to an owned slot is copied, not stored as a loan.
pub(super) fn stores_loan(package: &SemanticPackage, ty: &ValueType, symbolic: bool) -> bool {
    match ty {
        ValueType::List(item) | ValueType::Map(_, item) | ValueType::UnorderedMap(_, item) => {
            may_contain_loan(package, item.value_type_ref(), symbolic)
        }
        ValueType::MutableReference(inner) | ValueType::SharedReference(inner) => {
            stores_loan(package, inner.value_type_ref(), symbolic)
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

/// Full replacement is only strong for a unique whole owner. A projected
/// writer updates one part of its root, and ambiguous reborrows may update
/// any one of their reaching owners.
pub(super) fn writer_targets(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    writer: &SyntaxNode,
) -> Vec<(Span, bool, Option<Span>)> {
    let writer = ungrouped_expression(writer);
    let observer = (writer.kind == SyntaxKind::Name)
        .then(|| binding_identity_at(unit, writer))
        .flatten();
    let provenances = ownership::reaching_reference_provenances(
        package,
        unit,
        writer,
        &unit.reference_provenance,
        &unit.reference_assignment_provenance,
        &unit.reference_return_lenders,
    );
    let owner = (provenances.len() == 1).then(|| provenances[0].owner);
    let mut targets = Vec::new();
    if let Some(observer) = observer {
        targets.push((
            observer,
            provenances.len() <= 1,
            owner.filter(|owner| *owner != observer),
        ));
    }
    for provenance in provenances {
        if Some(provenance.owner) != observer {
            targets.push((
                provenance.owner,
                owner.is_some() && provenance.path.is_empty(),
                None,
            ));
        }
    }
    targets
}

pub(super) fn carries_loan(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    symbolic: bool,
) -> bool {
    let value = if value.kind == SyntaxKind::Argument {
        value.children.last().unwrap_or(value)
    } else {
        value
    };
    infer_value_type(unit, value, &unit.typed_bindings).is_ok_and(|ty| {
        ty.as_ref()
            .is_some_and(|ty| may_contain_loan(package, ty, symbolic))
    })
}

pub(super) fn destination_carries_loan(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    target: &SyntaxNode,
    symbolic: bool,
) -> bool {
    super::super::bindings::declared_bindings_at_node(unit, node)
        .next()
        .map_or_else(
            || carries_loan(package, unit, target, symbolic),
            |binding| may_contain_loan(package, &binding.value_type, symbolic),
        )
}

/// Dependencies on storage are resolved at the definition event, not when a
/// later use occurs. Retargeting an observer does not retarget existing values.
pub(super) struct SourceCollector<'a> {
    pub(super) package: &'a SemanticPackage,
    pub(super) unit: &'a SemanticUnit,
    pub(super) summaries: &'a HelperLoanSummaries,
    pub(super) symbolic: bool,
}

impl SourceCollector<'_> {
    pub(super) fn collect_argument(
        &self,
        argument: &helper_loans::HelperArgument<'_>,
        sources: &mut BTreeSet<Span>,
        owners: &mut BTreeSet<Span>,
    ) {
        // A reference carries a loan of the receiver itself. For a result
        // taken from its fields, read the lenders in the backing storage
        // instead. ReceiverPlace, if also present, records the separate loan.
        if argument.input == helper_loans::HelperLoanInput::ReceiverContents
            && let Some(root) = super::root_name(argument.value)
            && matches!(
                infer_value_type(self.unit, root, &self.unit.typed_bindings),
                Ok(Some(
                    ValueType::Reference(_) | ValueType::MutableReference(_)
                ))
            )
        {
            let backing = ownership::reaching_reference_provenances(
                self.package,
                self.unit,
                root,
                &self.unit.reference_provenance,
                &self.unit.reference_assignment_provenance,
                &self.unit.reference_return_lenders,
            );
            if !backing.is_empty() {
                sources.extend(backing.into_iter().map(|origin| origin.owner));
                return;
            }
        }
        self.collect(argument.value, sources, owners);
        if argument.reference_parameter
            && let Some(root) = super::root_name(argument.value)
            && !matches!(
                infer_value_type(self.unit, argument.value, &self.unit.typed_bindings),
                Ok(Some(
                    ValueType::Reference(_) | ValueType::MutableReference(_)
                ))
            )
            && let Some(place) = binding_identity_at(self.unit, root)
        {
            if matches!(
                infer_value_type(self.unit, root, &self.unit.typed_bindings),
                Ok(Some(
                    ValueType::Reference(_) | ValueType::MutableReference(_)
                ))
            ) {
                sources.insert(place);
            } else {
                // In addition to any loans already carried by its contents,
                // a value implicitly borrowed as an argument lends its place.
                owners.insert(place);
            }
        }
    }

    pub(super) fn collect(
        &self,
        value: &SyntaxNode,
        sources: &mut BTreeSet<Span>,
        owners: &mut BTreeSet<Span>,
    ) {
        let Self {
            package,
            unit,
            summaries,
            symbolic,
        } = *self;
        let value = ungrouped_expression(value);
        if value.kind == SyntaxKind::Argument {
            if let Some(value) = value.children.last() {
                self.collect(value, sources, owners);
            }
            return;
        }
        // An owned result (e.g. `bag.length`) uses the loan now, but does not
        // retain it in the destination. Do not traverse its operands as sources.
        if !carries_loan(package, unit, value, symbolic) {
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
                    self.collect(operand, sources, owners);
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
                    self.collect(operand, sources, owners);
                }
            }
            SyntaxKind::MemberExpression | SyntaxKind::IndexExpression => {
                if let Some(receiver) = value.children.first() {
                    self.collect(receiver, sources, owners);
                }
            }
            SyntaxKind::InitializationExpression => {
                if let Some(result) = value.children.get(2) {
                    self.collect(result, sources, owners);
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
                if let Some(callee) = value.children.first()
                    && helper_loans::lookup(package, unit, callee, summaries).is_some()
                {
                    // A call can write to a lender as well as return one of its
                    // inputs. Capture the result before applying those effects.
                    sources.insert(value.span);
                    return;
                }
                if let [callee, arguments] = value.children.as_slice() {
                    if callee.kind == SyntaxKind::MemberExpression
                        && let Some(receiver) = callee.children.first()
                    {
                        self.collect(receiver, sources, owners);
                    }
                    for argument in &arguments.children {
                        self.collect(argument, sources, owners);
                    }
                }
            }
            _ => {}
        }
    }
}

fn is_function(node: &SyntaxNode) -> bool {
    matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    )
}

#[derive(Clone, Copy)]
pub(super) enum LenderInvalidation {
    Consume(Span),
    Replace(Span),
}

fn collect_invalidations(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    invalidations: &mut BTreeMap<Span, LenderInvalidation>,
) {
    if is_function(node) {
        return;
    }
    // Scope flow identifies the previous owner, not the new definition, and
    // excludes writes through a mutable reference and writes to projections.
    if let Some(&owner) = unit.flow_replacements.get(&node.span) {
        invalidations.insert(node.span, LenderInvalidation::Replace(owner));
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
            invalidations.insert(node.span, LenderInvalidation::Consume(owner));
        }
    }
    for child in &node.children {
        collect_invalidations(unit, child, invalidations);
    }
}

fn visit(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    if is_function(node) {
        let mut invalidations = BTreeMap::new();
        for child in &node.children {
            collect_invalidations(unit, child, &mut invalidations);
        }
        if !invalidations.is_empty()
            && let Some((invalidation, owner)) =
                Flow::aggregate_invalidation_conflict(package, unit, node, &invalidations)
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
                invalidation,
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
    if !unit.typed_bindings.iter().any(|binding| {
        !matches!(
            binding.value_type,
            ValueType::Reference(_) | ValueType::MutableReference(_)
        ) && may_contain_loan(package, &binding.value_type, false)
    }) {
        return Ok(());
    }
    visit(package, unit, &unit.tree.root)
}
