//! Keep a callable's invocation ABI precise where flow identifies its producer.
//! A slot storing different lender layouts is a sum of those carriers, not one
//! closure with the union of every lifetime ever stored there.
use crate::{
    Span,
    invocation::InvocationMode,
    semantics::{
        bindings::span_key,
        collections::{collection_constructor_identity, collection_member_call},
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
    if effects.modes.written != InvocationMode::Shared
        || effects.borrowed_environment
        || !effects.async_writer_lenders.is_empty()
    {
        return None;
    }
    effects.async_result_lenders.as_deref()
}

fn with_lenders(ty: &ValueType, lenders: Option<Vec<usize>>) -> ValueType {
    let mut ty = ty.clone();
    let ValueType::AsyncFunction(_, _, _, effects) = &mut ty else {
        unreachable!("async callable carrier must keep its signature");
    };
    effects.async_result_lenders = lenders;
    ty
}

impl ValueType {
    /// Planning and writing a collection must agree on its callable element ABI.
    pub(crate) fn async_callable_item(&self) -> Option<&Self> {
        let item = match self {
            Self::List(item)
            | Self::Tuple(item, _)
            | Self::Map(_, item)
            | Self::UnorderedMap(_, item) => item.value_type_ref(),
            _ => return None,
        };
        matches!(item, Self::AsyncFunction(..)).then_some(item)
    }
}

fn lookup_receiver<'a>(unit: &SemanticUnit, value: &'a SyntaxNode) -> Option<&'a SyntaxNode> {
    match value.kind {
        SyntaxKind::IndexExpression => value.children.first(),
        SyntaxKind::CallExpression => {
            let callee = value.children.first()?;
            let (receiver, _, operation) =
                collection_member_call(unit, callee, &unit.typed_bindings).ok()??;
            matches!(operation.as_str(), "get" | "remove").then_some(receiver)
        }
        _ => None,
    }
}

fn collection_items<'a>(
    unit: &SemanticUnit,
    value: &'a SyntaxNode,
) -> Option<impl Iterator<Item = (&'a SyntaxNode, bool)>> {
    let [_, arguments] = value.children.as_slice() else {
        return None;
    };
    if value.kind != SyntaxKind::CallExpression {
        return None;
    }
    let kind = collection_constructor_identity(unit, value, &unit.typed_bindings)?;
    let kind = kind.strip_prefix("/core/collections::").unwrap_or(kind);
    matches!(kind, "list" | "tuple" | "map" | "unordered-map").then(|| {
        let map = matches!(kind, "map" | "unordered-map");
        arguments.children.iter().filter_map(move |argument| {
            let value = argument.children.last()?;
            Some((value, map && argument.children.len() == 1))
        })
    })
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
    collections: &BTreeMap<Span, &ValueType>,
) -> LenderSource<'a> {
    if let Some(designator) = value_designator(unit, value) {
        if let Some(receiver) = lookup_receiver(unit, designator)
            && let Some(slot) = collection_slot(unit, receiver, collections)
        {
            return LenderSource::Slot(slot);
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
        .and_then(|ty| match ty {
            ValueType::Entry(_, item) => lenders(item.value_type_ref()),
            _ => lenders(ty),
        })
        .map(<[usize]>::to_vec)
        .map_or(LenderSource::Unknown, LenderSource::Exact)
}

fn collection_slot(
    unit: &SemanticUnit,
    value: &SyntaxNode,
    collections: &BTreeMap<Span, &ValueType>,
) -> Option<Span> {
    let value = value_designator(unit, value)?;
    let binding = *unit.flow_binding_ids.get(&span_key(value.span))?;
    collections.contains_key(&binding).then_some(binding)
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
        if node.kind == SyntaxKind::ForStatement
            && let [target, iterable, _] = node.children.as_slice()
            && target.kind == SyntaxKind::ForTarget
            && let Some(name) = target.children.last()
        {
            let binding = unit
                .flow_binding_ids
                .get(&span_key(name.span))
                .copied()
                .unwrap_or(name.span);
            visit(binding, name.span, iterable);
        }
        for child in &node.children {
            walk(unit, child, visit);
        }
    }
    walk(unit, node, &mut visit);
}

