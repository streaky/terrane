//! Keep a callable's invocation ABI precise where flow identifies its producer.
//! A slot storing different lender layouts is a sum of those carriers, not one
//! closure with the union of every lifetime ever stored there.
use super::list_items;
use crate::{
    Span,
    invocation::InvocationMode,
    semantics::{
        bindings::span_key,
        expressions::{call_base_designator, infer_value_type},
        model::{ElementType, SemanticPackage, SemanticUnit, ValueType},
    },
    syntax::{SyntaxKind, SyntaxNode},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Plan {
    carriers: BTreeMap<Span, ValueType>,
    reads: BTreeMap<(u32, usize, usize), ValueType>,
    joined_reads: BTreeMap<Span, BTreeSet<usize>>,
}

fn lenders(ty: &ValueType) -> Option<&[usize]> {
    let ValueType::AsyncFunction(_, _, _, effects) = ty else {
        return None;
    };
    if effects.modes.written != InvocationMode::Shared || effects.borrowed_environment {
        return None;
    }
    effects.async_result_lenders.as_deref()
}

fn with_lenders(ty: &ValueType, lenders: Vec<usize>) -> ValueType {
    let mut ty = ty.clone();
    let ValueType::AsyncFunction(_, _, _, effects) = &mut ty else {
        unreachable!("async callable carrier must keep its signature");
    };
    effects.async_result_lenders = Some(lenders);
    ty
}

fn list_element(ty: &ValueType) -> Option<&ValueType> {
    let ValueType::List(item) = ty else {
        return None;
    };
    lenders(item.value_type_ref())?;
    Some(item.value_type_ref())
}

fn value_designator<'a>(unit: &SemanticUnit, mut value: &'a SyntaxNode) -> Option<&'a SyntaxNode> {
    loop {
        value = call_base_designator(value)?;
        if value.unary_operator_text(unit.source.text()) != Some("move") {
            return Some(value);
        }
        value = value.children.last()?;
    }
}

enum LenderSource<'a> {
    Exact(Vec<usize>),
    Reaching(&'a BTreeSet<Span>),
    Slot(Span),
    Unknown,
}

fn lender_source<'a>(
    unit: &'a SemanticUnit,
    value: &SyntaxNode,
    lists: &BTreeMap<Span, &ValueType>,
) -> LenderSource<'a> {
    if let Some(designator) = value_designator(unit, value) {
        match designator.kind {
            SyntaxKind::IndexExpression => {
                if let Some(receiver) = designator.children.first()
                    && let Some(slot) = list_slot(unit, receiver, lists)
                {
                    return LenderSource::Slot(slot);
                }
            }
            SyntaxKind::Name => {
                if let Some(origins) = unit.flow_read_bindings.get(&span_key(designator.span))
                    && !origins.is_empty()
                {
                    return LenderSource::Reaching(origins);
                }
            }
            _ => {}
        }
    }
    infer_value_type(unit, value, &unit.typed_bindings)
        .ok()
        .flatten()
        .as_ref()
        .and_then(lenders)
        .map_or(LenderSource::Unknown, |layout| {
            LenderSource::Exact(layout.to_vec())
        })
}

fn list_slot(
    unit: &SemanticUnit,
    value: &SyntaxNode,
    lists: &BTreeMap<Span, &ValueType>,
) -> Option<Span> {
    let value = value_designator(unit, value)?;
    let binding = *unit.flow_binding_ids.get(&span_key(value.span))?;
    lists.contains_key(&binding).then_some(binding)
}

