//! Ordinary field references in the shared adapter can only stand for
//! bounded observations. No reference may escape a receiver guard.
use super::{binding_identity_at, root_name};
use crate::semantics::prelude::*;
use crate::syntax::call_is_unsafe;

#[derive(Clone, Debug, Default)]
pub(crate) struct SharedAsyncViews {
    pub(crate) stores: BTreeSet<Span>,
    pub(crate) fields: BTreeMap<Span, SyntaxNode>,
    pub(crate) reads: BTreeMap<Span, Span>,
    pub(crate) unavailable: BTreeSet<Span>,
}

fn borrowed_field<'a>(
    unit: &SemanticUnit,
    node: &'a SyntaxNode,
    owner: Span,
) -> Option<&'a SyntaxNode> {
    if node.kind != SyntaxKind::UnaryExpression
        || !matches!(
            node.unary_operator_text(unit.source.text()),
            Some("ref" | "mutable ref")
        )
    {
        return None;
    }
    let field = ungrouped_expression(node.children.last()?);
    if !matches!(
        field.kind,
        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression
    ) {
        return None;
    }
    let root = root_name(field)?;
    (binding_identity_at(unit, root) == Some(owner)).then_some(field)
}

#[derive(Default)]
struct Method<'a> {
    borrows: BTreeSet<Span>,
    definitions: BTreeMap<Span, (Span, Span, &'a SyntaxNode)>,
    reads: BTreeMap<Span, BTreeSet<Span>>,
    barriers: BTreeSet<usize>,
}

impl<'a> Method<'a> {
    fn visit(&mut self, unit: &SemanticUnit, node: &'a SyntaxNode, owner: Span, nested: bool) {
        let nested = nested
            || matches!(
                node.kind,
                SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
            );
        if borrowed_field(unit, node, owner).is_some() {
            self.borrows.insert(node.span);
        }
        if !nested {
            let is_receiver_place = |place| {
                root_name(place).and_then(|root| binding_identity_at(unit, root)) == Some(owner)
            };
            let receiver_effect = node.assignment_target().is_some_and(is_receiver_place)
                || (node.kind == SyntaxKind::CallExpression
                    && node
                        .children
                        .first()
                        .and_then(call_base_designator)
                        .filter(|callee| callee.kind == SyntaxKind::MemberExpression)
                        .and_then(|callee| callee.children.first())
                        .is_some_and(is_receiver_place));
            if node.unary_operator_text(unit.source.text()) == Some("await")
                || receiver_effect
                || matches!(
                    node.kind,
                    SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock
                )
            {
                self.barriers.insert(node.span.start);
            }
            if matches!(node.kind, SyntaxKind::Assignment | SyntaxKind::Binding)
                && let Some(source) = node.children.last().map(ungrouped_expression)
                && source.unary_operator_text(unit.source.text()) == Some("ref")
                && let Some(field) = borrowed_field(unit, source, owner)
                && field.kind == SyntaxKind::MemberExpression
                && field
                    .children
                    .first()
                    .map(ungrouped_expression)
                    .is_some_and(|root| root.kind == SyntaxKind::Name)
                && matches!(
                    unit.inferred_value_type(field),
                    Some(
                        ValueType::List(_)
                            | ValueType::Tuple(..)
                            | ValueType::Map(..)
                            | ValueType::UnorderedMap(..)
                            | ValueType::Set(_)
                            | ValueType::UnorderedSet(_)
                    )
                )
                && let Some(binding) = declared_bindings_at_node(unit, node).next()
            {
                self.definitions
                    .insert(binding.span, (node.span, source.span, field));
            }
            if node.kind == SyntaxKind::MemberExpression
                && let [receiver, member] = node.children.as_slice()
                && node_text(&unit.source, member) == "length"
            {
                let receiver = ungrouped_expression(receiver);
                if receiver.kind == SyntaxKind::Name
                    && let Some(binding) = binding_identity_at(unit, receiver)
                {
                    self.reads.entry(binding).or_default().insert(receiver.span);
                }
            }
        }
        for child in &node.children {
            self.visit(unit, child, owner, nested);
        }
    }
}