fn local_carriers(unit: &SemanticUnit) -> (BTreeMap<Span, &ValueType>, BTreeMap<Span, &ValueType>) {
    let mut callables = BTreeMap::new();
    let mut collections = BTreeMap::new();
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
        } else if ty.async_callable_item().and_then(lenders).is_some() {
            collections.insert(binding.span, ty);
        }
    }
    (callables, collections)
}

type CallableWrites = BTreeMap<Span, BTreeMap<Span, Vec<usize>>>;

fn record_collection_mutations<'a>(
    unit: &'a SemanticUnit,
    node: &SyntaxNode,
    collections: &BTreeMap<Span, &ValueType>,
    sources: &mut BTreeMap<Span, Vec<LenderSource<'a>>>,
) {
    let store = match node.kind {
        SyntaxKind::Assignment => node
            .assignment_target()
            .and_then(|target| value_designator(unit, target))
            .filter(|target| target.kind == SyntaxKind::IndexExpression)
            .and_then(|target| target.children.first())
            .and_then(|receiver| collection_slot(unit, receiver, collections))
            .zip(node.children.last()),
        SyntaxKind::CallExpression => {
            let call_store = || {
                let [callee, arguments] = node.children.as_slice() else {
                    return None;
                };
                let callee = call_base_designator(callee)?;
                let [receiver, member] = callee.children.as_slice() else {
                    return None;
                };
                if callee.kind != SyntaxKind::MemberExpression {
                    return None;
                }
                let slot = collection_slot(unit, receiver, collections)?;
                let member = super::super::node_text(&unit.source, member);
                let index = match (collections[&slot], member) {
                    (ValueType::List(_), "append") => 0,
                    (
                        ValueType::List(_) | ValueType::Map(_, _) | ValueType::UnorderedMap(_, _),
                        "set",
                    ) => 1,
                    _ => return None,
                };
                let value = arguments.children.get(index)?.children.last()?;
                Some((slot, value))
            };
            call_store()
        }
        _ => None,
    };
    if let Some((slot, value)) = store {
        sources
            .entry(slot)
            .or_default()
            .push(lender_source(unit, value, collections));
    }
    for child in &node.children {
        record_collection_mutations(unit, child, collections, sources);
    }
}

fn collection_carriers(
    plan: &mut Plan,
    collections: &BTreeMap<Span, &ValueType>,
    layouts: &BTreeMap<Span, BTreeSet<usize>>,
    sources: &BTreeMap<Span, Vec<LenderSource<'_>>>,
    constructors: BTreeMap<Span, Span>,
) {
    for (&binding, &ty) in collections {
        if !sources.contains_key(&binding) {
            continue;
        }
        let element = ty.async_callable_item().unwrap();
        let layout = layouts.get(&binding);
        if layout.is_some_and(|layout| {
            lenders(element)
                .unwrap()
                .iter()
                .copied()
                .eq(layout.iter().copied())
        }) {
            continue;
        }
        let item = ElementType::new(with_lenders(
            element,
            layout.map(|set| set.iter().copied().collect()),
        ));
        let carrier = match ty {
            ValueType::List(_) => ValueType::List(item),
            ValueType::Tuple(_, length) => ValueType::Tuple(item, *length),
            ValueType::Map(key, _) => ValueType::Map(key.clone(), item),
            ValueType::UnorderedMap(key, _) => ValueType::UnorderedMap(key.clone(), item),
            _ => unreachable!("planned collection must retain its shape"),
        };
        plan.carriers.insert(binding, carrier);
    }
    for (constructor, binding) in constructors {
        if let Some(carrier) = plan.carriers.get(&binding) {
            plan.reads.insert(span_key(constructor), carrier.clone());
        }
    }
}