fn store_layouts(
    stores: &BTreeMap<Span, Vec<LenderSource<'_>>>,
) -> BTreeMap<Span, BTreeSet<usize>> {
    let mut dependents = BTreeMap::<Span, Vec<Span>>::new();
    let mut layouts = BTreeMap::<Span, BTreeSet<usize>>::new();
    let mut unknown = BTreeSet::new();
    for (&write, sources) in stores {
        for source in sources {
            match source {
                LenderSource::Exact(lenders) => {
                    layouts
                        .entry(write)
                        .or_default()
                        .extend(lenders.iter().copied());
                }
                LenderSource::Reaching(origins) => {
                    for &origin in *origins {
                        if stores.contains_key(&origin) {
                            dependents.entry(origin).or_default().push(write);
                        } else {
                            unknown.insert(write);
                        }
                    }
                }
                LenderSource::Slot(slot) => {
                    dependents.entry(*slot).or_default().push(write);
                }
                LenderSource::Unknown => {
                    unknown.insert(write);
                }
            }
        }
    }
    let mut pending: Vec<_> = unknown.iter().copied().collect();
    while let Some(write) = pending.pop() {
        if let Some(users) = dependents.get(&write) {
            pending.extend(users.iter().copied().filter(|&user| unknown.insert(user)));
        }
    }
    layouts.retain(|write, _| !unknown.contains(write));
    // Propagate layouts over the existing reaching-write edges once, including
    // loop backedges. Don't rewalk an alias chain from each store and each use.
    let mut pending: Vec<_> = layouts.keys().copied().collect();
    while let Some(write) = pending.pop() {
        let Some(users) = dependents.get(&write) else {
            continue;
        };
        let layout = layouts[&write].clone();
        for &user in users {
            if unknown.contains(&user) {
                continue;
            }
            match layouts.entry(user) {
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(layout.clone());
                    pending.push(user);
                }
                std::collections::btree_map::Entry::Occupied(mut entry) => {
                    if !layout.is_subset(entry.get()) {
                        entry.get_mut().extend(layout.iter().copied());
                        pending.push(user);
                    }
                }
            }
        }
    }
    layouts
}

fn visit_stores<'a>(
    unit: &SemanticUnit,
    node: &'a SyntaxNode,
    mut visit: impl FnMut(Span, Span, &'a SyntaxNode),
) {
    fn walk<'a>(
        unit: &SemanticUnit,
        node: &'a SyntaxNode,
        visit: &mut impl FnMut(Span, Span, &'a SyntaxNode),
    ) {
        let value = match node.kind {
            SyntaxKind::Binding => crate::semantics::ownership::binding_initializer(node),
            SyntaxKind::Assignment => node.children.get(1),
            _ => None,
        };
        if let Some(value) = value
            && let Some(&binding) = unit.flow_binding_ids.get(&span_key(node.span))
        {
            visit(binding, node.span, value);
        }
        for child in &node.children {
            walk(unit, child, visit);
        }
    }
    walk(unit, node, &mut visit);
}

fn local_carriers(unit: &SemanticUnit) -> (BTreeMap<Span, &ValueType>, BTreeMap<Span, &ValueType>) {
    let mut callables = BTreeMap::new();
    let mut lists = BTreeMap::new();
    for binding in unit
        .typed_bindings
        .iter()
        .filter(|binding| binding.scope.is_some())
    {
        let ty = unit
            .flow_binding_types
            .get(&binding.span)
            .unwrap_or(&binding.value_type);
        if lenders(ty).is_some() {
            callables.insert(binding.span, ty);
        } else if let Some(element) = list_element(ty) {
            lists.insert(binding.span, element);
        }
    }
    (callables, lists)
}

type CallableWrites = BTreeMap<Span, BTreeMap<Span, Vec<usize>>>;

fn list_carriers(
    plan: &mut Plan,
    lists: &BTreeMap<Span, &ValueType>,
    layouts: &BTreeMap<Span, BTreeSet<usize>>,
    constructors: BTreeMap<Span, Span>,
) {
    for (&binding, element) in lists {
        if let Some(layout) = layouts.get(&binding)
            && lenders(element)
                .is_some_and(|current| !current.iter().copied().eq(layout.iter().copied()))
        {
            let item = with_lenders(element, layout.iter().copied().collect());
            plan.carriers
                .insert(binding, ValueType::List(ElementType::new(item)));
        }
    }
    for (constructor, binding) in constructors {
        if let Some(carrier) = plan.carriers.get(&binding) {
            plan.reads.insert(span_key(constructor), carrier.clone());
        }
    }
}

