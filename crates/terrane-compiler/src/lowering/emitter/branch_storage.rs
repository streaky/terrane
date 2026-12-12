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

pub(super) struct BranchStorage<'a> {
    pub(super) binding: Span,
    pub(super) continuation_mutable: bool,
    initial: CheckedStmt<'a>,
    branch: CheckedStmt<'a>,
    condition: &'a SyntaxNode,
    ordinary: CheckedBlock<'a>,
    borrowing: BorrowingArm<'a>,
    initial_value: &'a SyntaxNode,
    borrowing_first: bool,
}

struct BorrowingArm<'a> {
    body: CheckedBlock<'a>,
    replacement: CheckedStmt<'a>,
    fresh: &'a SyntaxNode,
}

fn empty_construction(node: &SyntaxNode) -> bool {
    let node = ungrouped_expression(node);
    matches!(node.children.as_slice(), [callee, arguments]
        if node.kind == SyntaxKind::CallExpression
            && callee.kind == SyntaxKind::ConstructionExpression
            && arguments.children.is_empty())
}

impl<'unit> Emitter<'unit> {
    pub(super) fn branch_storage_plans<'a>(&self, block: CheckedBlock<'a>) -> Vec<BranchStorage<'a>>
    where
        'unit: 'a,
    {
        let statements = &block.syntax().children;
        statements
            .windows(2)
            .enumerate()
            .filter(|(_, pair)| pair[1].kind == SyntaxKind::IfStatement)
            .filter_map(|(index, pair)| {
                self.branch_storage_plan(
                    CheckedStmt::new(&pair[0], self.unit),
                    CheckedStmt::new(&pair[1], self.unit),
                    &statements[index + 2..],
                )
            })
            .collect()
    }

    fn branch_storage_plan<'a>(
        &self,
        initial: CheckedStmt<'a>,
        branch: CheckedStmt<'a>,
        continuation: &[SyntaxNode],
    ) -> Option<BranchStorage<'a>> {
        let StmtKind::Bind(initial_binding) = initial.kind else {
            return None;
        };
        let StmtKind::If(checked) = branch.kind else {
            return None;
        };
        let (Some(condition), first) = checked.reachable_branches().next()? else {
            return None;
        };
        let mut alternatives = checked.branches();
        let (None, second) = alternatives.next()? else {
            return None;
        };
        let initial_value = initial_binding
            .initializer
            .filter(|value| empty_construction(value))?;
        if initial_binding.declared_global
            || alternatives.next().is_some()
            || condition.kind != SyntaxKind::Name
            || self.value_type(condition) != Some(ValueType::Scalar(ScalarType::Bool))
        {
            return None;
        }
        let binding = self
            .unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == initial.syntax.span)?;
        let identity = binding.span;
        let ty = self.flow_binding_type(binding);
        let ValueType::Object(object) = &ty else {
            return None;
        };
        if !self.active_function_bindings.contains(&identity)
            || self.unit.flow_replacements.contains_key(&identity)
            || self.binding_may_be_unassigned(binding)
            || self.binding_is_reference_owner(binding)
            || self.reference_backed(binding)
            || self.local_binding_identity(condition).is_none()
            || self.value_type(initial_value).as_ref() != Some(&ty)
            || !has_explicit_loans(&ty, &|_| false)
        {
            return None;
        }
        let (ordinary, borrowing, borrowing_first) =
            if let Some(arm) = self.borrowing_holder_arm(first, identity, &ty) {
                (second, arm, true)
            } else {
                (
                    first,
                    self.borrowing_holder_arm(second, identity, &ty)?,
                    false,
                )
            };
        // The intact arm must not use this storage before publishing it, and
        // this rewrite is only needed when that arm competes with a local loan.
        let other = ordinary.syntax().span;
        let key = |span: Span, offset| (span.file, offset, offset);
        if self
            .unit
            .flow_binding_ids
            .range(key(other, other.start)..=key(other, other.end))
            .any(|(_, &binding)| binding == identity)
            || !ordinary.statements().any(|statement| {
                let value = match statement.kind {
                    StmtKind::Bind(binding) => binding.initializer,
                    StmtKind::Assign { value, .. } => Some(value),
                    _ => None,
                };
                value.is_some_and(|value| {
                    ungrouped_expression(value).unary_operator_text(self.source.text())
                        == Some("move")
                })
            })
            || !self.inert_initial_holder(object)
        {
            return None;
        }
        let continuation_mutable = continuation.iter().any(|statement| {
            binding_span_is_mutated_in(
                self.package,
                self.unit,
                statement,
                identity,
                true,
                ClosureWrites::Include,
            )
        });
        Some(BranchStorage {
            binding: identity,
            continuation_mutable,
            initial,
            branch,
            condition,
            ordinary,
            borrowing,
            initial_value,
            borrowing_first,
        })
    }

    fn borrowing_holder_arm<'a>(
        &self,
        body: CheckedBlock<'a>,
        identity: Span,
        ty: &ValueType,
    ) -> Option<BorrowingArm<'a>> {
        let mut prefix = body.statements();
        let replacement = prefix.next_back()?;
        let (target, fresh) = match replacement.kind {
            StmtKind::Assign { place, value } => (place.syntax, value),
            StmtKind::Bind(binding) if !binding.declared_global => {
                (binding.name, binding.initializer?)
            }
            _ => return None,
        };
        if target.kind != SyntaxKind::Name
            || self.local_binding_identity(target) != Some(identity)
            || !empty_construction(fresh)
            || self.value_type(fresh).as_ref() != Some(ty)
        {
            return None;
        }
        let mut stores_loan = false;
        for statement in prefix {
            let StmtKind::Call { callee, .. } = statement.kind else {
                return None;
            };
            if self.initializer_consumes_binding(statement.syntax, identity) {
                return None;
            }
            if !stores_loan
                && callee.kind == SyntaxKind::MemberExpression
                && let [receiver, _] = callee.children.as_slice()
                && self.local_binding_identity(receiver) == Some(identity)
                && let Some(contract) =
                    self.contract_for_call(callee, crate::syntax::call_is_unsafe(statement.syntax))
                && contract.written_invocation_mode == InvocationMode::Mutable
                && let Some(summary) = self.package.aggregate_helper_loan_summary(contract.span)
                && let Some(inputs) = summary.receiver_stores()
            {
                stores_loan = inputs
                    .iter()
                    .any(|input| matches!(input, HelperLoanInput::Parameter(_)));
            }
        }
        stores_loan.then_some(BorrowingArm {
            body,
            replacement,
            fresh,
        })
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

    pub(super) fn block_with_branch_storage(
        &mut self,
        block: CheckedBlock<'_>,
        plans: &[BranchStorage<'_>],
    ) {
        let mut plans = plans.iter().peekable();
        let mut statements = block.statements();
        while let Some(statement) = statements.next() {
            if plans
                .peek()
                .is_some_and(|plan| plan.initial.original.span == statement.original.span)
            {
                let plan = plans.next().expect("matching branch storage plan");
                statements
                    .next()
                    .expect("branch follows its initial storage");
                self.emit_branch_storage(plan);
            } else {
                self.statement(statement);
            }
        }
    }

    fn emit_branch_storage(&mut self, plan: &BranchStorage<'_>) {
        // Invariant generic storage must not tie the predecessor on the moving
        // path to a loan stored and discarded exclusively on the other path.
        // The inert initial construction runs once, into the appropriate slot.
        let binding = self
            .unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == plan.binding)
            .expect("branch storage binding");
        let name = self.binding_storage_name(binding);
        let ty = self.flow_binding_type(binding);
        let initial =
            Self::unwrapped_expression(self.expression_as(plan.initial_value, ty.clone()));
        self.debug_point(plan.initial.syntax, "user");
        self.emit_callable_drops_after(plan.initial.original);
        self.debug_point(plan.branch.syntax, "user");
        let condition = self.control_condition(plan.condition);
        for (index, borrowing) in [plan.borrowing_first, !plan.borrowing_first]
            .into_iter()
            .enumerate()
        {
            if index == 0 {
                self.line(&format!("if {condition} {{"));
            } else {
                self.line("} else {");
            }
            self.indent += 1;
            if borrowing {
                self.line(&format!("{name} = {{"));
                self.indent += 1;
                self.line(&format!("let mut {name} = {initial};"));
                let mut prefix = plan.borrowing.body.statements();
                let _ = prefix.next_back();
                for statement in prefix {
                    self.statement(statement);
                }
                self.debug_point(plan.borrowing.replacement.syntax, "user");
                let fresh = Self::unwrapped_expression(
                    self.expression_as(plan.borrowing.fresh, ty.clone()),
                );
                self.line(&format!("let __terrane_replacement = {fresh};"));
                self.line(&format!("drop({name});"));
                self.emit_callable_drops_after(plan.borrowing.replacement.original);
                self.line("__terrane_replacement");
                self.indent -= 1;
                self.line("};");
            } else {
                self.line(&format!("{name} = {initial};"));
                self.block(plan.ordinary);
            }
            self.indent -= 1;
        }
        self.line("}");
        self.emit_callable_drops_after(plan.branch.original);
    }
}
