use super::{
    BTreeMap, BTreeSet, InvocationMode, ReferenceAuthority, ReferenceProjection,
    ReferenceProvenance, SemanticPackage, SemanticUnit, Span, SyntaxKind, SyntaxNode, node_text,
    reference_paths_overlap, typed_member_call,
};

use super::implicit_transfers::ImplicitTransfers;

pub(super) fn owner_place_path(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    owner: Span,
    provenances: &BTreeMap<(usize, usize), ReferenceProvenance>,
) -> Option<Vec<ReferenceProjection>> {
    match node.kind {
        SyntaxKind::Name => {
            let declaration = root_place_binding(package, unit, node)?;
            if declaration == owner {
                return Some(Vec::new());
            }
            let provenance = provenances.get(&(declaration.start, declaration.end))?;
            (provenance.owner == owner).then(|| provenance.path.clone())
        }
        SyntaxKind::GroupExpression => node
            .children
            .first()
            .and_then(|child| owner_place_path(package, unit, child, owner, provenances)),
        SyntaxKind::UnaryExpression
            if matches!(
                super::unary_operator_text(unit, node).as_deref(),
                Some("ref" | "mutable ref" | "shared ref")
            ) =>
        {
            node.children
                .last()
                .and_then(|child| owner_place_path(package, unit, child, owner, provenances))
        }
        SyntaxKind::MemberExpression => {
            let [receiver, member] = node.children.as_slice() else {
                return None;
            };
            let mut path = owner_place_path(package, unit, receiver, owner, provenances)?;
            path.push(ReferenceProjection::Field(
                node_text(&unit.source, member).to_owned(),
            ));
            Some(path)
        }
        SyntaxKind::IndexExpression => {
            let [receiver, _] = node.children.as_slice() else {
                return None;
            };
            let mut path = owner_place_path(package, unit, receiver, owner, provenances)?;
            path.push(ReferenceProjection::Element);
            Some(path)
        }
        _ => None,
    }
}

pub(super) fn root_place_binding(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    mut node: &SyntaxNode,
) -> Option<Span> {
    loop {
        match node.kind {
            SyntaxKind::MemberExpression
            | SyntaxKind::IndexExpression
            | SyntaxKind::GroupExpression => node = node.children.first()?,
            SyntaxKind::Name => {
                if let Some(origins) =
                    unit.flow_read_bindings
                        .get(&(node.span.file, node.span.start, node.span.end))
                    && origins.len() == 1
                    && let Some(origin) = origins.first()
                    && unit
                        .typed_bindings
                        .iter()
                        .any(|binding| binding.span == *origin)
                {
                    return Some(*origin);
                }
                return super::binding_at(unit, node)
                    .map(|binding| binding.span)
                    .or_else(|| {
                        package
                            .resolve_name_at(unit, node.span.start, node_text(&unit.source, node))
                            .and_then(|symbol| symbol.declaration_span)
                    });
            }
            _ => return None,
        }
    }
}

pub(super) fn reference_descends_from(
    mut reference: Span,
    ancestor: Span,
    provenances: &BTreeMap<(usize, usize), ReferenceProvenance>,
) -> bool {
    // A chain cannot contain more distinct parents than the provenance graph.
    for _ in 0..=provenances.len() {
        if reference == ancestor {
            return true;
        }
        let Some(parent) = provenances
            .get(&(reference.start, reference.end))
            .and_then(|provenance| provenance.parent_observer)
        else {
            return false;
        };
        reference = parent;
    }
    false
}

#[derive(Clone, Copy)]
pub(super) struct OwnerAccessWindow<'a> {
    pub(super) owner: Span,
    pub(super) borrowed_path: &'a [ReferenceProjection],
    pub(super) observer: Span,
    pub(super) provenances: &'a BTreeMap<(usize, usize), ReferenceProvenance>,
    pub(super) writes_only: bool,
    pub(super) transfers: Option<&'a ImplicitTransfers<'a>>,
    pub(super) start: usize,
    pub(super) end: usize,
}