fn plan(package: &SemanticPackage, unit: &SemanticUnit) -> SharedAsyncViews {
    let mut plan = SharedAsyncViews::default();
    if unit.bundled {
        return plan;
    }
    // Methods are not lexical function aliases. Visit the bodies that can
    // actually be emitted as shared adapters, keyed by their declaring span.
    for contract in unit
        .local_functions()
        .filter(|method| is_shared_adapter(method))
    {
        if let Some(node) =
            crate::semantics::ownership::find_node_by_span(&unit.tree.root, contract.span)
            && let Some(body) = node
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::Block)
        {
            let mut method = Method::default();
            method.visit(unit, body, implicit_receiver_span(node, "this"), false);
            for (binding, (statement, borrow, field)) in method.definitions {
                let Some(reads) = method.reads.get(&binding) else {
                    continue;
                };
                let last = reads.last().expect("indexed observations");
                if last.end < statement.end
                    || method
                        .barriers
                        .range(statement.end..last.end)
                        .next()
                        .is_some()
                    || !binding_reads_confined(package, binding, |read| reads.contains(&read))
                {
                    continue;
                }
                method.borrows.remove(&borrow);
                plan.stores.insert(statement);
                plan.fields.insert(binding, field.clone());
                plan.reads.extend(reads.iter().map(|&read| (read, binding)));
            }
            if !method.borrows.is_empty() {
                plan.unavailable.insert(contract.span);
            }
        }
    }
    plan
}

fn is_shared_adapter(contract: &FunctionContract) -> bool {
    contract.is_async
        && contract.owner.is_some()
        && !contract.is_static
        && !matches!(contract.name.as_str(), "construct" | "destruct")
        && contract.written_invocation_mode != InvocationMode::Consuming
}

fn slot_bodies(
    package: &SemanticPackage,
    receiver: &ObjectIdentity,
    method: &FunctionContract,
) -> impl Iterator<Item = Span> {
    std::iter::once(method.span).chain(
        package
            .class_dispatch_descendants(&receiver.base())
            .into_iter()
            .filter_map(move |class| {
                method_contract_with_safety(
                    package,
                    &class.identity,
                    &method.name,
                    false,
                    method.is_unsafe,
                )
                .map(|body| body.span)
            }),
    )
}

impl SemanticPackage {
    pub(crate) fn shared_async_slot_available(
        &self,
        receiver: &ObjectIdentity,
        method: &FunctionContract,
    ) -> bool {
        self.units
            .iter()
            .all(|unit| unit.field_observations.shared_async.unavailable.is_empty())
            || slot_bodies(self, receiver, method).all(|span| {
                !self.units.iter().any(|unit| {
                    unit.field_observations
                        .shared_async
                        .unavailable
                        .contains(&span)
                })
            })
    }
}

fn guarded(package: &SemanticPackage, unit: &SemanticUnit, receiver: &SyntaxNode) -> bool {
    if matches!(
        unit.inferred_value_type(receiver),
        Some(ValueType::SharedReference(_))
    ) {
        return true;
    }
    let Some(root) = root_name(receiver) else {
        return false;
    };
    unit.reference_provenance
        .get(&(root.span.start, root.span.end))
        .or_else(|| {
            let binding = binding_identity_at(unit, root)?;
            unit.reference_provenance.get(&(binding.start, binding.end))
        })
        .is_some_and(|loan| package.reference_owner_uses_shared_storage(unit, loan.owner))
        || binding_identity_at(unit, root)
            .is_some_and(|binding| package.reference_owner_uses_shared_storage(unit, binding))
}

