//! A protected operation can transfer an outer payload, not its storage.
//! Only reads reachable from the transfer itself require a replacement.
use super::super::ownership::implicit_transfers::{copies, owned_operands, slot_read_transfers};
use super::super::prelude::*;
use super::liveness::CompletionReads;
use std::cell::OnceCell;

struct Completion<'a> {
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    function: &'a SyntaxNode,
    execution: OnceCell<CompletionReads>,
    writes: BTreeMap<Span, Vec<Span>>,
}

impl Completion<'_> {
    fn written_in(&mut self, binding: Span, region: Span) -> bool {
        // Events are in evaluation order, not span order. Index only queried
        // owners and share the index across nested and successive try blocks.
        let writes = self.writes.entry(binding).or_insert_with(|| {
            let mut writes: Vec<_> = binding_writes(self.package, binding).collect();
            writes.sort_unstable_by_key(|span| (span.file, span.start));
            writes
        });
        let first = writes.partition_point(|s| (s.file, s.start) < (region.file, region.start));
        writes[first..]
            .iter()
            .take_while(|s| s.file == region.file && s.start < region.end)
            .any(|s| s.end <= region.end)
    }

    fn visit(
        &mut self,
        node: &SyntaxNode,
        mut protected: Option<Span>,
        slots: &mut BTreeSet<Span>,
    ) -> Result<(), SemanticFailure> {
        let Self { package, unit, .. } = *self;
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            return collect(package, unit, node, slots);
        }
        if node.kind == SyntaxKind::TryStatement {
            protected = Some(node.span);
        }
        if let Some(region) = protected {
            let mut consume = |value: &SyntaxNode, consuming: bool| {
                let value = ungrouped_expression(value);
                if value.kind != SyntaxKind::Name {
                    return Ok(());
                }
                let Some(binding) = super::binding_identity_at(unit, value) else {
                    return Ok(());
                };
                let Some(ty) = unit.inferred_value_type(value) else {
                    return Ok(());
                };
                if ty.is_reference() || copies(package, &ty) {
                    return Ok(());
                }
                let outer = binding.end <= region.start;
                if consuming || slot_read_transfers(package, unit, &ty) {
                    if self
                        .execution
                        .get_or_init(|| CompletionReads::new(package, unit, self.function))
                        .reads_after_transfer(value.span, binding)
                    {
                        return Err(failure(
                            &unit.source,
                            "T0058",
                            "a completion path reads a moved value before it is rebound",
                            value.span,
                        ));
                    }
                    // Body-local storage already has an availability slot,
                    // but its payload can still be needed on cancellation.
                    if outer {
                        slots.insert(binding);
                    }
                } else if outer && !slots.contains(&binding) && self.written_in(binding, region) {
                    // Ordinary value passing can preserve the original for a
                    // handler when a subsequent replacement fails.
                    slots.insert(binding);
                }
                Ok(())
            };
            if node.kind == SyntaxKind::UnaryExpression
                && node.unary_operator_text(unit.source.text()) == Some("move")
                && let Some(value) = node.children.last()
            {
                consume(value, true)?;
            } else {
                let mut result = Ok(());
                owned_operands(package, unit, node, &mut |value, destination| {
                    if result.is_ok() && !destination.is_some_and(ValueType::is_reference) {
                        result = consume(value, destination.is_none());
                    }
                });
                result?;
            }
        }
        for child in &node.children {
            self.visit(child, protected, slots)?;
        }
        Ok(())
    }
}

fn collect(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    slots: &mut BTreeSet<Span>,
) -> Result<(), SemanticFailure> {
    if matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    ) {
        let mut completion = Completion {
            package,
            unit,
            function: node,
            execution: OnceCell::new(),
            writes: BTreeMap::new(),
        };
        for child in &node.children {
            completion.visit(child, None, slots)?;
        }
        return Ok(());
    }
    for child in &node.children {
        collect(package, unit, child, slots)?;
    }
    Ok(())
}

pub(super) fn completion_capture_slots(
    package: &SemanticPackage,
    unit: &SemanticUnit,
) -> Result<BTreeSet<Span>, SemanticFailure> {
    let mut slots = BTreeSet::new();
    collect(package, unit, &unit.tree.root, &mut slots)?;
    Ok(slots)
}
