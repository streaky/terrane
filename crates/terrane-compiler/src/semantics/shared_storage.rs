use super::prelude::*;

fn collect_shared_operands(unit: &SemanticUnit, node: &SyntaxNode, operands: &mut Vec<Span>) {
    if node.kind == SyntaxKind::UnaryExpression
        && let Some(operand) = node.children.last().map(ungrouped_expression)
        && operand.kind == SyntaxKind::Name
        && unary_operator_text(unit, node).as_deref() == Some("shared ref")
    {
        operands.push(operand.span);
    }
    for child in &node.children {
        collect_shared_operands(unit, child, operands);
    }
}

impl SemanticPackage {
    fn shared_storage_owners<'a>(
        &'a self,
        unit: &'a SemanticUnit,
    ) -> impl Iterator<Item = Span> + 'a {
        // Cache only syntax here: reaching bindings change as flow analysis is rebuilt.
        unit.shared_reference_operands
            .get_or_init(|| {
                let mut operands = Vec::new();
                collect_shared_operands(unit, &unit.tree.root, &mut operands);
                operands
            })
            .iter()
            .filter_map(|operand| {
                self.resolve_name_at(
                    unit,
                    operand.start,
                    &unit.source.text()[operand.start..operand.end],
                )
                .and_then(|symbol| symbol.declaration_span)
            })
    }

    // Field-sensitive reads need stable, directly owned local storage. Index
    // this once per flow build rather than scanning every use for every read.
    pub(super) fn plain_field_roots<'a>(&self, unit: &'a SemanticUnit) -> &'a BTreeSet<Span> {
        unit.plain_field_roots.get_or_init(|| {
            let mut roots: BTreeSet<_> = unit
                .typed_bindings
                .iter()
                .filter(|binding| {
                    binding.scope.is_some()
                        && matches!(
                            unit.flow_binding_types
                                .get(&binding.span)
                                .unwrap_or(&binding.value_type),
                            ValueType::Object(_)
                        )
                })
                .map(|binding| binding.span)
                .collect();
            for (key, availability) in &unit.flow_availability {
                if *availability == FlowAvailability::MayBeUnassigned
                    && let Some(binding) = unit.flow_binding_ids.get(key)
                {
                    roots.remove(binding);
                }
            }
            for shared in self.shared_storage_owners(unit) {
                roots.remove(&shared);
            }
            for shared in &unit.mutations.shared_arguments {
                roots.remove(shared);
            }
            roots
        })
    }

    pub(crate) fn binding_uses_shared_storage(
        &self,
        unit: &SemanticUnit,
        binding: &TypedBinding,
    ) -> bool {
        if matches!(
            binding.value_type,
            ValueType::Reference(_) | ValueType::SharedReference(_)
        ) {
            return false;
        }
        unit.mutations.shared_arguments.contains(&binding.span)
            || self
                .shared_storage_owners(unit)
                .any(|owner| owner == binding.span)
    }

    pub(crate) fn reference_owner_uses_shared_storage(
        &self,
        unit: &SemanticUnit,
        owner: Span,
    ) -> bool {
        unit.binding_by_span(owner).is_some_and(|binding| {
            matches!(binding.value_type, ValueType::SharedReference(_))
                || self.binding_uses_shared_storage(unit, binding)
        })
    }
}