pub(super) fn first_owner_access_between(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    window: OwnerAccessWindow<'_>,
) -> Option<Span> {
    if node.span.end <= window.start || node.span.start >= window.end {
        return None;
    }
    if node.kind == SyntaxKind::AnonymousFunction
        && super::callable_captures::conflicts_with_window(package, unit, node, window)
    {
        return Some(node.span);
    }
    let mut end = window.end;
    let through_reference = |expression: &SyntaxNode| {
        root_place_binding(package, unit, expression)
            .is_some_and(|root| reference_descends_from(root, window.observer, window.provenances))
    };
    let overlaps_owner = |expression: &SyntaxNode| {
        !through_reference(expression)
            && owner_place_path(package, unit, expression, window.owner, window.provenances)
                .is_some_and(|path| reference_paths_overlap(window.borrowed_path, &path))
    };
    if let Some(conflict) = window.transfer_conflict(unit, node, overlaps_owner) {
        return Some(conflict);
    }
    if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
    {
        if let Some((receiver, ty, member)) = typed_member_call(unit, callee) {
            if through_reference(receiver) {
                end = end.max(node.span.end);
            } else if {
                let mode = super::super::diagnostics::member_invocation_mode_at(
                    package, unit, receiver, &ty, &member,
                );
                mode == InvocationMode::Mutable
                    || window.transfers.is_some() && mode == InvocationMode::Consuming
            } && overlaps_owner(receiver)
            {
                return Some(receiver.span);
            }
        }
        if let Some(loans) = super::argument_loans(package, unit, node, callee, arguments) {
            for (argument, loan) in loans {
                if loan.is_some() && through_reference(argument) {
                    end = end.max(node.span.end);
                } else if loan == Some(ReferenceAuthority::Exclusive) && overlaps_owner(argument) {
                    return Some(argument.span);
                }
            }
        }
    }
    if node.kind == SyntaxKind::Assignment
        && let Some(target) = node.children.first()
    {
        if through_reference(target) {
            end = end.max(node.span.end);
        } else if overlaps_owner(target) {
            return Some(target.span);
        }
        return node.children.iter().skip(1).find_map(|child| {
            first_owner_access_between(package, unit, child, OwnerAccessWindow { end, ..window })
        });
    }
    if let Some(path) = owner_place_path(package, unit, node, window.owner, window.provenances) {
        if through_reference(node) {
            return None;
        }
        return (!window.writes_only && reference_paths_overlap(window.borrowed_path, &path))
            .then_some(node.span);
    }
    let nested = OwnerAccessWindow { end, ..window };
    nested
        .children(node)
        .iter()
        .find_map(|child| first_owner_access_between(package, unit, child, nested))
}

impl OwnerAccessWindow<'_> {
    fn transfer_conflict(
        self,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        overlaps_owner: impl Fn(&SyntaxNode) -> bool,
    ) -> Option<Span> {
        let mut conflict = None;
        self.transfers?.at_node(node, &mut |site, owner| {
            if owner == self.owner {
                conflict = Some(site);
            }
        });
        if conflict.is_none()
            && node.kind == SyntaxKind::UnaryExpression
            && matches!(
                super::unary_operator_text(unit, node).as_deref(),
                Some("move" | "mutable ref")
            )
            && let Some(operand) = node
                .children
                .last()
                .filter(|operand| overlaps_owner(operand))
        {
            return Some(operand.span);
        }
        conflict
    }

    fn children(self, node: &SyntaxNode) -> &[SyntaxNode] {
        match node.kind {
            SyntaxKind::ForStatement
                if node.children.first().is_some_and(|target| {
                    target.span.file == self.observer.file
                        && target.span.start <= self.observer.start
                        && self.observer.end <= target.span.end
                }) =>
            {
                // The collection expression acquires the iterator loan; it is not
                // an independent owner access after the element binding exists.
                &node.children[2..]
            }
            SyntaxKind::Block => {
                let children = &node.children;
                let start = children.partition_point(|child| child.span.end <= self.start);
                let stop =
                    children[start..].partition_point(|child| child.span.start < self.end) + start;
                &children[start..stop]
            }
            SyntaxKind::Argument => &node.children[node.children.len().saturating_sub(1)..],
            SyntaxKind::MemberExpression => &node.children[..node.children.len().min(1)],
            _ => &node.children,
        }
    }
}

