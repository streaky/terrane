//! Source references can outlive their original observers when stored in values.
use super::super::{ownership, prelude::*, types::ungrouped_expression};
use super::helper_loans::{self, HelperLoanSummaries};
use super::{binding_identity_at, liveness::Flow};
use std::rc::Rc;

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct LenderPlace {
    pub(super) owner: Span,
    path: Option<Rc<[ReferenceProjection]>>,
}

impl LenderPlace {
    fn new<P: AsRef<[ReferenceProjection]> + Into<Rc<[ReferenceProjection]>>>(
        owner: Span,
        path: P,
    ) -> Self {
        Self {
            owner,
            path: (!path.as_ref().is_empty()).then(|| path.into()),
        }
    }

    pub(crate) fn overlaps(&self, other: &Self) -> bool {
        self.owner == other.owner
            && super::super::calls::reference_paths_overlap(
                self.path.as_deref().unwrap_or_default(),
                other.path.as_deref().unwrap_or_default(),
            )
    }

    pub(super) fn is_whole(&self) -> bool {
        self.path.is_none()
    }

    pub(super) fn whole(owner: Span) -> Self {
        Self { owner, path: None }
    }
}

impl From<ReferenceProvenance> for LenderPlace {
    fn from(provenance: ReferenceProvenance) -> Self {
        Self::new(provenance.owner, provenance.path)
    }
}

pub(super) fn lender_place(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
) -> Option<LenderPlace> {
    let (owner, path) = super::super::calls::call_reference_origin(package, unit, value)?;
    Some(LenderPlace::new(owner, path))
}

impl SemanticPackage {
    // Only physical fields of ordinary local values can split a loan region.
    // Accessors, guarded/conditional storage and dereferences can borrow more
    // than the syntax names. If any hop is unproven, use the whole binding.
    pub(super) fn plain_field_path(
        &self,
        unit: &SemanticUnit,
        node: &SyntaxNode,
    ) -> Option<(Span, Vec<ReferenceProjection>, Span)> {
        let mut root = ungrouped_expression(node);
        if root.kind != SyntaxKind::MemberExpression
            || matches!(
                unit.inferred_value_type(root)?,
                ValueType::Reference(_)
                    | ValueType::MutableReference(_)
                    | ValueType::SharedReference(_)
            )
        {
            return None;
        }
        let mut path = Vec::new();
        while let (SyntaxKind::MemberExpression, [receiver, member]) =
            (root.kind, root.children.as_slice())
        {
            root = ungrouped_expression(receiver);
            let ValueType::Object(identity) = unit.inferred_value_type(root)? else {
                return None;
            };
            let descriptor = self.find_nominal_descriptor(&identity, |descriptor| {
                descriptor.kind == ObjectKind::Class
                    && descriptor.builtin.is_none()
                    && !descriptor.resource_owning
                    && !descriptor.is_unsafe
                    && !descriptor.methods.contains("destruct")
                    && descriptor.traits.is_empty()
                    && descriptor.base.is_none()
            })?;
            if identity.native_projection.is_some()
                || self.class_has_dispatch_variants(&descriptor.identity)
            {
                return None;
            }
            let name = node_text(&unit.source, member);
            if !descriptor
                .fields
                .iter()
                .any(|field| !field.is_static && !field.required && field.name == name)
            {
                return None;
            }
            path.push(ReferenceProjection::Field(name.to_owned()));
        }
        if path.is_empty()
            || root.kind != SyntaxKind::Name
            || node_text(&unit.source, root) == "this"
        {
            return None;
        }
        let owner = binding_identity_at(unit, root)?;
        if unit.completion_capture_slots.contains(&owner)
            || !self.plain_field_roots(unit).contains(&owner)
        {
            return None;
        }
        path.reverse();
        Some((owner, path, root.span))
    }

    pub(crate) fn plain_field_place(
        &self,
        unit: &SemanticUnit,
        node: &SyntaxNode,
    ) -> Option<(LenderPlace, Span)> {
        let (owner, path, root) = self.plain_field_path(unit, node)?;
        Some((LenderPlace::new(owner, path), root))
    }

