//! A list of shared cells is invariant in the loans inside each cell. Even
//! replacing a reference to that list can keep the old loan alive in Rust
//! if a later read uses the same reference slot. When only the length is
//! needed after a fork, let the scalar, not the reference, cross the join.
use super::{Emitter, shared_observation::prefix_site};
use crate::{
    Span,
    semantics::{ValueType, binding_uses_confined, retains_shared_loan, ungrouped_expression},
    syntax::{SyntaxKind, SyntaxNode},
};

fn child_at(node: &SyntaxNode, span: Span) -> Option<&SyntaxNode> {
    if matches!(node.kind, SyntaxKind::Block | SyntaxKind::ArgumentList) {
        prefix_site(&node.children, span)
    } else {
        node.children
            .iter()
            .find(|child| child.span.start <= span.start && span.end <= child.span.end)
    }
}

impl Emitter<'_> {
    pub(super) fn direct_length_read(&self, mut site: &SyntaxNode, read: Span) -> bool {
        loop {
            if site.kind == SyntaxKind::MemberExpression
                && let [receiver, member] = site.children.as_slice()
                && ungrouped_expression(receiver).span == read
            {
                return self.text(member) == "length";
            }
            let Some(child) = child_at(site, read) else {
                return false;
            };
            site = child;
        }
    }

    // A plain immutable borrow freezes the list length for the duration of
    // the view. This does not hold for a weak observer of shared storage.
    fn direct_list_borrow(&self, node: &SyntaxNode) -> bool {
        let Some(value) = node.children.last().map(ungrouped_expression) else {
            return false;
        };
        value.unary_operator_text(self.unit.source.text()) == Some("ref")
            && !self.reference_uses_shared_storage(value)
    }

    pub(super) fn plan_view_lengths(&mut self, nodes: &[SyntaxNode]) {
        for declaration in nodes {
            let Some(&binding) = self.active_function_bindings.get(&declaration.span) else {
                continue;
            };
            if !matches!(&binding.value_type, ValueType::Reference(item) if matches!(item.value_type_ref(), ValueType::List(_)))
                || declaration.assignment_target().is_none()
                || !self.direct_list_borrow(declaration)
            {
                continue;
            }
            let view = declaration.span;
            let mut reads = Vec::new();
            let mut stores = Vec::new();
            let mut join = usize::MAX;
            if !binding_uses_confined(
                self.package,
                view,
                |read| {
                    reads.push(read);
                    true
                },
                |write| {
                    if write == view {
                        return true;
                    }
                    let Some(mut site) = prefix_site(nodes, write) else {
                        return false;
                    };
                    if site.kind != SyntaxKind::IfStatement || site.span.start < view.end {
                        return false;
                    }
                    join = join.min(site.span.end);
                    // Only local retargets: no loop-carried slot, capture write
                    // or conditional completion across another execution region.
                    while site.span != write {
                        if !matches!(
                            site.kind,
                            SyntaxKind::IfStatement | SyntaxKind::ElseClause | SyntaxKind::Block
                        ) {
                            return false;
                        }
                        let Some(child) = child_at(site, write) else {
                            return false;
                        };
                        site = child;
                    }
                    stores.push(write);
                    site.kind == SyntaxKind::Assignment && self.direct_list_borrow(site)
                },
            ) || stores.is_empty()
            {
                continue;
            }
            reads.retain(|read| read.start >= join);
            if reads.is_empty()
                || !reads.iter().all(|&read| {
                    prefix_site(nodes, read).is_some_and(|site| self.direct_length_read(site, read))
                        && self.unit.enclosing_function_spans.get(&read.start)
                            == self.unit.enclosing_function_spans.get(&view.start)
                })
            {
                continue;
            }
            if retains_shared_loan(self.package, &binding.value_type, None)
                && !self.reference_backed(binding)
                && !self.binding_may_be_unassigned(binding)
            {
                self.view_lengths.insert(view, view);
                self.view_lengths
                    .extend(stores.into_iter().chain(reads).map(|span| (span, view)));
            }
        }
    }
}