pub(in crate::semantics) fn record(package: &mut SemanticPackage) -> Result<(), SemanticFailure> {
    for index in 0..package.units.len() {
        package.units[index].field_observations.shared_async = plan(package, &package.units[index]);
    }
    let unavailable: BTreeSet<_> = package
        .units
        .iter()
        .flat_map(|unit| {
            unit.field_observations
                .shared_async
                .unavailable
                .iter()
                .copied()
        })
        .collect();
    if unavailable.is_empty() {
        return Ok(());
    }
    propagate_unavailable(package, unavailable)
}

fn propagate_unavailable(
    package: &mut SemanticPackage,
    mut unavailable: BTreeSet<Span>,
) -> Result<(), SemanticFailure> {
    let mut dependencies = BTreeMap::<_, BTreeSet<Span>>::new();
    let mut guarded_calls = Vec::new();
    let mut slots = BTreeMap::<_, Vec<Span>>::new();
    for unit in package.units.iter().filter(|unit| !unit.bundled) {
        let adapters: BTreeMap<_, _> = unit
            .typed_bindings
            .iter()
            .filter(|binding| binding.name == "this")
            .filter_map(|binding| Some((binding.scope?, binding.span)))
            .collect();
        let mut visit = vec![&unit.tree.root];
        while let Some(node) = visit.pop() {
            visit.extend(node.children.iter().rev());
            let [designator, _] = node.children.as_slice() else {
                continue;
            };
            if node.kind != SyntaxKind::CallExpression {
                continue;
            }
            let Some(callee) = call_base_designator(designator)
                .filter(|callee| callee.kind == SyntaxKind::MemberExpression)
            else {
                continue;
            };
            let [receiver, _] = callee.children.as_slice() else {
                continue;
            };
            let receiver = ungrouped_expression(receiver);
            let enclosing = unit
                .enclosing_function_spans
                .get(&node.span.start)
                .copied()
                .flatten();
            let propagate = enclosing.filter(|span| {
                receiver.kind == SyntaxKind::Name
                    && adapters
                        .get(span)
                        .is_some_and(|owner| binding_identity_at(unit, receiver) == Some(*owner))
            });
            let on_this = propagate.is_some();
            let checked_guard = !on_this && guarded(package, unit, receiver);
            if propagate.is_none() && !checked_guard {
                continue;
            }
            let Some(method) =
                function_contract_for_call_with_safety(package, unit, callee, call_is_unsafe(node))
                    .filter(|method| is_shared_adapter(method))
            else {
                continue;
            };
            let Some(identity) = instance_call_identity(unit, receiver) else {
                continue;
            };
            let key = (identity.base(), method.span);
            let bodies = slots
                .entry(key.clone())
                .or_insert_with(|| slot_bodies(package, &identity, method).collect());
            if let Some(caller) = propagate {
                for &body in bodies.iter() {
                    dependencies.entry(body).or_default().insert(caller);
                }
            }
            if checked_guard {
                guarded_calls.push((unit, receiver.span, key));
            }
        }
    }
    let mut pending: Vec<_> = unavailable.iter().copied().collect();
    while let Some(body) = pending.pop() {
        if let Some(callers) = dependencies.get(&body) {
            pending.extend(
                callers
                    .iter()
                    .copied()
                    .filter(|&caller| unavailable.insert(caller)),
            );
        }
    }
    for (unit, span, key) in guarded_calls {
        if slots[&key].iter().any(|body| unavailable.contains(body)) {
            return Err(failure(
                &unit.source,
                "T0135",
                "this async method borrows an inline field beyond a bounded shared receiver observation",
                span,
            ));
        }
    }
    for unit in &mut package.units {
        let methods: Vec<_> = unit
            .local_functions()
            .filter_map(|method| unavailable.contains(&method.span).then_some(method.span))
            .collect();
        unit.field_observations
            .shared_async
            .unavailable
            .extend(methods);
    }
    Ok(())
}
