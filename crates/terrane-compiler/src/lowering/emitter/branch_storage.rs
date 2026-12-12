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

impl<'unit> Emitter<'unit> {
    /// An invariant shared cell can keep a pre-fork borrow live on the moving
    /// path even though only the other arm ever reads the handle. Form that
    /// borrow on its sole path instead. Never delay a user call or the holder.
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
                for writer in arm.statements() {
                    let StmtKind::Call { arguments, .. } = writer.kind else {
                        continue;
                    };
                    if self.loan_writer(writer).is_none() {
                        continue;
                    }
                    for argument in &arguments.children {
                        let value = argument.children.last().unwrap_or(argument);
                        let base = self.branch_initializers.len();
                        if self
                            .plan_private_chain(&nodes[..index], arm, value)
                            .is_some()
                        {
                            self.branch_initializers[base..].reverse();
                        } else {
                            self.branch_initializers.truncate(base);
                        }
                    }
                }
                if condition.is_none() {
                    break;
                }
            }
        }
    }

    fn plan_private_chain<'a>(
        &mut self,
        mut before: &'a [SyntaxNode],
        arm: CheckedBlock<'_>,
        argument: &'a SyntaxNode,
    ) -> Option<()> {
        let target = arm.syntax().span;
        let mut region = target;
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
                .any(|&(_, planned)| planned == span)
                || !crate::semantics::binding_private_to(self.package, span, region)
                || !self.active_function_bindings.contains(&span)
                || !has_explicit_loans(&carrier.value_type, &|_| false)
            {
                return None;
            }
            let index = before.iter().rposition(|node| node.span == span)?;
            let (_, init) = whole_store(CheckedStmt::new(&before[index], self.unit))?;
            self.branch_initializers.push((target, span));
            let value = ungrouped_expression(init);
            input = match value.unary_operator_text(self.unit.source.text()) {
                Some("ref") => {
                    let owner = value.children.last()?;
                    if owner.kind != SyntaxKind::Name {
                        return None;
                    }
                    let binding = self.local_typed_binding(owner)?;
                    if self.reference_backed(binding)
                        || binding_span_is_mutated(
                            self.package,
                            self.unit,
                            binding.span,
                            true,
                            ClosureWrites::Include,
                        )
                    {
                        return None;
                    }
                    return Some(());
                }
                Some("shared ref") => value.children.last()?,
                _ => {
                    let [callee, args] = value.children.as_slice() else {
                        return None;
                    };
                    if value.kind != SyntaxKind::CallExpression
                        || !matches!(
                            empty_collection_identity(self.unit, callee, &self.unit.typed_bindings),
                            Some("list" | "/core/collections::list")
                        )
                    {
                        return None;
                    }
                    let [item] = args.children.as_slice() else {
                        return None;
                    };
                    item.children.last().unwrap_or(item)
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
        let ValueType::Object(_) = &binding.value_type else {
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
                .aggregate_helper_loan_summary(contract.span)?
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
            || self.branch_initializers.iter().any(|&(_, span)| {
                writer.original.span.end <= span.start && span.end <= replacement.span.start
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

    fn inert_initial_holder(&self, identity: &ObjectIdentity) -> bool {
        let Some(class) = self
            .package
            .find_nominal_descriptor(identity, |descriptor| {
                descriptor.kind == ObjectKind::Class
                    && descriptor.builtin.is_none()
                    && descriptor.base.is_none()
                    && !descriptor.resource_owning
            })
        else {
            return false;
        };
        if identity.native_projection.is_some() {
            return false;
        }
        let Some(unit) = self
            .package
            .units
            .iter()
            .find(|unit| unit.source.id() == class.span.file)
        else {
            return false;
        };
        !effective_object_methods(unit, class)
            .iter()
            .any(|method| matches!(method.name.as_str(), "construct" | "destruct"))
            && class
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