pub(super) fn iteration_loan_end(node: &SyntaxNode, observer: Span) -> Option<usize> {
    if node.span.file != observer.file
        || node.span.start > observer.start
        || node.span.end < observer.end
    {
        return None;
    }
    if node.kind == SyntaxKind::ForStatement
        && node.children.first().is_some_and(|target| {
            target.span.start <= observer.start && observer.end <= target.span.end
        })
    {
        // The iterator retains its collection borrow even if the element is
        // unused or its final read occurs before the end of the body.
        return Some(node.span.end);
    }
    if node.kind == SyntaxKind::Block {
        let index = node
            .children
            .partition_point(|child| child.span.end < observer.end);
        return iteration_loan_end(node.children.get(index)?, observer);
    }
    node.children
        .iter()
        .find_map(|child| iteration_loan_end(child, observer))
}

pub(super) fn has_exclusive_lineage(
    provenance: &ReferenceProvenance,
    provenances: &BTreeMap<(usize, usize), ReferenceProvenance>,
) -> bool {
    let mut current = provenance;
    let mut visited = BTreeSet::new();
    loop {
        if current.authority == ReferenceAuthority::Exclusive {
            return true;
        }
        let Some(parent) = current.parent_observer else {
            return false;
        };
        if !visited.insert(parent) {
            return false;
        }
        let Some(parent) = provenances.get(&(parent.start, parent.end)) else {
            return false;
        };
        current = parent;
    }
}

pub(super) fn validate_borrowed_access(
    package: &SemanticPackage,
    unit: &SemanticUnit,
) -> Result<(), super::SemanticFailure> {
    BorrowedAccess {
        package,
        unit,
        transfers: std::cell::OnceCell::new(),
        active: Vec::new(),
    }
    .visit(&unit.tree.root)
}

struct BorrowedAccess<'a> {
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    transfers: std::cell::OnceCell<ImplicitTransfers<'a>>,
    active: Vec<(Span, Vec<ReferenceProjection>, ReferenceAuthority)>,
}

impl BorrowedAccess<'_> {
    fn visit(&mut self, node: &SyntaxNode) -> Result<(), super::SemanticFailure> {
        if node.kind == SyntaxKind::ForStatement {
            validate_shared_iteration_access(self.package, self.unit, node, &self.transfers)?;
        }
        if node.kind == SyntaxKind::CallExpression
            && let [callee, arguments] = node.children.as_slice()
        {
            self.visit(callee)?;
            if self.active.is_empty()
                && (arguments.children.is_empty()
                    || (arguments.children.len() == 1 && callee.kind == SyntaxKind::Name))
            {
                return self.visit(arguments);
            }
            return self.visit_arguments(node, callee, arguments);
        }
        // Forming a closure does not execute its body. Capture conflicts are
        // validated separately against the callable's actual lifetime.
        let enclosing = (node.kind == SyntaxKind::AnonymousFunction && !self.active.is_empty())
            .then(|| std::mem::take(&mut self.active));
        for child in &node.children {
            self.visit(child)?;
        }
        if !self.active.is_empty() {
            if node.kind == SyntaxKind::UnaryExpression
                && node.unary_operator_text(self.unit.source.text()) == Some("move")
                && let Some(place) = node.children.last()
            {
                self.access(place, true, None)?;
            } else {
                let mut result = Ok(());
                super::super::mutation::for_each_mutation_place(
                    self.package,
                    self.unit,
                    node,
                    |place| {
                        if result.is_ok() {
                            result = self.access(place, true, None);
                        }
                    },
                );
                result?;
            }
        }
        if let Some(enclosing) = enclosing {
            self.active = enclosing;
        }
        Ok(())
    }

    fn visit_arguments(
        &mut self,
        call: &SyntaxNode,
        callee: &SyntaxNode,
        arguments: &SyntaxNode,
    ) -> Result<(), super::SemanticFailure> {
        let outer = self.active.len();
        let count = arguments.children.len();
        let loans = super::argument_loans(self.package, self.unit, call, callee, arguments);
        // Builtin lookups take their live receiver after evaluating selectors;
        // only an invocation with a borrowed receiver reserves its place.
        let reserve = loans.is_some() && count != 0;
        if (outer != 0 || reserve)
            && let Some((receiver, ty, member)) = typed_member_call(self.unit, callee)
        {
            let family = member
                .split_once('.')
                .map_or(member.as_str(), |(name, _)| name);
            let mode = super::super::diagnostics::member_invocation_mode_at(
                self.package,
                self.unit,
                receiver,
                &ty,
                family,
            );
            if mode == InvocationMode::Consuming {
                if outer != 0
                    && super::implicit_transfers::consumes_receiver(self.package, self.unit, &ty)
                {
                    self.access(receiver, true, None)?;
                }
            } else {
                // A mutable receiver permits completed reads during staging,
                // but no nested operation may invalidate the selected place.
                self.access(
                    receiver,
                    mode == InvocationMode::Mutable,
                    reserve.then_some(ReferenceAuthority::ReadOnly),
                )?;
            }
        }
        if let Some(loans) = loans {
            for (index, (value, loan)) in loans.enumerate() {
                self.visit(value)?;
                if let Some(authority) = loan
                    && !self
                        .unit
                        .borrows_temporary(super::ungrouped_expression(value).span)
                {
                    self.access(
                        value,
                        authority == ReferenceAuthority::Exclusive,
                        (index + 1 < count).then_some(authority),
                    )?;
                }
            }
        } else {
            self.visit(arguments)?;
        }
        self.active.truncate(outer);
        Ok(())
    }

    fn access(
        &mut self,
        place: &SyntaxNode,
        exclusive: bool,
        retain: Option<ReferenceAuthority>,
    ) -> Result<(), super::SemanticFailure> {
        if (!self.active.is_empty() || retain.is_some())
            && let Some((owner, path)) =
                super::super::calls::call_reference_origin(self.package, self.unit, place)
            && !self
                .package
                .reference_owner_uses_shared_storage(self.unit, owner)
        {
            if self.active.iter().any(|(root, earlier, authority)| {
                owner == *root
                    && (exclusive || *authority == ReferenceAuthority::Exclusive)
                    && reference_paths_overlap(&path, earlier)
            }) {
                return Err(super::failure(
                    &self.unit.source,
                    "T0149",
                    "cannot access this place while an earlier argument or receiver holds a conflicting borrow",
                    place.span,
                ));
            }
            if let Some(authority) = retain {
                self.active.push((owner, path, authority));
            }
        }
        Ok(())
    }
}