    pub(crate) fn plain_field_observation(
        &self,
        unit: &SemanticUnit,
        node: &SyntaxNode,
    ) -> Option<(LenderPlace, Span)> {
        let node = ungrouped_expression(node);
        let field = unit.field_observations.places.get(&node.span)?;
        let leaf = if *field == node.span {
            node
        } else {
            ungrouped_expression(node.children.first()?)
        };
        self.plain_field_place(unit, leaf)
    }
}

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
        // A task can carry pending writer effects even with an owned result.
        // The await boundary selects which of its loans survive completion.
        ValueType::Task(..) if package.is_some() => true,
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

/// The element in which a built-in collection mutator stores its value.
pub(super) fn stored_item<'a>(ty: &'a ValueType, operation: &str) -> Option<&'a ValueType> {
    match (ty, operation) {
        (ValueType::List(item), "append" | "set")
        | (ValueType::Map(_, item) | ValueType::UnorderedMap(_, item), "set")
        | (ValueType::Set(item) | ValueType::UnorderedSet(item), "add") => {
            Some(item.value_type_ref())
        }
        (ValueType::MutableReference(inner) | ValueType::SharedReference(inner), _) => {
            stored_item(inner.value_type_ref(), operation)
        }
        _ => None,
    }
}

/// A partial write updates the observer as well as every backing store that
/// can reach it. It never replaces the other elements of those stores.
pub(super) fn write_targets(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    receiver: &SyntaxNode,
) -> Vec<LenderPlace> {
    let root = super::root_name(receiver);
    let observer = root.and_then(|root| binding_identity_at(unit, root));
    let mut targets: Vec<_> = observer
        .map(|owner| {
            package
                .plain_field_place(unit, receiver)
                .map_or_else(|| LenderPlace::whole(owner), |(place, _)| place)
        })
        .into_iter()
        .collect();
    let backing = root.unwrap_or(receiver);
    if matches!(
        infer_value_type(unit, backing, &unit.typed_bindings),
        Ok(Some(
            ValueType::MutableReference(_) | ValueType::SharedReference(_)
        ))
    ) {
        for provenance in ownership::reaching_reference_provenances(
            package,
            unit,
            backing,
            &unit.reference_provenance,
            &unit.reference_assignment_provenance,
            &unit.reference_return_lenders,
        ) {
            if Some(provenance.owner) != observer
                && !targets
                    .iter()
                    .any(|target| target.owner == provenance.owner)
            {
                targets.push(LenderPlace::whole(provenance.owner));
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
) -> Vec<(LenderPlace, bool, Option<Span>)> {
    let writer = ungrouped_expression(writer);
    let root = super::root_name(writer);
    let observer = root.and_then(|root| binding_identity_at(unit, root));
    let origins = |place| {
        ownership::reaching_reference_provenances(
            package,
            unit,
            place,
            &unit.reference_provenance,
            &unit.reference_assignment_provenance,
            &unit.reference_return_lenders,
        )
    };
    let mut provenances = origins(writer);
    let projected = matches!(
        writer.kind,
        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression
    );
    if projected
        && provenances.is_empty()
        && let Some(root) = root
    {
        provenances = origins(root);
    }
    let owner = (provenances.len() == 1).then(|| provenances[0].owner);
    let mut targets = Vec::new();
    if let Some(observer) = observer {
        targets.push((
            package
                .plain_field_place(unit, writer)
                .map_or_else(|| LenderPlace::whole(observer), |(place, _)| place),
            !projected && provenances.len() <= 1,
            owner.filter(|owner| *owner != observer),
        ));
    }
    for provenance in provenances {
        if Some(provenance.owner) != observer {
            targets.push((
                LenderPlace::whole(provenance.owner),
                !projected && owner.is_some() && provenance.path.is_empty(),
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

/// Dependencies on storage are resolved at the definition event, not when a
/// later use occurs. Retargeting an observer does not retarget existing values.
pub(super) struct SourceCollector<'a> {
    pub(super) package: &'a SemanticPackage,
    pub(super) unit: &'a SemanticUnit,
    pub(super) summaries: &'a HelperLoanSummaries,
    pub(super) symbolic: bool,
}

impl SourceCollector<'_> {
    fn collect_backing_storage(&self, value: &SyntaxNode, sources: &mut BTreeSet<Span>) -> bool {
        let backing = ownership::reaching_reference_provenances(
            self.package,
            self.unit,
            value,
            &self.unit.reference_provenance,
            &self.unit.reference_assignment_provenance,
            &self.unit.reference_return_lenders,
        );
        let found = !backing.is_empty();
        sources.extend(backing.into_iter().map(|origin| origin.owner));
        found
    }

    pub(super) fn collect_assignment(
        &self,
        node: &SyntaxNode,
        target: &SyntaxNode,
        value: &SyntaxNode,
        sources: &mut BTreeSet<Span>,
        owners: &mut BTreeSet<LenderPlace>,
    ) {
        let inferred;
        let destination = if let Some(binding) =
            super::super::bindings::declared_bindings_at_node(self.unit, node).next()
        {
            &binding.value_type
        } else {
            let Ok(Some(ty)) = infer_value_type(self.unit, target, &self.unit.typed_bindings)
            else {
                return;
            };
            inferred = ty;
            &inferred
        };
        if may_contain_loan(self.package, destination, self.symbolic) {
            self.collect_stored(value, destination, sources, owners);
        }
    }

    pub(super) fn collect_stored(
        &self,
        value: &SyntaxNode,
        destination: &ValueType,
        sources: &mut BTreeSet<Span>,
        owners: &mut BTreeSet<LenderPlace>,
    ) {
        let value = ungrouped_expression(if value.kind == SyntaxKind::Argument {
            value.children.last().unwrap_or(value)
        } else {
            value
        });
        if matches!(
            infer_value_type(self.unit, value, &self.unit.typed_bindings),
            Ok(Some(ValueType::Reference(item) | ValueType::MutableReference(item)))
                if item.value_type_ref() == destination
        ) {
            // An owned snapshot retains loans already stored in the payload,
            // not the borrow used to access that payload.
            if self.collect_backing_storage(value, sources) {
                return;
            }
        }
        self.collect(value, sources, owners);
    }

    pub(super) fn collect_argument(
        &self,
        argument: &helper_loans::HelperArgument<'_>,
        sources: &mut BTreeSet<Span>,
        owners: &mut BTreeSet<LenderPlace>,
    ) {
        if argument.input == helper_loans::HelperLoanInput::ReceiverPlace {
            self.collect_receiver_place(argument.value, sources, owners);
            return;
        }
        if argument.snapshot_contents && self.collect_backing_storage(argument.value, sources) {
            return;
        }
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
            && self.collect_backing_storage(root, sources)
        {
            return;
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
            } else if let Some(lender) = lender_place(self.package, self.unit, argument.value) {
                // In addition to any loans already carried by its contents,
                // a value implicitly borrowed as an argument lends its place.
                owners.insert(lender);
            }
        }
    }

    fn collect_receiver_place(
        &self,
        value: &SyntaxNode,
        sources: &mut BTreeSet<Span>,
        owners: &mut BTreeSet<LenderPlace>,
    ) {
        // Shared-cell adapters retain a handle (and thus its contents), not
        // a borrow of the caller's receiver slot.
        if matches!(
            infer_value_type(self.unit, value, &self.unit.typed_bindings),
            Ok(Some(ValueType::SharedReference(_)))
        ) {
            return;
        }
        let place = lender_place(self.package, self.unit, value);
        if place.as_ref().is_some_and(|place| {
            self.package
                .reference_owner_uses_shared_storage(self.unit, place.owner)
        }) {
            return;
        }
        if let Some(root) = super::root_name(value)
            && matches!(
                infer_value_type(self.unit, root, &self.unit.typed_bindings),
                Ok(Some(
                    ValueType::Reference(_) | ValueType::MutableReference(_)
                ))
            )
        {
            // A retargeted reference lends its reaching pointee, not the
            // original declaration's provenance or the reference slot.
            sources.extend(binding_identity_at(self.unit, root));
        } else if let Some(place) = place {
            owners.insert(place);
        } else {
            self.collect(value, sources, owners);
        }
    }

    pub(super) fn collect(
        &self,
        value: &SyntaxNode,
        sources: &mut BTreeSet<Span>,
        owners: &mut BTreeSet<LenderPlace>,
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
        let Ok(Some(ty)) = infer_value_type(unit, value, &unit.typed_bindings) else {
            return;
        };
        if !may_contain_loan(package, &ty, symbolic) {
            return;
        }
        match value.kind {
            // The CFG records the environment at the closure creation step.
            SyntaxKind::AnonymousFunction => {
                sources.insert(value.span);
            }
            SyntaxKind::Name => {
                sources.extend(binding_identity_at(unit, value));
                if matches!(ty, ValueType::SharedReference(_)) {
                    self.collect_backing_storage(value, sources);
                }
            }
            SyntaxKind::UnaryExpression
                if matches!(
                    unary_operator_text(unit, value).as_deref(),
                    Some("ref" | "mutable ref")
                ) =>
            {
                self.collect_reference(value, sources, owners);
            }
            SyntaxKind::UnaryExpression
                if value.unary_operator_text(unit.source.text()) == Some("await") =>
            {
                sources.insert(value.span);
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
                if matches!(ty, ValueType::Task(..)) {
                    // Read the separate task value defined by call resolution.
                    // Its operands alone cannot describe the result's lenders.
                    sources.insert(value.span);
                    return;
                }
                if let Some(provenance) = ownership::expression_provenance(
                    package,
                    unit,
                    value,
                    &unit.reference_provenance,
                    &unit.reference_return_lenders,
                ) {
                    owners.insert(provenance.into());
                }
                if helper_loans::lookup(package, unit, value, summaries).is_some() {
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

    fn collect_reference(
        &self,
        value: &SyntaxNode,
        sources: &mut BTreeSet<Span>,
        owners: &mut BTreeSet<LenderPlace>,
    ) {
        let unit = self.unit;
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
            owners.insert(LenderPlace::new(
                provenance.owner,
                provenance.path.as_slice(),
            ));
        }
    }
}

pub(super) enum AggregateLoanConflict {
    Invalidation { span: Span, owner: Span },
    Escape { span: Span, owner: Span },
}

impl AggregateLoanConflict {
    pub(super) fn span(&self) -> Span {
        match *self {
            Self::Invalidation { span, .. } | Self::Escape { span, .. } => span,
        }
    }
}

fn is_function(node: &SyntaxNode) -> bool {
    matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    )
}

pub(super) enum LenderInvalidation {
    Consume(Span),
    Replace(Span),
    Mutate {
        place: LenderPlace,
        actor: Option<Span>,
    },
}

fn collect_invalidations<'a>(
    transfers: &ownership::implicit_transfers::ImplicitTransfers<'_>,
    node: &'a SyntaxNode,
    direct_lenders: Option<&BTreeSet<Span>>,
    invalidations: &mut BTreeMap<Span, Vec<LenderInvalidation>>,
    nested: &mut Vec<&'a SyntaxNode>,
) {
    if is_function(node) {
        nested.push(node);
        return;
    }
    transfers.at_node(node, &mut |span, owner| {
        if let Some(lenders) = direct_lenders
            && !lenders.contains(&owner)
            && !transfers
                .unit
                .reference_owner_spans
                .contains(&(owner.start, owner.end))
        {
            return;
        }
        invalidations
            .entry(span)
            .or_default()
            .push(LenderInvalidation::Consume(owner));
    });
    if direct_lenders.is_none() {
        collect_aggregate_invalidations(transfers.package, transfers.unit, node, invalidations);
    }
    for child in &node.children {
        collect_invalidations(transfers, child, direct_lenders, invalidations, nested);
    }
}

fn collect_aggregate_invalidations(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    invalidations: &mut BTreeMap<Span, Vec<LenderInvalidation>>,
) {
    // Scope flow identifies the previous owner, not the new definition, and
    // excludes writes through a mutable reference and writes to projections.
    if let Some(&owner) = unit.flow_replacements.get(&node.span) {
        invalidations
            .entry(node.span)
            .or_default()
            .push(LenderInvalidation::Replace(owner));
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
            invalidations
                .entry(node.span)
                .or_default()
                .push(LenderInvalidation::Consume(owner));
        }
    }
    super::super::mutation::for_each_mutation_place(package, unit, node, |target| {
        let actor = super::root_name(target).and_then(|root| binding_identity_at(unit, root));
        if let Some(place) = lender_place(package, unit, target) {
            invalidations
                .entry(node.span)
                .or_default()
                .push(LenderInvalidation::Mutate { place, actor });
        }
    });
}

fn visit(
    transfers: &ownership::implicit_transfers::ImplicitTransfers<'_>,
    node: &SyntaxNode,
    direct_lenders: Option<&BTreeSet<Span>>,
) -> Result<(), SemanticFailure> {
    let (package, unit) = (transfers.package, transfers.unit);
    if is_function(node) {
        let mut invalidations = BTreeMap::new();
        let mut nested = Vec::new();
        for child in &node.children {
            collect_invalidations(
                transfers,
                child,
                direct_lenders,
                &mut invalidations,
                &mut nested,
            );
        }
        if (direct_lenders.is_none() || !invalidations.is_empty())
            && let Some(conflict) =
                Flow::aggregate_loan_conflict(package, unit, node, &invalidations)
        {
            let (span, owner, escapes) = match conflict {
                AggregateLoanConflict::Invalidation { span, owner } => (span, owner, false),
                AggregateLoanConflict::Escape { span, owner } => (span, owner, true),
            };
            let name = unit
                .binding_by_span(owner)
                .map_or("<unknown>", |binding| binding.name.as_str());
            return Err(if escapes {
                failure(
                    &unit.source,
                    "T0068",
                    format!(
                        "reference to local owner `{name}` cannot be stored outside its invocation"
                    ),
                    span,
                )
            } else {
                failure(
                    &unit.source,
                    "T0059",
                    format!(
                        "reference to owner `{name}` remains in use after this mutation, move, or replacement"
                    ),
                    span,
                )
            });
        }
        drop(invalidations);
        // Preserve enclosing-before-nested diagnostics without traversing
        // the whole function body a second time to rediscover nested bodies.
        for function in nested {
            visit(transfers, function, direct_lenders)?;
        }
        return Ok(());
    }
    for child in &node.children {
        visit(transfers, child, direct_lenders)?;
    }
    Ok(())
}

pub(in crate::semantics) fn validate(
    package: &SemanticPackage,
    unit: &SemanticUnit,
) -> Result<(), SemanticFailure> {
    let mut pending = false;
    let loan_carrier = unit.typed_bindings.iter().any(|binding| {
        let ty = match &binding.value_type {
            ValueType::Reference(item) | ValueType::MutableReference(item) => item.value_type_ref(),
            ValueType::Task(result, _) => {
                pending = true;
                result.value_type_ref()
            }
            ty => ty,
        };
        may_contain_loan(package, ty, false)
    });
    let aggregate = loan_carrier
        || pending
            && (package.aggregate_helper_loans().has_async_execution_loans
                || unit.typed_bindings.iter().any(|binding| {
                    let mut callable_borrows_input = false;
                    super::super::capabilities::walk_value_type(&binding.value_type, &mut |ty| {
                        if let ValueType::AsyncFunction(parameters, ..) = ty {
                            callable_borrows_input |= parameters.iter().any(|parameter| {
                                may_contain_loan(package, parameter.value_type_ref(), false)
                            });
                        }
                    });
                    callable_borrows_input
                }));
    // The implicit-argument inventory does not include owners observed
    // through an explicit `ref`. Those loans also need CFG liveness at moves.
    let direct_lenders = (!aggregate).then(|| {
        unit.reference_provenance
            .values()
            .map(|provenance| provenance.owner)
            .chain(
                unit.reference_assignment_provenance
                    .iter()
                    .map(|version| version.provenance.owner),
            )
            .collect::<BTreeSet<_>>()
    });
    if direct_lenders.as_ref().is_some_and(BTreeSet::is_empty)
        && unit.reference_owner_spans.is_empty()
    {
        return Ok(());
    }
    visit(
        &ownership::implicit_transfers::ImplicitTransfers::new(package, unit),
        &unit.tree.root,
        direct_lenders.as_ref(),
    )
}
