//! Separate discarded receiver storage from the lifetime of its successor.
use super::super::prelude::*;
use crate::{
    Span,
    checked_program::{
        CheckedStmt,
        stmt::{CheckedBlock, StmtKind},
    },
    semantics::{
        HelperLoanInput, binding_span_is_mutated_in, empty_collection_identity, has_explicit_loans,
        ungrouped_expression,
    },
};

fn empty_construction(node: &SyntaxNode) -> bool {
    let node = ungrouped_expression(node);
    matches!(node.children.as_slice(), [callee, arguments]
        if node.kind == SyntaxKind::CallExpression
            && callee.kind == SyntaxKind::ConstructionExpression
            && arguments.children.is_empty())
}

// Follow only unconditional edges. A possible reset is not a storage kill.
fn whole_store(mut statement: CheckedStmt<'_>) -> Option<(&SyntaxNode, &SyntaxNode)> {
    loop {
        match statement.kind {
            StmtKind::Assign { place, value } => return Some((place.syntax, value)),
            StmtKind::Bind(binding) if !binding.declared_global => {
                return Some((binding.name, binding.initializer?));
            }
            StmtKind::If(branch) => {
                let (None, body) = branch.reachable_branches().next()? else {
                    return None;
                };
                let mut statements = body.statements();
                statement = statements.next()?;
                if statements.next().is_some() {
                    return None;
                }
            }
            _ => return None,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct BranchInitializer {
    pub(super) statement: Span,
    pub(super) target: Span,
    // Keep an independent prefix for earlier observers. If the only other
    // observer is a sibling, build it there instead of allocating twice.
    pub(super) observer: Observation,
}

#[derive(Clone, Copy, Default)]
pub(super) enum Observation {
    #[default]
    None,
    Sibling(Span),
    Original,
}

impl Observation {
    fn include(&mut self, path: Option<Span>) {
        *self = match (*self, path) {
            (Self::None, Some(body)) => Self::Sibling(body),
            (Self::Sibling(prior), Some(body)) if prior == body => *self,
            _ => Self::Original,
        };
    }
}

fn encloses(outer: Span, inner: Span) -> bool {
    outer.file == inner.file && outer.start <= inner.start && inner.end <= outer.end
}

// A retained handle may still be observed on either path, but it must not
// escape the fork or expose mutations through a reconstructed cell.
fn observes_value(
    emitter: &Emitter<'_>,
    node: &SyntaxNode,
    read: Span,
    prefix: &[SyntaxNode],
    branch: &SyntaxNode,
) -> bool {
    if node.kind == SyntaxKind::AnonymousFunction
        || (node.kind == SyntaxKind::Assignment
            && node
                .children
                .first()
                .is_some_and(|place| encloses(place.span, read)))
    {
        return false;
    }
    if node.kind == SyntaxKind::CallExpression
        && let [callee, args] = node.children.as_slice()
        && callee.kind == SyntaxKind::Name
        && let Some(contract) =
            emitter.contract_for_call(callee, crate::syntax::call_is_unsafe(node))
        && match (args.children.as_slice(), contract.parameters.as_slice()) {
            ([arg], [parameter]) if matches!(parameter.value_type, Some(ValueType::List(_))) => {
                !parameter.mutable
                    && !parameter.variadic
                    && matches!(contract.return_type, Some(ValueType::Scalar(_)))
                    && ungrouped_expression(arg.children.last().unwrap_or(arg)).span == read
            }
            _ => {
                emitter.unit.checked_native_call_at(node.span).is_none()
                    && emitter.observes_shared_list(contract, args, read, prefix, branch)
            }
        }
    {
        return true;
    }
    if matches!(
        node.kind,
        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression
    ) && node
        .children
        .first()
        .is_some_and(|receiver| ungrouped_expression(receiver).span == read)
        && matches!(
            emitter.value_type(node),
            Some(ValueType::Scalar(_) | ValueType::Reference(_))
        )
    {
        return true;
    }
    node.children
        .iter()
        .find(|child| encloses(child.span, read))
        .is_some_and(|child| observes_value(emitter, child, read, prefix, branch))
}

impl<'unit> Emitter<'unit> {
    /// A pre-fork invariant cell can tie an otherwise finished observation
    /// to the lifetime of a different arm's receiver. Give the storing path
    /// its own borrow origin, preserving evaluation of all user expressions.
    pub(super) fn plan_branch_initializers(&mut self, block: CheckedBlock<'_>) {
        let nodes = &block.syntax().children;
        for (index, node) in nodes.iter().enumerate() {
            if index == 0 || node.kind != SyntaxKind::IfStatement {
                continue;
            }
            let StmtKind::If(branch) = CheckedStmt::new(node, self.unit).kind else {
                continue;
            };
            for (condition, arm) in branch.reachable_branches() {
                self.plan_arm_writers(&nodes[..index], node, arm, arm);
                if condition.is_none() {
                    break;
                }
            }
        }
    }

    // A nested writer still belongs to the outer arm. Rebuild the prefix
    // once at that arm's entry, before any intervening reads or mutations.
    fn plan_arm_writers<'a>(
        &mut self,
        before: &'a [SyntaxNode],
        branch: &SyntaxNode,
        arm: CheckedBlock<'a>,
        block: CheckedBlock<'a>,
    ) {
        for writer in block.statements() {
            if let StmtKind::If(nested) = writer.kind {
                for (condition, body) in nested.reachable_branches() {
                    self.plan_arm_writers(before, branch, arm, body);
                    if condition.is_none() {
                        break;
                    }
                }
            } else if let StmtKind::Call { arguments, .. } = writer.kind
                && self.loan_writer(writer).is_some()
            {
                for argument in &arguments.children {
                    let value = argument.children.last().unwrap_or(argument);
                    let base = self.branch_initializers.len();
                    if self.plan_borrow_chain(before, branch, arm, value).is_some() {
                        self.branch_initializers[base..].reverse();
                    } else {
                        self.branch_initializers.truncate(base);
                    }
                }
            }
        }
    }

    fn singleton_list_item<'a>(&self, value: &'a SyntaxNode) -> Option<&'a SyntaxNode> {
        let [callee, args] = value.children.as_slice() else {
            return None;
        };
        let [item] = args.children.as_slice() else {
            return None;
        };
        (value.kind == SyntaxKind::CallExpression
            && matches!(
                empty_collection_identity(self.unit, callee, &self.unit.typed_bindings),
                Some("list" | "/core/collections::list")
            ))
        .then(|| item.children.last().unwrap_or(item))
    }

    // Rebuild only straight-line builtin appends of stable, single-definition
    // references. A different lender needs its own branch-local borrow: using
    // the old one can reconnect the new cell to the pre-fork lifetime.
    fn plan_list_appends(
        &mut self,
        prefix: &[SyntaxNode],
        branch: &SyntaxNode,
        target: Span,
        init: &SyntaxNode,
        mut updates: Vec<&SyntaxNode>,
    ) -> Option<bool> {
        let original = self
            .local_typed_binding(self.singleton_list_item(init)?)?
            .span;
        let mut consumed = false;
        // Plans are reversed before emission. Put every new borrow before
        // every append, even when several appends use the same binding.
        updates.sort_unstable_by_key(|site| site.span.start);
        self.branch_initializers
            .extend(updates.iter().rev().map(|site| BranchInitializer {
                target,
                statement: site.span,
                observer: Observation::Original,
            }));
        let base = self.branch_initializers.len();
        for site in updates {
            let argument = &site.children[1].children[0];
            let value = ungrouped_expression(argument.children.last().unwrap_or(argument));
            if value.kind != SyntaxKind::Name {
                return None;
            }
            let binding = self.local_typed_binding(value)?;
            let span = binding.span;
            if span == original
                || self.branch_initializers[base..]
                    .iter()
                    .any(|step| step.statement == span)
            {
                continue;
            }
            if !matches!(binding.value_type, ValueType::Reference(_))
                || !self.active_function_bindings.contains(&span)
                || !crate::semantics::binding_reads_confined(self.package, span, |_| true)
            {
                return None;
            }
            let index = prefix.iter().rposition(|node| node.span == span)?;
            let (_, init) = whole_store(CheckedStmt::new(&prefix[index], self.unit))?;
            let owner =
                self.stable_loan_origin(ungrouped_expression(init), &prefix[index + 1..], branch)?;
            consumed |= self.initializer_consumes_binding(branch, owner);
            self.branch_initializers.push(BranchInitializer {
                target,
                statement: span,
                observer: Observation::Original,
            });
        }
        Some(consumed)
    }

    // Check writes only over the interval crossed by the initializer. A
    // previous assignment establishes the value being borrowed; it cannot
    // invalidate that borrow. Writes in sibling bodies are disjoint.
    fn stable_loan_origin(
        &self,
        loan: &SyntaxNode,
        intervening: &[SyntaxNode],
        branch: &SyntaxNode,
    ) -> Option<Span> {
        if loan.unary_operator_text(self.unit.source.text()) != Some("ref") {
            return None;
        }
        let owner = loan.children.last()?;
        if owner.kind != SyntaxKind::Name {
            return None;
        }
        let binding = self.local_typed_binding(owner)?;
        if self.reference_backed(binding) {
            return None;
        }
        if binding_span_is_mutated(
            self.package,
            self.unit,
            binding.span,
            true,
            ClosureWrites::Include,
        ) {
            let writes = |node: &SyntaxNode| {
                binding_span_is_mutated_in(
                    self.package,
                    self.unit,
                    node,
                    binding.span,
                    true,
                    ClosureWrites::Include,
                )
            };
            let StmtKind::If(checked) = CheckedStmt::new(branch, self.unit).kind else {
                return None;
            };
            if intervening.iter().any(writes)
                || checked
                    .reachable_branches()
                    .filter_map(|(condition, _)| condition)
                    .any(writes)
            {
                return None;
            }
        }
        Some(binding.span)
    }

    fn plan_borrow_chain<'a>(
        &mut self,
        mut before: &'a [SyntaxNode],
        branch: &SyntaxNode,
        arm: CheckedBlock<'_>,
        argument: &'a SyntaxNode,
    ) -> Option<()> {
        let target = arm.syntax().span;
        let mut region = target;
        let prefix = before;
        let mut observer = Observation::None;
        let mut appended_owner_consumed = false;
        let mut input = argument;
        loop {
            if input.kind != SyntaxKind::Name {
                return None;
            }
            let carrier = self.local_typed_binding(input)?;
            let span = carrier.span;
            if self
                .branch_initializers
                .iter()
                .any(|planned| planned.statement == span)
                || !self.active_function_bindings.contains(&span)
                || !has_explicit_loans(&carrier.value_type, &|_| false)
            {
                return None;
            }
            let index = before.iter().rposition(|node| node.span == span)?;
            let (_, init) = whole_store(CheckedStmt::new(&before[index], self.unit))?;
            let mut updates = Vec::new();
            if !crate::semantics::binding_reads_confined(self.package, span, |read| {
                if encloses(region, read) || encloses(target, read) {
                    return true;
                }
                if read.end > branch.span.end {
                    return false;
                }
                let StmtKind::If(checked) = CheckedStmt::new(branch, self.unit).kind else {
                    return false;
                };
                let sibling = checked
                    .reachable_branches()
                    .map(|(_, block)| block.syntax().span)
                    .find(|&body| encloses(body, read));
                let site = if encloses(branch.span, read) {
                    branch
                } else {
                    let Some(site) = prefix.iter().find(|node| encloses(node.span, read)) else {
                        return false;
                    };
                    site
                };
                if sibling.is_none()
                    && !matches!(carrier.value_type, ValueType::Reference(_))
                    && !observes_value(self, site, read, prefix, branch)
                {
                    if self.list_append_binding(site) != Some(span) {
                        return false;
                    }
                    updates.push(site);
                }
                observer.include(sibling);
                true
            }) {
                return None;
            }
            let value = ungrouped_expression(init);
            if !updates.is_empty() {
                appended_owner_consumed |=
                    self.plan_list_appends(prefix, branch, target, value, updates)?;
            }
            self.branch_initializers.push(BranchInitializer {
                target,
                statement: span,
                observer,
            });
            input = match value.unary_operator_text(self.unit.source.text()) {
                Some("ref") => {
                    let owner = self.stable_loan_origin(value, &prefix[index + 1..], branch)?;
                    return (matches!(observer, Observation::None)
                        || appended_owner_consumed
                        || self.initializer_consumes_binding(branch, owner))
                    .then_some(());
                }
                Some("shared ref") => value.children.last()?,
                _ => self.singleton_list_item(value)?,
            };
            region = span;
            before = &before[..index];
        }
    }

    // An ordinary helper may return a fresh instance. Check its actual return,
    // not just the result type: a populated holder is not interchangeable.
    fn starts_empty(&self, initial: &SyntaxNode) -> bool {
        if empty_construction(initial) {
            return true;
        }
        let [callee, _] = initial.children.as_slice() else {
            return false;
        };
        if initial.kind != SyntaxKind::CallExpression || callee.kind != SyntaxKind::Name {
            return false;
        }
        let Some(contract) = self.contract_for_call(callee, crate::syntax::call_is_unsafe(initial))
        else {
            return false;
        };
        let Some(unit) = self
            .package
            .units
            .iter()
            .find(|unit| unit.source.id() == contract.span.file)
        else {
            return false;
        };
        let Some(body) = find_node_by_span(&unit.tree.root, contract.span).and_then(|node| {
            node.children
                .iter()
                .find(|child| child.kind == SyntaxKind::Block)
        }) else {
            return false;
        };
        let mut statements = CheckedBlock::new(body, unit).statements();
        matches!(statements.next().map(|statement| statement.kind), Some(StmtKind::Return(Some(value))) if empty_construction(value))
            && statements.next().is_none()
    }

    // All writes between initialization and the loan must be accounted for.
    // In a loop, a later write could also reach the next iteration.
    fn unchanged_on_entry(
        &self,
        node: &SyntaxNode,
        binding: Span,
        start: usize,
        end: usize,
        repeated: bool,
    ) -> bool {
        if node.span.end <= binding.end || (node.span.start >= start && node.span.end <= end) {
            return true;
        }
        if node.span.start >= end && !repeated {
            return true;
        }
        if node.span.start >= binding.end && (node.span.end <= start || node.span.start >= end) {
            return !binding_span_is_mutated_in(
                self.package,
                self.unit,
                node,
                binding,
                true,
                ClosureWrites::Include,
            );
        }
        let repeated = repeated
            || (node.span.start >= binding.end
                && matches!(
                    node.kind,
                    SyntaxKind::WhileStatement | SyntaxKind::ForStatement
                ));
        node.children
            .iter()
            .all(|child| self.unchanged_on_entry(child, binding, start, end, repeated))
    }

    fn loan_writer(&self, writer: CheckedStmt<'_>) -> Option<&'unit TypedBinding> {
        let StmtKind::Call { callee, .. } = writer.kind else {
            return None;
        };
        let [receiver, _] = callee.children.as_slice() else {
            return None;
        };
        if callee.kind != SyntaxKind::MemberExpression || receiver.kind != SyntaxKind::Name {
            return None;
        }
        let identity = *self.unit.flow_binding_ids.get(&(
            receiver.span.file,
            receiver.span.start,
            receiver.span.end,
        ))?;
        let binding = self
            .unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == identity)?;
        let ValueType::Object(object) = &binding.value_type else {
            return None;
        };
        if !has_explicit_loans(&binding.value_type, &|_| false)
            || !self.active_function_bindings.contains(&identity)
            || self.binding_may_be_unassigned(binding)
            || self.binding_is_reference_owner(binding)
            || self.reference_backed(binding)
        {
            return None;
        }
        let contract =
            self.contract_for_call(callee, crate::syntax::call_is_unsafe(writer.syntax))?;
        if contract.written_invocation_mode != InvocationMode::Mutable
            || !self
                .package
                .aggregate_dispatch_loan_summary(object, contract.span)?
                .receiver_stores()?
                .iter()
                .any(|input| matches!(input, HelperLoanInput::Parameter(_)))
        {
            return None;
        }
        Some(binding)
    }

    /// The receiver starts and ends empty. Use the fresh, inert storage for
    /// the intervening writes and keep the original empty value for the join.
    /// This gives the discarded shared cells an independent invariant lifetime
    /// without cloning a lender, replaying a helper or changing control flow.
    pub(super) fn emit_discarded_loan(
        &mut self,
        writer: CheckedStmt<'_>,
        rest: &[SyntaxNode],
    ) -> Option<usize> {
        if rest.is_empty() {
            return None;
        }
        let binding = self.loan_writer(writer)?;
        let identity = binding.span;
        let ty = self.flow_binding_type(binding);
        let ValueType::Object(object) = &ty else {
            return None;
        };
        let (index, replacement, fresh) = rest.iter().enumerate().find_map(|(index, node)| {
            let (target, value) = whole_store(CheckedStmt::new(node, self.unit))?;
            (target.kind == SyntaxKind::Name
                && self.local_binding_identity(target) == Some(identity))
            .then_some((index, node, value))
        })?;
        if !empty_construction(fresh)
            || self.value_type(fresh).as_ref() != Some(&ty)
            || !self.inert_initial_holder(object)
        {
            return None;
        }
        let declaration = find_node_by_span(&self.unit.tree.root, identity)?;
        if !matches!(
            declaration.kind,
            SyntaxKind::Assignment | SyntaxKind::Binding
        ) {
            return None;
        }
        let (_, initial) = whole_store(CheckedStmt::new(declaration, self.unit))?;
        if self.value_type(initial).as_ref() != Some(&ty)
            || !self.starts_empty(initial)
            || !self.unchanged_on_entry(
                &self.unit.tree.root,
                identity,
                writer.original.span.start,
                replacement.span.end,
                false,
            )
            || self.initializer_consumes_binding(writer.syntax, identity)
            || self.branch_initializers.iter().any(|plan| {
                writer.original.span.end <= plan.statement.start
                    && plan.statement.end <= replacement.span.start
            })
            || rest[..index].iter().any(|node| {
                !matches!(
                    CheckedStmt::new(node, self.unit).kind,
                    StmtKind::Call { .. } | StmtKind::Bind(_) | StmtKind::Assign { .. }
                ) || self.initializer_consumes_binding(node, identity)
            })
        {
            return None;
        }
        let name = self.binding_storage_name(binding);
        let fresh = Self::unwrapped_expression(self.expression_as(fresh, ty));
        self.line(&format!("{name} = {{"));
        self.indent += 1;
        self.line(&format!("let __terrane_empty = {name};"));
        self.line(&format!("let mut {name} = {fresh};"));
        self.statement(writer);
        for node in &rest[..index] {
            self.statement(CheckedStmt::new(node, self.unit));
        }
        self.debug_point(replacement, "user");
        self.line(&format!("drop({name});"));
        self.line("__terrane_empty");
        self.indent -= 1;
        self.line("};");
        self.emit_callable_drops_after(replacement);
        Some(index + 1)
    }

    // An observed destination is never reconstructed. Its intermediate
    // owners need ordinary fields and no custom lifecycle, not empty lists.
    pub(super) fn plain_holder(
        &self,
        identity: &ObjectIdentity,
    ) -> Option<(&SemanticUnit, &DescriptorContract)> {
        let class = self
            .package
            .find_nominal_descriptor(identity, |descriptor| {
                descriptor.kind == ObjectKind::Class
                    && descriptor.builtin.is_none()
                    && descriptor.base.is_none()
                    && !descriptor.resource_owning
            })?;
        if identity.native_projection.is_some() {
            return None;
        }
        let unit = self
            .package
            .units
            .iter()
            .find(|unit| unit.source.id() == class.span.file)?;
        (!effective_object_methods(unit, class)
            .iter()
            .any(|method| matches!(method.name.as_str(), "construct" | "destruct")))
        .then_some((unit, class))
    }

    fn inert_initial_holder(&self, identity: &ObjectIdentity) -> bool {
        let Some((unit, class)) = self.plain_holder(identity) else {
            return false;
        };
        class
            .fields
            .iter()
            .filter(|field| !field.is_static)
            .all(|field| {
                !field.required
                    && matches!(field.value_type, ValueType::List(_))
                    && field.initializer_span.is_none_or(|span| {
                        find_node_by_span(&unit.tree.root, span)
                            .and_then(|initializer| {
                                empty_collection_identity(
                                    unit,
                                    ungrouped_expression(initializer),
                                    &unit.typed_bindings,
                                )
                            })
                            .is_some_and(|identity| {
                                matches!(identity, "list" | "/core/collections::list")
                            })
                    })
            })
    }
}