fn validate_shared_iteration_access<'a>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    node: &SyntaxNode,
    transfers: &std::cell::OnceCell<ImplicitTransfers<'a>>,
) -> Result<(), super::SemanticFailure> {
    if let [target, collection, body] = node.children.as_slice()
        && target.kind == SyntaxKind::ForTarget
    {
        let implicit = super::infer_value_type(unit, collection, &unit.typed_bindings)?
            .is_some_and(|ty| {
                super::super::collections::implicitly_borrows_iteration(package, &ty)
            });
        let provenance = if implicit {
            if super::observation_needs_guard(package, unit, collection) {
                return Err(super::failure(
                    &unit.source,
                    "T0135",
                    "resource iteration cannot keep a shared storage guard across the loop body",
                    collection.span,
                ));
            }
            target.children.first().and_then(|name| {
                let mut origin = unit
                    .reference_provenance
                    .get(&(name.span.start, name.span.end))?
                    .clone();
                // The binding observes one item; the iterator loans its source.
                let _ = origin.path.pop();
                Some(origin)
            })
        } else if collection.kind == SyntaxKind::UnaryExpression
            && super::unary_operator_text(unit, collection).as_deref() == Some("ref")
        {
            super::expression_provenance(
                package,
                unit,
                collection,
                &unit.reference_provenance,
                &unit.reference_return_lenders,
            )
        } else {
            None
        };
        if let Some(provenance) = provenance
            && let Some(conflict) = first_owner_access_between(
                package,
                unit,
                body,
                OwnerAccessWindow {
                    owner: provenance.owner,
                    borrowed_path: &provenance.path,
                    // The iterator, not its item's last use, keeps the loan live.
                    observer: collection.span,
                    provenances: &unit.reference_provenance,
                    writes_only: true,
                    transfers: implicit
                        .then(|| transfers.get_or_init(|| ImplicitTransfers::new(package, unit))),
                    start: body.span.start,
                    end: body.span.end,
                },
            )
        {
            return Err(super::failure(
                &unit.source,
                "T0059",
                "cannot invalidate a collection while its shared reference iterator is live",
                conflict,
            ));
        }
    }
    Ok(())
}