fn plan_unit(unit: &SemanticUnit) -> Plan {
    let (locals, lists) = local_carriers(unit);
    if locals.is_empty() && lists.is_empty() {
        return Plan::default();
    }
    let mut stores = BTreeMap::new();
    let mut sources = BTreeMap::<Span, Vec<_>>::new();
    let mut constructors = BTreeMap::new();
    visit_stores(unit, &unit.tree.root, |binding, store, value| {
        if locals.contains_key(&binding) {
            stores.insert(store, binding);
            sources.insert(store, vec![lender_source(unit, value, &lists)]);
        } else if let Some(element) = lists.get(&binding) {
            let Some(value) = value_designator(unit, value) else {
                return;
            };
            if let Some(alias) = list_slot(unit, value, &lists) {
                // A by-value list read copies the carrier, not its items.
                // Both holders must therefore use the same element layout.
                sources
                    .entry(binding)
                    .or_default()
                    .push(LenderSource::Slot(alias));
                sources
                    .entry(alias)
                    .or_default()
                    .push(LenderSource::Slot(binding));
            } else if let Some(items) = list_items(unit, value) {
                constructors.insert(value.span, binding);
                sources.entry(binding).or_default().extend(
                    items
                        .iter()
                        .filter_map(|argument| argument.children.last())
                        .map(|item| lender_source(unit, item, &lists)),
                );
            } else {
                sources
                    .entry(binding)
                    .or_default()
                    .push(LenderSource::Exact(lenders(element).unwrap().to_vec()));
            }
        }
    });
    let mut layouts = store_layouts(&sources);
    let mut writes = CallableWrites::new();
    let mut unresolved = BTreeSet::new();
    for (store, binding) in stores {
        if let Some(layout) = layouts.remove(&store) {
            writes
                .entry(binding)
                .or_default()
                .insert(store, layout.into_iter().collect());
        } else {
            unresolved.insert(binding);
        }
    }
    for (key, origins) in &unit.flow_read_bindings {
        if let Some(&binding) = unit.flow_binding_ids.get(key)
            && let Some(stores) = writes.get(&binding)
            && origins.iter().any(|origin| !stores.contains_key(origin))
        {
            unresolved.insert(binding);
        }
    }
    let mut plan = Plan::default();
    list_carriers(&mut plan, &lists, &layouts, constructors);
    for (&binding, stores) in &writes {
        if unresolved.contains(&binding) {
            continue;
        }
        let ty = locals[&binding];
        let layouts: BTreeSet<_> = stores.values().collect();
        if layouts.len() > 1 {
            let arms = layouts
                .into_iter()
                .map(|layout| with_lenders(ty, layout.clone()))
                .collect();
            plan.carriers.insert(binding, ValueType::Union(arms));
        } else if let Some(layout) = layouts.first()
            && lenders(ty) != Some(layout.as_slice())
        {
            plan.carriers
                .insert(binding, with_lenders(ty, (*layout).clone()));
        }
    }
    record_read_layouts(unit, &writes, &mut plan);
    plan
}

fn record_read_layouts(unit: &SemanticUnit, writes: &CallableWrites, plan: &mut Plan) {
    for (&key, origins) in &unit.flow_read_bindings {
        let Some(binding) = unit.flow_binding_ids.get(&key) else {
            continue;
        };
        let Some(carrier) = plan.carriers.get(binding) else {
            continue;
        };
        let Some(ty) = unit.flow_types.get(&key) else {
            continue;
        };
        if let ValueType::Union(arms) = carrier {
            let stores = &writes[binding];
            let reachable: BTreeSet<_> = origins
                .iter()
                .filter_map(|origin| stores.get(origin))
                .filter_map(|layout| {
                    arms.iter()
                        .position(|arm| lenders(arm) == Some(layout.as_slice()))
                })
                .collect();
            if reachable.is_empty() {
                continue;
            }
            let joined: BTreeSet<_> = reachable
                .iter()
                .flat_map(|&arm| lenders(&arms[arm]).unwrap().iter().copied())
                .collect();
            let read_type = with_lenders(
                &arms[*reachable.first().unwrap()],
                joined.into_iter().collect(),
            );
            if &read_type != ty {
                plan.reads.insert(key, read_type);
            }
            if reachable.len() > 1 {
                plan.joined_reads.insert(
                    Span {
                        file: key.0,
                        start: key.1,
                        end: key.2,
                    },
                    reachable,
                );
            }
        } else if ty != carrier {
            plan.reads.insert(key, carrier.clone());
        }
    }
}

pub(in crate::semantics) fn record_async_callable_storage(package: &mut SemanticPackage) {
    for index in 0..package.units.len() {
        let plan = plan_unit(&package.units[index]);
        if !plan.carriers.is_empty() {
            let unit = &mut package.units[index];
            unit.rust_storage_names.take();
            unit.flow_binding_types.extend(plan.carriers);
            unit.flow_types.extend(plan.reads);
            unit.async_callable_joined_reads = plan.joined_reads;
        }
    }
}
