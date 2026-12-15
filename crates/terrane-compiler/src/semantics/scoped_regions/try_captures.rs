//! A protected operation can transfer an outer payload, not its storage.
//! Only reads reachable from the transfer itself require a replacement.
use super::super::ownership::implicit_transfers::{copies, owned_operands};
use super::super::prelude::*;
use super::liveness::CompletionReads;
use std::cell::OnceCell;

struct Completion<'a> {
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    function: &'a SyntaxNode,
    execution: OnceCell<CompletionReads>,
}

impl Completion<'_> {
    fn visit(
        &self,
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
                let Some(binding) =
                    super::binding_identity_at(unit, value).filter(|span| span.end <= region.start)
                else {
                    return Ok(());
                };
                let Some(ty) = unit.inferred_value_type(value) else {
                    return Ok(());
                };
                if ty.is_reference() || copies(package, &ty) {
                    return Ok(());
                }
                if consuming
                    || !value_type_is_cloneable(package, unit, &ty)
                    || application_is_resource_owning(package, &ty)
                {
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
                    // The closure or future captures before choosing its exit.
                    // A transfer on a return path must not move the storage on
                    // another path that continues the loop or enters cleanup.
                    slots.insert(binding);
                } else if binding_storage_is_written_in(package, unit, binding, region) {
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
        let completion = Completion {
            package,
            unit,
            function: node,
            execution: OnceCell::new(),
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
