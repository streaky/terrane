//! Keep a callable's invocation ABI precise where flow identifies its producer.
//! A slot storing different lender layouts is a sum of those carriers, not one
//! closure with the union of every lifetime ever stored there.
use crate::{
    Span,
    invocation::InvocationMode,
    semantics::{
        bindings::span_key,
        expressions::{call_base_designator, infer_value_type},
        model::{SemanticPackage, SemanticUnit, ValueType},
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

enum LenderSource<'a> {
    Exact(Vec<usize>),
    Reaching(&'a BTreeSet<Span>),
    Unknown,
}

fn lender_source<'a>(unit: &'a SemanticUnit, value: &SyntaxNode) -> LenderSource<'a> {
    if let Some(designator) = call_base_designator(value) {
        if designator.unary_operator_text(unit.source.text()) == Some("move")
            && let Some(operand) = designator.children.last()
        {
            return lender_source(unit, operand);
        }
        if designator.kind == SyntaxKind::Name
            && let Some(origins) = unit.flow_read_bindings.get(&span_key(designator.span))
            && !origins.is_empty()
        {
            return LenderSource::Reaching(origins);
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

fn store_layouts(
    stores: &BTreeMap<Span, (Span, LenderSource<'_>)>,
) -> BTreeMap<Span, BTreeSet<usize>> {
    let mut dependents = BTreeMap::<Span, Vec<Span>>::new();
    let mut layouts = BTreeMap::<Span, BTreeSet<usize>>::new();
    let mut unknown = BTreeSet::new();
    for (&write, (_, source)) in stores {
        match source {
            LenderSource::Exact(lenders) => {
                layouts.insert(write, lenders.iter().copied().collect());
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
            LenderSource::Unknown => {
                unknown.insert(write);
            }
        }
    }
    let mut pending: Vec<_> = unknown.iter().copied().collect();
    while let Some(write) = pending.pop() {
        if let Some(users) = dependents.get(&write) {
            pending.extend(users.iter().copied().filter(|&user| unknown.insert(user)));
        }
    }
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

fn local_callables(unit: &SemanticUnit) -> BTreeMap<Span, &ValueType> {
    unit.typed_bindings
        .iter()
        .filter(|binding| binding.scope.is_some())
        .filter_map(|binding| {
            let ty = unit
                .flow_binding_types
                .get(&binding.span)
                .unwrap_or(&binding.value_type);
            lenders(ty).map(|_| (binding.span, ty))
        })
        .collect()
}

fn plan_unit(unit: &SemanticUnit) -> Plan {
    let locals = local_callables(unit);
    if locals.is_empty() {
        return Plan::default();
    }
    let mut stores = BTreeMap::new();
    visit_stores(unit, &unit.tree.root, |binding, store, value| {
        if locals.contains_key(&binding) {
            stores.insert(store, (binding, lender_source(unit, value)));
        }
    });
    let mut layouts = store_layouts(&stores);
    let mut writes = BTreeMap::<Span, BTreeMap<Span, Vec<usize>>>::new();
    let mut unresolved = BTreeSet::new();
    for (store, (binding, _)) in stores {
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
    for (&key, origins) in &unit.flow_read_bindings {
        let Some(binding) = unit.flow_binding_ids.get(&key) else {
            continue;
        };
        let Some(carrier) = plan.carriers.get(binding) else {
            continue;
        };
        let Some(ty) = unit.flow_types.get(&key).filter(|ty| lenders(ty).is_some()) else {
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
    plan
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