fn plan_unit(unit: &SemanticUnit) -> Plan {
    let (locals, collections) = local_carriers(unit);
    if locals.is_empty() && collections.is_empty() {
        return Plan::default();
    }
    let mut stores = BTreeMap::new();
    let mut sources = BTreeMap::<Span, Vec<_>>::new();
    let mut constructors = BTreeMap::new();
    visit_stores(unit, &unit.tree.root, |binding, store, value| {
        if locals.contains_key(&binding) {
            stores.insert(store, binding);
            // A loop binder reads an item, not the collection itself.
            let source = if let Some(slot) = collection_slot(unit, value, &collections) {
                LenderSource::Slot(slot)
            } else {
                lender_source(unit, value, &collections)
            };
            sources.insert(store, vec![source]);
        } else if collections.contains_key(&binding) {
            let Some(value) = value_designator(unit, value) else {
                return;
            };
            if let Some(alias) = collection_slot(unit, value, &collections) {
                // A by-value container read copies the carrier, not its items.
                // Both holders must therefore use the same element layout.
                sources
                    .entry(binding)
                    .or_default()
                    .push(LenderSource::Slot(alias));
                sources
                    .entry(alias)
                    .or_default()
                    .push(LenderSource::Slot(binding));
            } else if let Some(items) = collection_items(unit, value) {
                constructors.insert(value.span, binding);
                sources
                    .entry(binding)
                    .or_default()
                    .extend(items.map(|(item, entry)| {
                        if entry
                            && let Ok(Some(ValueType::Entry(_, item))) =
                                infer_value_type(unit, item, &unit.typed_bindings)
                        {
                            return lenders(item.value_type_ref())
                                .map_or(LenderSource::Unknown, |layout| {
                                    LenderSource::Exact(layout.to_vec())
                                });
                        }
                        lender_source(unit, item, &collections)
                    }));
            } else {
                let layout = infer_value_type(unit, value, &unit.typed_bindings)
                    .ok()
                    .flatten()
                    .as_ref()
                    .and_then(ValueType::async_callable_item)
                    .and_then(lenders)
                    .map(<[usize]>::to_vec);
                // Non-literal producers have a fixed element representation.
                // Remember their layout; never fall back to the first store.
                sources
                    .entry(binding)
                    .or_default()
                    .push(layout.map_or(LenderSource::Unknown, LenderSource::Exact));
            }
        }
    });
    if !collections.is_empty() {
        record_collection_mutations(unit, &unit.tree.root, &collections, &mut sources);
    }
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
    collection_carriers(&mut plan, &collections, &layouts, &sources, constructors);
    finish_plan(unit, &locals, &writes, &unresolved, plan)
}

fn finish_plan(
    unit: &SemanticUnit,
    locals: &BTreeMap<Span, &ValueType>,
    writes: &CallableWrites,
    unresolved: &BTreeSet<Span>,
    mut plan: Plan,
) -> Plan {
    for &binding in unresolved {
        plan.carriers
            .insert(binding, with_lenders(locals[&binding], None));
    }
    for (&binding, stores) in writes {
        if unresolved.contains(&binding) {
            continue;
        }
        let ty = locals[&binding];
        let layouts: BTreeSet<_> = stores.values().collect();
        if layouts.len() > 1 {
            let arms = layouts
                .into_iter()
                .map(|layout| with_lenders(ty, Some(layout.clone())))
                .collect();
            plan.carriers.insert(binding, ValueType::Union(arms));
        } else if let Some(layout) = layouts.first()
            && lenders(ty) != Some(layout.as_slice())
        {
            plan.carriers
                .insert(binding, with_lenders(ty, Some((*layout).clone())));
        }
    }
    record_read_layouts(unit, writes, &mut plan);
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
        let ty = unit.flow_types.get(&key);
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
                Some(joined.into_iter().collect()),
            );
            if ty != Some(&read_type) {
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
        } else if ty != Some(carrier) {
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
