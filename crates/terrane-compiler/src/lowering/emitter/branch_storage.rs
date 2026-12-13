//! Separate discarded receiver storage from the lifetime of its successor.
use super::super::prelude::*;
use crate::{
    Span,
    checked_program::{
        CheckedStmt,
        stmt::{CheckedBlock, StmtKind},
    },
    semantics::{
        HelperLoanInput, binding_span_is_mutated_in, binding_storage_is_written_in,
        class_has_concrete_field_loans, empty_collection_identity, has_explicit_loans,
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

struct DiscardedLoan<'a> {
    reset: usize,
    fresh: &'a SyntaxNode,
    ty: ValueType,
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
        if nodes
            .iter()
            .any(|node| node.kind == SyntaxKind::IfStatement)
        {
            self.plan_view_lengths(nodes);
        }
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
        let nodes = &block.syntax().children;
        let last_fork = nodes
            .iter()
            .rposition(|node| node.kind == SyntaxKind::IfStatement);
        let mut discarded_through = 0;
        // Once a writer's isolation is uncertain, a later writer in the same
        // straight-line run could be emitted inside its discard block.
        let mut uncertain_discard = false;
        for (index, writer) in block.statements().enumerate() {
            if !matches!(
                writer.kind,
                StmtKind::Call { .. } | StmtKind::Bind(_) | StmtKind::Assign { .. }
            ) {
                uncertain_discard = false;
            }
            if let StmtKind::If(nested) = writer.kind {
                for (condition, body) in nested.reachable_branches() {
                    self.plan_arm_writers(before, branch, arm, body);
                    if condition.is_none() {
                        break;
                    }
                }
            } else if let StmtKind::Call { callee, arguments } = writer.kind
                && let Some((binding, only_receiver_stores)) = self.loan_writer(writer)
            {
                let rest = &nodes[index + 1..];
                let isolated = if index < discarded_through || uncertain_discard {
                    false
                } else if let Some(discard) = self.discarded_loan(writer, rest, binding) {
                    discarded_through = index + discard.reset + 2;
                    // A later fork in this block may plan to move an intervening
                    // declaration or replay an append, preventing discard emission.
                    let intervening = &rest[..discard.reset];
                    let unplanned = last_fork.is_none_or(|fork| fork < discarded_through)
                        || intervening.iter().all(|node| {
                            matches!(
                                CheckedStmt::new(node, self.unit).kind,
                                StmtKind::Call { .. }
                            ) && self.list_append_binding(node).is_none()
                        });
                    uncertain_discard = !unplanned;
                    unplanned
                        && only_receiver_stores
                        && crate::semantics::binding_uses_confined(
                            self.package,
                            binding.span,
                            |read| {
                                read == callee.children[0].span
                                    || self.discard_receiver_observation(read, writer.syntax.span)
                            },
                            |write| {
                                encloses(binding.span, write)
                                    || encloses(rest[discard.reset].span, write)
                            },
                        )
                } else {
                    uncertain_discard = true;
                    false
                };
                for argument in &arguments.children {
                    let value = argument.children.last().unwrap_or(argument);
                    let base = self.branch_initializers.len();
                    if self
                        .plan_borrow_chain(before, branch, arm, value, isolated)
                        .is_some()
                    {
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
                || !self.active_function_bindings.contains_key(&span)
                || !crate::semantics::binding_reads_confined(self.package, span, |_| true)
            {
                return None;
            }
            let index = prefix.iter().rposition(|node| node.span == span)?;
            let (_, init) = whole_store(CheckedStmt::new(&prefix[index], self.unit))?;
            let owner =
                self.stable_loan_origin(ungrouped_expression(init), &prefix[index + 1..], branch)?;
            consumed |= self.invalidates_loan(branch, owner);
            self.branch_initializers.push(BranchInitializer {
                target,
                statement: span,
                observer: Observation::Original,
            });
        }
        Some(consumed)
    }

    fn invalidates_loan(&self, branch: &SyntaxNode, owner: Span) -> bool {
        binding_storage_is_written_in(self.package, self.unit, owner, branch.span)
            || self.initializer_consumes_binding(branch, owner)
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
        isolated: bool,
    ) -> Option<()> {
        let target = arm.syntax().span;
        let mut region = target;
        let prefix = before;
        let mut observer = Observation::None;
        let mut appended_owner_consumed = false;
        let mut only_discarded_use = isolated;
        let mut duplicates_list = false;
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
                || !self.active_function_bindings.contains_key(&span)
                || !has_explicit_loans(&carrier.value_type, &|_| false)
            {
                return None;
            }
            let index = before.iter().rposition(|node| node.span == span)?;
            let (_, init) = whole_store(CheckedStmt::new(&before[index], self.unit))?;
            let mut updates = Vec::new();
            if !crate::semantics::binding_reads_confined(self.package, span, |read| {
                if encloses(branch.span, read) && read != argument.span {
                    // Another use in any arm can carry the original cell
                    // past the reset, including through an arm-local alias.
                    only_discarded_use = false;
                }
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
                    let Some(site) = super::shared_observation::prefix_site(prefix, read) else {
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
                    if only_discarded_use && duplicates_list {
                        return None;
                    }
                    return (matches!(observer, Observation::None)
                        || appended_owner_consumed
                        || self.invalidates_loan(branch, owner))
                    .then_some(());
                }
                Some("shared ref") => value.children.last()?,
                _ => {
                    duplicates_list |= matches!(observer, Observation::Original);
                    self.singleton_list_item(value)?
                }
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

    pub(super) fn loan_writer(
        &self,
        writer: CheckedStmt<'_>,
    ) -> Option<(&'unit TypedBinding, bool)> {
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
        let &binding = self.active_function_bindings.get(&identity)?;
        let ValueType::Object(object) = &binding.value_type else {
            return None;
        };
        if !has_explicit_loans(&binding.value_type, &|id| {
            class_has_concrete_field_loans(self.package, id)
        }) || self.binding_may_be_unassigned(binding)
            || self.binding_is_reference_owner(binding)
            || self.reference_backed(binding)
        {
            return None;
        }
        let contract =
            self.contract_for_call(callee, crate::syntax::call_is_unsafe(writer.syntax))?;
        let loans = self
            .package
            .aggregate_dispatch_loan_summary(object, contract.span)?;
        if contract.written_invocation_mode != InvocationMode::Mutable
            || !loans
                .receiver_stores()?
                .iter()
                .any(|input| matches!(input, HelperLoanInput::Parameter(_)))
        {
            return None;
        }
        Some((binding, loans.parameter_stores().next().is_none()))
    }

    // Prove the shape used by both the branch planner and discard emission.
    fn discarded_loan<'a>(
        &self,
        writer: CheckedStmt<'_>,
        following: &'a [SyntaxNode],
        binding: &TypedBinding,
    ) -> Option<DiscardedLoan<'a>>
    where
        'unit: 'a,
    {
        if following.is_empty() {
            return None;
        }
        let identity = binding.span;
        let ty = self.flow_binding_type(binding);
        let ValueType::Object(object) = &ty else {
            return None;
        };
        let mut reset = None;
        for (index, node) in following.iter().enumerate() {
            let statement = CheckedStmt::new(node, self.unit);
            if let Some((target, value)) = whole_store(statement)
                && target.kind == SyntaxKind::Name
                && self.local_binding_identity(target) == Some(identity)
            {
                reset = Some((index, node, value));
                break;
            }
            if !matches!(
                statement.kind,
                StmtKind::Call { .. } | StmtKind::Bind(_) | StmtKind::Assign { .. }
            ) || self.initializer_consumes_binding(node, identity)
            {
                return None;
            }
        }
        let (reset, replacement, fresh) = reset?;
        if !empty_construction(fresh)
            || self.value_type(fresh).as_ref() != Some(&ty)
            || !self.inert_initial_holder(object)
        {
            return None;
        }
        // A catch or finally can observe a populated receiver when the
        // reset is skipped. Keep that write in the original slot. An async
        // completion closure also cannot move the outer slot out and back.
        if self.try_completion
            && (self.completion_label.is_none()
                || self.expression_throws_synchronously(writer.syntax)
                || following[..reset]
                    .iter()
                    .any(|node| self.expression_throws_synchronously(node)))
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
        {
            return None;
        }
        Some(DiscardedLoan { reset, fresh, ty })
    }

    // Check uses of the canonical receiver on every path, not just between
    // the writer and reset. Even a scalar access inside another callable
    // could capture a holder before it is populated or retain it past reset.
    // A list length carries no loan even after the reset or on a backedge.
    // Every other read except the writer itself could expose an alias that
    // would not be killed by dropping the temporary receiver.
    fn discard_receiver_observation(&self, read: Span, writer: Span) -> bool {
        let mut site = &self.unit.tree.root;
        loop {
            if matches!(
                site.kind,
                SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
            ) && !encloses(site.span, writer)
            {
                return false;
            }
            if site.kind == SyntaxKind::MemberExpression
                && let [field, length] = site.children.as_slice()
                && self.text(length) == "length"
            {
                let field = ungrouped_expression(field);
                if field.kind == SyntaxKind::MemberExpression
                    && let [receiver, name] = field.children.as_slice()
                    && ungrouped_expression(receiver).span == read
                    && self.object_field(receiver, self.text(name))
                    && matches!(self.value_type(field), Some(ValueType::List(_)))
                {
                    return true;
                }
            }
            // Statement and argument containers are in source order. Other
            // syntax nodes can include children synthesized out of order.
            let child = if matches!(
                site.kind,
                SyntaxKind::CompilationUnit | SyntaxKind::Block | SyntaxKind::ArgumentList
            ) {
                super::shared_observation::prefix_site(&site.children, read)
            } else {
                site.children
                    .iter()
                    .find(|child| encloses(child.span, read))
            };
            let Some(child) = child else {
                return false;
            };
            site = child;
        }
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
        let (binding, _) = self.loan_writer(writer)?;
        let DiscardedLoan { reset, fresh, ty } = self.discarded_loan(writer, rest, binding)?;
        let replacement = &rest[reset];
        let name = self.binding_storage_name(binding);
        let fresh = Self::unwrapped_expression(self.expression_as(fresh, ty));
        self.line(&format!("{name} = {{"));
        self.indent += 1;
        self.line(&format!("let __terrane_empty = {name};"));
        self.line(&format!("let mut {name} = {fresh};"));
        self.statement(writer);
        for node in &rest[..reset] {
            self.statement(CheckedStmt::new(node, self.unit));
        }
        self.debug_point(replacement, "user");
        self.line(&format!("drop({name});"));
        self.line("__terrane_empty");
        self.indent -= 1;
        self.line("};");
        if !crate::semantics::binding_store_value_is_read(
            self.package,
            binding.span,
            replacement.span,
        ) {
            self.line(&format!("let _ = &{name};"));
        }
        self.emit_callable_drops_after(replacement);
        Some(reset + 1)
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
                    && !descriptor.resource_owning
            })?;
        if identity.native_projection.is_some() {
            return None;
        }
        if let Some(base) = &class.base {
            self.plain_holder(base)?;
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
        let Some((_, class)) = self.plain_holder(identity) else {
            return false;
        };
        effective_object_fields(self.package, class)
            .into_iter()
            .filter(|field| !field.is_static)
            .all(|field| {
                let unit = field.unit;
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
