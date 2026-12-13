// Reaching-path facts, loop fixed points, and function-owned storage identities.
use super::prelude::*;
fn canonical_binding_span(unit: &SemanticUnit, name: &str, position: usize) -> Option<Span> {
    let function_span = unit
        .enclosing_function_spans
        .get(&position)
        .copied()
        .flatten()?;
    let scope = unit
        .typed_bindings
        .iter()
        .filter(|binding| binding.name == name)
        .filter_map(|binding| binding.scope)
        .filter(|scope| {
            scope.file == function_span.file
                && scope.start <= position
                && position <= scope.end
                && scope.start <= function_span.start
                && function_span.end <= scope.end
        })
        .max_by_key(|scope| scope.start)?;
    unit.typed_bindings
        .iter()
        .filter(|binding| binding.name == name && binding.scope == Some(scope))
        .min_by_key(|binding| binding.span.start)
        .map(|binding| binding.span)
}

fn record_join_binding_ids(
    unit: &mut SemanticUnit,
    node: &SyntaxNode,
    name: &str,
    identity: Span,
    dead_iteration_outputs: Option<&BTreeSet<Span>>,
) {
    if matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    ) {
        return;
    }
    if node.kind == SyntaxKind::ForStatement
        && node.children.first().is_some_and(|target| {
            target.kind == SyntaxKind::ForTarget
                && target.children.iter().any(|target| {
                    node_text(&unit.source, target) == name
                        && dead_iteration_outputs.is_some_and(|dead| dead.contains(&target.span))
                })
        })
    {
        // This loop's result does not reach the join. Its binder and body
        // writes retain their own storage, not the restored outer carrier.
        return;
    }
    if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
        && let Some(target) = node
            .assignment_target()
            .filter(|child| child.kind == SyntaxKind::Name)
        && node_text(&unit.source, target) == name
    {
        let key = (node.span.file, node.span.start, node.span.end);
        let previous = unit.flow_binding_ids.get(&key).copied().or_else(|| {
            unit.typed_bindings
                .iter()
                .find(|binding| binding.span == node.span)
                .map(|binding| binding.span)
        });
        let written_type = unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == node.span)
            .map(|binding| &binding.value_type)
            .or_else(|| unit.flow_types.get(&key));
        let storage_type = unit.flow_binding_types.get(&identity).or_else(|| {
            unit.typed_bindings
                .iter()
                .find(|binding| binding.span == identity)
                .map(|binding| &binding.value_type)
        });
        if written_type
            .zip(storage_type)
            .is_none_or(|(written, storage)| {
                written == storage
                    || matches!(storage, ValueType::Union(arms) if arms.contains(written))
            })
        {
            unit.flow_binding_ids.insert(key, identity);
            if let Some(previous) = previous.filter(|previous| *previous != identity) {
                for binding in unit.flow_binding_ids.values_mut() {
                    if *binding == previous {
                        *binding = identity;
                    }
                }
                for replaced in unit.flow_replacements.values_mut() {
                    if *replaced == previous {
                        *replaced = identity;
                    }
                }
            }
        }
    }
    if node.kind == SyntaxKind::ForTarget {
        for target in node
            .children
            .iter()
            .filter(|target| node_text(&unit.source, target) == name)
        {
            unit.flow_binding_ids.insert(
                (target.span.file, target.span.start, target.span.end),
                identity,
            );
        }
    }
    for child in &node.children {
        record_join_binding_ids(unit, child, name, identity, dead_iteration_outputs);
    }
}
fn record_join_for_env(unit: &mut SemanticUnit, node: &SyntaxNode, env: &FlowEnv) {
    for (name, value_type) in &env.types {
        if let Some(identity) = env.binding_ids.get(name).copied()
            && (matches!(value_type, ValueType::Union(_))
                || unit.flow_binding_types.contains_key(&identity))
        {
            record_join_binding_ids(
                unit,
                node,
                name,
                identity,
                env.dead_iteration_outputs.as_deref(),
            );
        }
    }
}

pub(crate) fn constant_boolean(unit: &SemanticUnit, node: &SyntaxNode) -> Option<bool> {
    match node_text(&unit.source, node).trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

pub(super) fn is_argument_label(node: &SyntaxNode, index: usize, child: &SyntaxNode) -> bool {
    node.kind == SyntaxKind::Argument
        && index == 0
        && child.kind == SyntaxKind::Name
        && node.children.len() > 1
}

pub(super) fn is_flow_value_child(node: &SyntaxNode, index: usize, child: &SyntaxNode) -> bool {
    !(is_argument_label(node, index, child)
        || (node.kind == SyntaxKind::ConstructionExpression && index == 0)
        || matches!(
            node.kind.child_field(index, child.kind),
            "member" | "target" | "type" | "variant"
        ))
}

fn record_flow_reads(unit: &mut SemanticUnit, node: &SyntaxNode, active: &FlowEnv) {
    if node.kind == SyntaxKind::InitializationExpression {
        let [binding, block, result] = node.children.as_slice() else {
            unreachable!("initialization expressions have a constructor, operations and result");
        };
        let mut state = active.clone();
        let name = node_text(&unit.source, &binding.children[0]);
        state.types.remove(name);
        state.binding_ids.remove(name);
        state.origins.remove(name);
        state.carrier_types.remove(name);
        state.uncertain.remove(name);
        let mut paths = FlowStates::new();
        flow_assignment(unit, binding, state, &mut paths);
        if let Some(state) = paths.remove(&FlowExit::Normal) {
            let mut paths = flow_block(unit, block, state);
            if let Some(state) = paths.remove(&FlowExit::Normal) {
                record_flow_reads(unit, result, &state);
            }
        }
        return;
    }
    if matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    ) {
        return;
    }
    if node.kind == SyntaxKind::Name {
        let name = node_text(&unit.source, node);
        let key = (node.span.file, node.span.start, node.span.end);
        if let Some(value_type) = active.types.get(name) {
            unit.flow_types.insert(key, value_type.clone());
        }
        if let Some(identity) = active.binding_ids.get(name) {
            unit.flow_binding_ids.insert(key, *identity);
        }
        if active.types.contains_key(name) {
            let availability = if active.uncertain.contains(name) {
                FlowAvailability::MayBeUnassigned
            } else {
                FlowAvailability::DefinitelyAssigned
            };
            unit.flow_availability.insert(key, availability);
        }
        if let Some(origins) = active.origins.get(name) {
            unit.flow_read_bindings
                .entry(key)
                .or_default()
                .extend(origins);
        }
        return;
    }
    for (index, child) in node.children.iter().enumerate() {
        if !is_flow_value_child(node, index, child) {
            continue;
        }
        record_flow_reads(unit, child, active);
    }
}

fn union_flow_types(types: impl IntoIterator<Item = ValueType>) -> Option<ValueType> {
    fn flatten(value_type: ValueType, arms: &mut Vec<ValueType>) {
        match value_type {
            ValueType::Union(nested) => {
                for arm in nested {
                    flatten(arm, arms);
                }
            }
            value_type => arms.push(value_type),
        }
    }
    let mut arms = Vec::new();
    for value_type in types {
        flatten(value_type, &mut arms);
    }
    arms.sort_by_key(|value_type| format!("{value_type:?}"));
    arms.dedup();
    if let Some(optional) = arms.iter().position(|candidate| {
        let ValueType::Optional(inner) = candidate else {
            return false;
        };
        arms.iter().all(|arm| {
            arm == candidate || arm == inner.as_ref() || *arm == ValueType::Scalar(ScalarType::None)
        })
    }) {
        return Some(arms.swap_remove(optional));
    }
    match arms.len() {
        0 => None,
        1 => arms.pop(),
        _ => Some(ValueType::Union(arms)),
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum FlowExit {
    Normal,
    Return,
    Throw,
    Break,
    Continue,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct FlowEnv {
    types: BTreeMap<String, ValueType>,
    binding_ids: BTreeMap<String, Span>,
    carrier_types: BTreeMap<String, ValueType>,
    uncertain: BTreeSet<String>,
    origins: BTreeMap<String, BTreeSet<Span>>,
    dead_iteration_outputs: Option<std::sync::Arc<BTreeSet<Span>>>,
}

impl FlowEnv {
    fn new(types: BTreeMap<String, ValueType>) -> Self {
        Self {
            types,
            binding_ids: BTreeMap::new(),
            carrier_types: BTreeMap::new(),
            uncertain: BTreeSet::new(),
            origins: BTreeMap::new(),
            dead_iteration_outputs: None,
        }
    }
}

type FlowStates = BTreeMap<FlowExit, FlowEnv>;

fn merge_union_carrier(
    unit: &mut SemanticUnit,
    span: Span,
    envs: &[FlowEnv],
    name: &str,
    prior_carriers: Vec<ValueType>,
    ids: &BTreeSet<Span>,
    merged: &mut FlowEnv,
) {
    let identity = envs
        .iter()
        .find_map(|env| {
            env.carrier_types
                .contains_key(name)
                .then(|| env.binding_ids.get(name).copied())
                .flatten()
        })
        .or_else(|| canonical_binding_span(unit, name, span.start))
        .or_else(|| ids.iter().next().copied());
    if let Some(identity) = identity {
        merged.binding_ids.insert(name.to_owned(), identity);
        let all_types = envs
            .iter()
            .filter_map(|env| env.types.get(name).cloned())
            .chain(prior_carriers);
        if let Some(carrier_type) = union_flow_types(all_types) {
            unit.flow_binding_types
                .insert(identity, carrier_type.clone());
            merged.carrier_types.insert(name.to_owned(), carrier_type);
        }
    }
}

fn joined_flow_value_type(unit: &SemanticUnit, envs: &[FlowEnv], name: &str) -> Option<ValueType> {
    let value_type = union_flow_types(envs.iter().filter_map(|env| env.types.get(name).cloned()))?;
    let ValueType::Union(arms) = &value_type else {
        return Some(value_type);
    };
    let first = envs.first()?;
    let identity = first.binding_ids.get(name);
    if envs.iter().any(|env| {
        env.binding_ids.get(name) != identity || env.origins.get(name) != first.origins.get(name)
    }) {
        return Some(value_type);
    }
    let physical = identity.and_then(|identity| {
        unit.flow_binding_types.get(identity).or_else(|| {
            unit.typed_bindings
                .iter()
                .find(|binding| binding.span == *identity)
                .map(|binding| &binding.value_type)
        })
    });
    if let Some(physical @ ValueType::Optional(present)) = physical
        && arms.iter().all(|arm| {
            arm == physical
                || arm == present.as_ref()
                || *arm == ValueType::Scalar(ScalarType::None)
        })
    {
        // Complementary presence refinements retain the original Option storage.
        return Some(physical.clone());
    }
    if let Some(physical @ ValueType::Reference(target)) = physical
        && let ValueType::Optional(present) = target.value_type_ref()
        && arms.iter().all(|arm| {
            arm == physical
                || matches!(
                    arm, ValueType::Reference(target) if target.value_type_ref() == present.as_ref()
                )
        })
    {
        // Refining one observer does not change its physical &Option<T> carrier.
        return Some(physical.clone());
    }
    Some(value_type)
}

fn merge_flow_states(
    unit: &mut SemanticUnit,
    span: Span,
    states: impl IntoIterator<Item = FlowStates>,
) -> FlowStates {
    let mut grouped = BTreeMap::<FlowExit, Vec<FlowEnv>>::new();
    for state in states {
        for (exit, env) in state {
            grouped.entry(exit).or_default().push(env);
        }
    }
    grouped
        .into_iter()
        .map(|(exit, mut envs)| {
            if envs.len() == 1 {
                return (exit, envs.pop().unwrap());
            }
            let names = envs
                .iter()
                .flat_map(|env| {
                    env.types
                        .keys()
                        .chain(env.binding_ids.keys())
                        .chain(env.uncertain.iter())
                        .cloned()
                })
                .collect::<BTreeSet<_>>();
            let mut merged = FlowEnv::new(BTreeMap::new());
            merged
                .dead_iteration_outputs
                .clone_from(&envs[0].dead_iteration_outputs);
            for name in names {
                let value_type = joined_flow_value_type(unit, &envs, &name);
                let prior_carriers = envs
                    .iter()
                    .filter_map(|env| env.carrier_types.get(&name).cloned())
                    .collect::<Vec<_>>();
                if let Some(value_type) = value_type {
                    let ids = envs
                        .iter()
                        .filter_map(|env| env.binding_ids.get(&name).copied())
                        .collect::<BTreeSet<_>>();
                    if matches!(value_type, ValueType::Union(_)) {
                        merge_union_carrier(
                            unit,
                            span,
                            &envs,
                            &name,
                            prior_carriers,
                            &ids,
                            &mut merged,
                        );
                    } else if ids.len() == 1 && prior_carriers.is_empty() {
                        merged
                            .binding_ids
                            .insert(name.clone(), *ids.iter().next().unwrap());
                    } else if let Some(carrier) = envs.iter().find_map(|env| {
                        env.binding_ids
                            .get(&name)
                            .copied()
                            .filter(|_| env.carrier_types.contains_key(&name))
                    }) {
                        merged.binding_ids.insert(name.clone(), carrier);
                        if let Some(carrier_type) = union_flow_types(
                            prior_carriers
                                .into_iter()
                                .chain(std::iter::once(value_type.clone())),
                        ) {
                            unit.flow_binding_types
                                .insert(carrier, carrier_type.clone());
                            merged.carrier_types.insert(name.clone(), carrier_type);
                        }
                    } else if let Some(identity) = ids.iter().next().copied() {
                        merged.binding_ids.insert(name.clone(), identity);
                        unit.flow_binding_types.insert(identity, value_type.clone());
                    }
                    merged.types.insert(name.clone(), value_type);
                } else if let Some(identity) = envs
                    .iter()
                    .find_map(|env| env.binding_ids.get(&name).copied())
                {
                    merged.binding_ids.insert(name.clone(), identity);
                }
                if merged.types.contains_key(&name) || merged.binding_ids.contains_key(&name) {
                    merged.origins.insert(
                        name.clone(),
                        envs.iter()
                            .filter_map(|env| env.origins.get(&name))
                            .flatten()
                            .copied()
                            .collect(),
                    );
                }
                if envs
                    .iter()
                    .any(|env| !env.types.contains_key(&name) || env.uncertain.contains(&name))
                {
                    merged.uncertain.insert(name);
                }
            }
            (exit, merged)
        })
        .collect()
}
fn merge_into_paths(unit: &mut SemanticUnit, span: Span, paths: &mut FlowStates, next: FlowStates) {
    let previous = std::mem::take(paths);
    *paths = merge_flow_states(unit, span, [previous, next]);
}

fn analyze_nested_function_flow(unit: &mut SemanticUnit, node: &SyntaxNode, captured: &FlowEnv) {
    if matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    ) {
        let mut active = captured.clone();
        if let Some(parameters) = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::ParameterList)
        {
            for parameter in &parameters.children {
                if let Some(name) = parameter
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::Name)
                {
                    let name = node_text(&unit.source, name).to_owned();
                    if let Some(binding) = unit
                        .typed_bindings
                        .iter()
                        .find(|binding| binding.span == parameter.span)
                    {
                        active
                            .types
                            .insert(name.clone(), binding.value_type.clone());
                        active.binding_ids.insert(name.clone(), binding.span);
                        active
                            .origins
                            .insert(name.clone(), BTreeSet::from([binding.span]));
                        active.uncertain.remove(&name);
                    }
                }
            }
        }
        if let Some(body) = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        {
            let _ = flow_block(unit, body, active);
        }
        return;
    }
    for child in &node.children {
        analyze_nested_function_flow(unit, child, captured);
    }
}

fn flow_region(
    unit: &mut SemanticUnit,
    region: &SyntaxNode,
    state: FlowEnv,
    paths: &mut FlowStates,
) {
    let Some(acquisition) = region.children.first() else {
        paths.insert(FlowExit::Normal, state);
        return;
    };
    let outer = state.clone();
    let mut acquired = FlowStates::new();
    flow_assignment(unit, acquisition, state, &mut acquired);
    let region_binding = unit
        .typed_bindings
        .iter()
        .find(|binding| binding.span == acquisition.span && binding.scope == Some(region.span))
        .cloned();
    let body = region
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::Block);
    let locals = unit
        .typed_bindings
        .iter()
        .filter(|binding| binding.scope == Some(region.span))
        .map(|binding| (binding.name.clone(), binding.span))
        .collect::<Vec<_>>();
    for (exit, mut env) in acquired {
        if exit == FlowExit::Normal
            && let Some(binding) = &region_binding
        {
            env.binding_ids.insert(binding.name.clone(), binding.span);
            env.origins
                .insert(binding.name.clone(), BTreeSet::from([binding.span]));
            env.carrier_types.remove(&binding.name);
            env.uncertain.remove(&binding.name);
            unit.flow_binding_types.insert(
                binding.span,
                env.types
                    .get(&binding.name)
                    .cloned()
                    .unwrap_or_else(|| binding.value_type.clone()),
            );
            unit.flow_replacements.remove(&acquisition.span);
            unit.flow_binding_ids.insert(
                (
                    acquisition.span.file,
                    acquisition.span.start,
                    acquisition.span.end,
                ),
                binding.span,
            );
            if let Some(target) = acquisition
                .assignment_target()
                .filter(|child| child.kind == SyntaxKind::Name)
            {
                unit.flow_binding_ids.insert(
                    (target.span.file, target.span.start, target.span.end),
                    binding.span,
                );
            }
        }
        if exit == FlowExit::Normal
            && let Some(body) = body
        {
            for (body_exit, body_env) in flow_block(unit, body, env) {
                let body_env = leave_region(body_env, &outer, &locals);
                merge_into_paths(
                    unit,
                    region.span,
                    paths,
                    FlowStates::from([(body_exit, body_env)]),
                );
            }
            continue;
        }
        let env = leave_region(env, &outer, &locals);
        merge_into_paths(unit, region.span, paths, FlowStates::from([(exit, env)]));
    }
}

fn leave_region(mut env: FlowEnv, outer: &FlowEnv, locals: &[(String, Span)]) -> FlowEnv {
    for (name, _) in locals {
        env.types.remove(name);
        env.binding_ids.remove(name);
        env.carrier_types.remove(name);
        env.uncertain.remove(name);
        env.origins.remove(name);
        if let Some(value) = outer.types.get(name) {
            env.types.insert(name.clone(), value.clone());
        }
        if let Some(value) = outer.binding_ids.get(name) {
            env.binding_ids.insert(name.clone(), *value);
        }
        if let Some(value) = outer.carrier_types.get(name) {
            env.carrier_types.insert(name.clone(), value.clone());
        }
        if outer.uncertain.contains(name) {
            env.uncertain.insert(name.clone());
        }
        if let Some(value) = outer.origins.get(name) {
            env.origins.insert(name.clone(), value.clone());
        }
    }
    env
}

fn flow_block(unit: &mut SemanticUnit, block: &SyntaxNode, initial: FlowEnv) -> FlowStates {
    let mut paths = FlowStates::from([(FlowExit::Normal, initial)]);
    for statement in &block.children {
        let Some(state) = paths.remove(&FlowExit::Normal) else {
            break;
        };
        match statement.kind {
            SyntaxKind::TryStatement => {
                flow_try(unit, statement, state, &mut paths);
            }
            SyntaxKind::IfStatement => {
                flow_if(unit, statement, &state, &mut paths);
            }
            SyntaxKind::SelectStatement
            | SyntaxKind::MatchStatement
            | SyntaxKind::SwitchStatement => {
                flow_cases(unit, statement, &state, &mut paths);
            }
            SyntaxKind::WithRegion => {
                flow_region(unit, statement, state, &mut paths);
            }
            SyntaxKind::WhileStatement | SyntaxKind::ForStatement => {
                flow_loop(unit, statement, state, &mut paths);
            }
            SyntaxKind::Binding | SyntaxKind::Assignment => {
                flow_assignment(unit, statement, state, &mut paths);
            }
            SyntaxKind::ReturnStatement
            | SyntaxKind::ThrowStatement
            | SyntaxKind::BreakStatement
            | SyntaxKind::ContinueStatement => {
                analyze_nested_function_flow(unit, statement, &state);
                record_flow_reads(unit, statement, &state);
                let exit = match statement.kind {
                    SyntaxKind::ReturnStatement => FlowExit::Return,
                    SyntaxKind::ThrowStatement => FlowExit::Throw,
                    SyntaxKind::BreakStatement => FlowExit::Break,
                    _ => FlowExit::Continue,
                };
                merge_into_paths(
                    unit,
                    statement.span,
                    &mut paths,
                    FlowStates::from([(exit, state)]),
                );
            }
            _ => {
                analyze_nested_function_flow(unit, statement, &state);
                record_flow_reads(unit, statement, &state);
                paths.insert(FlowExit::Normal, state);
            }
        }
    }
    paths
}
fn refine_condition_env(
    unit: &SemanticUnit,
    condition: &SyntaxNode,
    env: &mut FlowEnv,
    truth: bool,
) -> bool {
    let condition = ungrouped_expression(condition);
    if condition.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, condition).as_deref() == Some("not")
        && let Some(operand) = condition.children.last()
    {
        return refine_condition_env(unit, operand, env, !truth);
    }
    if truth {
        narrow_present_env(unit, condition, env);
    }
    if condition.kind != SyntaxKind::TypeMembershipExpression {
        return true;
    }
    let [subject, type_node] = condition.children.as_slice() else {
        return true;
    };
    let subject = ungrouped_expression(subject);
    if subject.kind != SyntaxKind::Name {
        return true;
    }
    let name = node_text(&unit.source, subject);
    let Some(value_type) = env.types.get(name) else {
        return true;
    };
    let aliases = visible_descriptor_aliases(
        &unit.descriptor_aliases,
        unit.source.id(),
        type_node.span.start,
    );
    let Ok(expected) = declared_value_type(unit, type_node, &aliases) else {
        return true;
    };
    let arms = match value_type {
        ValueType::Union(arms) => arms.clone(),
        ValueType::Optional(inner) => {
            vec![inner.as_ref().clone(), ValueType::Scalar(ScalarType::None)]
        }
        other => vec![other.clone()],
    };
    // A nominal/interface test may match through conformance rather than exact identity.
    // Only eliminate alternatives when the tested type is one of this finite inventory.
    if !arms.contains(&expected) {
        return true;
    }
    let Some(narrowed) =
        union_flow_types(arms.into_iter().filter(|arm| (*arm == expected) == truth))
    else {
        return false;
    };
    env.types.insert(name.to_owned(), narrowed);
    true
}

fn narrow_present_env(unit: &SemanticUnit, condition: &SyntaxNode, env: &mut FlowEnv) {
    for (name, value_type) in env.types.clone() {
        if !condition_proves_present(&unit.source, condition, &name) {
            continue;
        }
        let narrowed = match value_type {
            value_type @ (ValueType::Optional(_) | ValueType::Reference(_)) => {
                super::types::optional_inner(value_type)
            }
            ValueType::Union(arms) => {
                union_flow_types(arms.into_iter().filter_map(|arm| match arm {
                    ValueType::Optional(inner) => Some(*inner),
                    ValueType::Scalar(ScalarType::None) => None,
                    other => Some(other),
                }))
            }
            _ => None,
        };
        if let Some(narrowed) = narrowed {
            env.types.insert(name, narrowed);
        }
    }
}

fn merge_envs(unit: &mut SemanticUnit, span: Span, envs: Vec<FlowEnv>) -> FlowEnv {
    merge_flow_states(
        unit,
        span,
        envs.into_iter()
            .map(|env| FlowStates::from([(FlowExit::Normal, env)])),
    )
    .remove(&FlowExit::Normal)
    .unwrap_or_else(|| FlowEnv::new(BTreeMap::new()))
}

fn collect_dead_iteration_outputs(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    dead: &mut BTreeSet<Span>,
) {
    if node.kind == SyntaxKind::ForStatement
        && let Some(target) = node
            .children
            .first()
            .filter(|target| target.kind == SyntaxKind::ForTarget)
    {
        for name in &target.children {
            let Some(binding) = unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == name.span)
            else {
                continue;
            };
            let needs_join = unit.typed_bindings.iter().any(|other| {
                other.name == binding.name
                    && other.scope == binding.scope
                    && other.value_type != binding.value_type
            });
            if needs_join
                && !unit
                    .flow_read_bindings
                    .iter()
                    .any(|((file, start, end), origins)| {
                        *file == node.span.file
                            && *start >= node.span.end
                            && unit.source.text().get(*start..*end) == Some(binding.name.as_str())
                            && origins.iter().any(|origin| {
                                origin.file == node.span.file
                                    && origin.start >= node.span.start
                                    && origin.end <= node.span.end
                            })
                    })
            {
                dead.insert(name.span);
            }
        }
    }
    for child in &node.children {
        collect_dead_iteration_outputs(unit, child, dead);
    }
}

fn validate_iteration_carriers(
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    if node.kind == SyntaxKind::ForTarget {
        for name in &node.children {
            let identity = unit
                .flow_binding_ids
                .get(&(name.span.file, name.span.start, name.span.end))
                .copied()
                .unwrap_or(name.span);
            if matches!(unit.flow_binding_types.get(&identity), Some(ValueType::Union(arms))
            if arms.iter().any(|arm| {
                matches!(arm, ValueType::InvocationScopedNative { .. })
                    || matches!(arm, ValueType::Reference(item) | ValueType::MutableReference(item)
                        if matches!(item.value_type_ref(), ValueType::InvocationScopedNative { .. }))
            })) {
                return Err(failure(
                    &unit.source,
                    "T0119",
                    "native view values with differing storage forms cannot share a live loop carrier",
                    name.span,
                ));
            }
        }
    }
    for child in &node.children {
        validate_iteration_carriers(unit, child)?;
    }
    Ok(())
}

pub(super) fn validate_definite_assignment(
    package: &mut SemanticPackage,
) -> Result<(), SemanticFailure> {
    let work = super::parallel::source_work(&package.units);
    super::parallel::try_for_each_unit(package.units.iter_mut(), work, validate_unit_assignment)
}

fn validate_unit_assignment(unit: &mut SemanticUnit) -> Result<(), SemanticFailure> {
    fn collect_functions<'a>(node: &'a SyntaxNode, functions: &mut Vec<&'a SyntaxNode>) {
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            functions.push(node);
            return;
        }
        for child in &node.children {
            collect_functions(child, functions);
        }
    }
    // First retain the ordinary function-owned joins and collect canonical
    // reaching origins. Only units with dead, type-changing loop outputs
    // need a second pass to omit their otherwise-unused union carriers.
    let mut dead_iteration_outputs = std::sync::Arc::new(BTreeSet::new());
    loop {
        unit.rust_storage_names.take();
        unit.plain_field_roots.take();
        unit.flow_types.clear();
        unit.flow_binding_ids.clear();
        unit.flow_binding_types.clear();
        unit.flow_availability.clear();
        unit.flow_replacements.clear();
        unit.flow_read_bindings.clear();
        let mut functions = Vec::new();
        let tree = unit.tree.clone();
        collect_functions(&tree.root, &mut functions);
        for function in &functions {
            let mut declared = unit
                .typed_bindings
                .iter()
                .filter(|binding| binding.scope == Some(function.span))
                .filter(|binding| !matches!(binding.name.as_str(), "self" | "this"))
                .map(|binding| binding.name.clone())
                .collect();
            let mut assigned = BTreeSet::new();
            let mut active = FlowEnv::new(BTreeMap::new());
            active.dead_iteration_outputs = Some(dead_iteration_outputs.clone());
            if let Some(parameters) = function
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::ParameterList)
            {
                for parameter in &parameters.children {
                    if let Some(name) = parameter
                        .children
                        .iter()
                        .find(|child| child.kind == SyntaxKind::Name)
                    {
                        let name = node_text(&unit.source, name).to_owned();
                        assigned.insert(name.clone());
                        if let Some(binding) = unit
                            .typed_bindings
                            .iter()
                            .find(|binding| binding.span == parameter.span)
                        {
                            active
                                .types
                                .insert(name.clone(), binding.value_type.clone());
                            active.binding_ids.insert(name.clone(), binding.span);
                            active
                                .origins
                                .insert(name.clone(), BTreeSet::from([binding.span]));
                        }
                    }
                }
            }
            if let Some(block) = function
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::Block)
            {
                flow_block(unit, block, active);
                validate_assignment_block(unit, block, &mut declared, &mut assigned)?;
            }
        }
        if !dead_iteration_outputs.is_empty() {
            break;
        }
        let mut dead = BTreeSet::new();
        collect_dead_iteration_outputs(unit, &tree.root, &mut dead);
        if dead.is_empty() {
            break;
        }
        dead_iteration_outputs = std::sync::Arc::new(dead);
    }
    validate_iteration_carriers(unit, &unit.tree.root)
}
fn require_completion_storage(unit: &mut SemanticUnit, statement: &SyntaxNode, state: &FlowEnv) {
    // Completion closures capture function-owned slots before their body runs.
    // Slots created inside that boundary need an empty state even when every
    // source read is proven available; ordinary Rust locals retain drop flags.
    for binding in &unit.typed_bindings {
        if binding.name == "_"
            || binding.span.file != statement.span.file
            || binding.span.start < statement.span.start
            || binding.span.end > statement.span.end
            || !binding.scope.is_some_and(|owner| {
                owner.start <= statement.span.start && statement.span.end <= owner.end
            })
        {
            continue;
        }
        let key = span_key(binding.span);
        let identity = unit
            .flow_binding_ids
            .get(&key)
            .copied()
            .unwrap_or(binding.span);
        let incoming = state.binding_ids.get(&binding.name).map(|origin| {
            unit.flow_binding_ids
                .get(&span_key(*origin))
                .copied()
                .unwrap_or(*origin)
        });
        if incoming != Some(identity) {
            unit.flow_binding_ids.entry(key).or_insert(identity);
            unit.flow_availability
                .insert(key, FlowAvailability::MayBeUnassigned);
        }
    }
}

fn flow_try(
    unit: &mut SemanticUnit,
    statement: &SyntaxNode,
    state: FlowEnv,
    paths: &mut FlowStates,
) {
    let Some(try_block) = statement.children.first() else {
        merge_into_paths(
            unit,
            statement.span,
            paths,
            FlowStates::from([(FlowExit::Normal, state)]),
        );
        return;
    };
    let mut try_paths = flow_block(unit, try_block, state.clone());
    require_completion_storage(unit, statement, &state);
    let throw_state = try_paths.remove(&FlowExit::Throw);
    let mut catch_outcomes = Vec::new();
    for clause in statement
        .children
        .iter()
        .filter(|child| child.kind == SyntaxKind::CatchClause)
    {
        let Some(body) = clause
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        else {
            continue;
        };
        let body_reaching = try_paths.get(&FlowExit::Normal);
        let mut caught = throw_state.clone().unwrap_or_else(|| state.clone());
        if let Some(body_reaching) = body_reaching {
            for (name, value_type) in &body_reaching.types {
                let Some(identity) = body_reaching.binding_ids.get(name).copied() else {
                    continue;
                };
                if !matches!(value_type, ValueType::InvocationScopedNative { .. }) {
                    continue;
                }
                if let Some(origins) = body_reaching.origins.get(name) {
                    caught
                        .origins
                        .entry(name.clone())
                        .or_default()
                        .extend(origins.iter().copied());
                    caught.binding_ids.insert(name.clone(), identity);
                    caught.types.insert(name.clone(), value_type.clone());
                }
            }
        }
        if let Some(alias) = clause
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::CatchBinding)
            && let Some(binding) = unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == alias.span)
        {
            // Catch storage exists only on the error path, even when all reads
            // occur within that path and are proven available there.
            unit.flow_binding_ids
                .insert(span_key(alias.span), binding.span);
            unit.flow_availability
                .insert(span_key(alias.span), FlowAvailability::MayBeUnassigned);
            caught
                .types
                .insert(binding.name.clone(), binding.value_type.clone());
            caught
                .binding_ids
                .insert(binding.name.clone(), binding.span);
            caught
                .origins
                .insert(binding.name.clone(), BTreeSet::from([binding.span]));
            caught.uncertain.remove(&binding.name);
        }
        catch_outcomes.push(flow_block(unit, body, caught));
    }
    let mut outcomes = try_paths
        .into_iter()
        .map(|(exit, env)| FlowStates::from([(exit, env)]))
        .chain(catch_outcomes)
        .collect::<Vec<_>>();
    if let Some(finally) = statement
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::FinallyClause)
        .and_then(|clause| clause.children.first())
    {
        outcomes = flow_finally(unit, finally, outcomes);
    }
    let joined = merge_flow_states(unit, statement.span, outcomes);
    if let Some(env) = joined.get(&FlowExit::Normal) {
        record_join_for_env(unit, statement, env);
    }
    merge_into_paths(unit, statement.span, paths, joined);
}

#[cfg(test)]
std::thread_local! {
    static FINALIZER_TRANSFERS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn transfer_finalizer(unit: &mut SemanticUnit, finally: &SyntaxNode, entry: FlowEnv) -> FlowStates {
    #[cfg(test)]
    FINALIZER_TRANSFERS.with(|count| count.set(count.get() + 1));
    flow_block(unit, finally, entry)
}

fn flow_finally(
    unit: &mut SemanticUnit,
    finally: &SyntaxNode,
    outcomes: Vec<FlowStates>,
) -> Vec<FlowStates> {
    // Analyze one transfer per distinct reaching environment, not per pending
    // completion. Otherwise a normal/return pair with identical storage facts
    // recursively repeats the same analysis at every nested finalizer.
    let mut entries: Vec<(FlowEnv, usize)> = Vec::new();
    let mut pending = Vec::new();
    for outcome in outcomes {
        for (exit, env) in outcome {
            let entry = if let Some(index) = entries.iter().position(|(entry, _)| *entry == env) {
                entries[index].1 += 1;
                index
            } else {
                entries.push((env, 1));
                entries.len() - 1
            };
            pending.push((exit, entry));
        }
    }
    let shared_entries =
        (entries.len() > 1).then(|| entries.iter().map(|(env, _)| env.clone()).collect());
    let mut transfers = entries
        .into_iter()
        .map(|(entry, count)| (transfer_finalizer(unit, finally, entry), count))
        .collect::<Vec<_>>();
    let mut finalized = Vec::new();
    // Replay in the original route order, including overrides. Equal inputs
    // share the transfer, not the continuation or the order of the join.
    for (exit, entry) in pending {
        let (states, remaining) = &mut transfers[entry];
        *remaining -= 1;
        let states = if *remaining == 0 {
            std::mem::take(states)
        } else {
            states.clone()
        };
        finalized.extend(states.into_iter().map(|(final_exit, env)| {
            let actual_exit = if final_exit == FlowExit::Normal {
                exit
            } else {
                final_exit
            };
            FlowStates::from([(actual_exit, env)])
        }));
    }
    if let Some(entries) = shared_entries {
        // Preserve each completion's outgoing facts above, but this one
        // emitted finalizer executes on every incoming completion. Its
        // source-point facts must not retain only the last path's narrowing.
        let entry = merge_envs(unit, finally.span, entries);
        let _ = transfer_finalizer(unit, finally, entry);
    }
    finalized
}

fn flow_if(
    unit: &mut SemanticUnit,
    statement: &SyntaxNode,
    state: &FlowEnv,
    paths: &mut FlowStates,
) {
    let mut outcomes = Vec::new();
    let mut clauses = Vec::new();
    for clause in statement.children.iter().skip(1) {
        if clause.kind == SyntaxKind::Block {
            clauses.push((statement.children.first(), clause));
        } else if clause.kind == SyntaxKind::ElseClause {
            let condition = clause
                .children
                .iter()
                .find(|child| child.kind != SyntaxKind::Block);
            let body = clause
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::Block);
            if let Some(body) = body {
                clauses.push((condition, body));
            }
        } else if let Some(body) = clause
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        {
            clauses.push((clause.children.first(), body));
        }
    }
    let mut falls_through = true;
    let mut remaining = state.clone();
    for (condition, body) in clauses {
        if !falls_through {
            break;
        }
        if let Some(condition) = condition {
            record_flow_reads(unit, condition, &remaining);
            match constant_boolean(unit, condition) {
                Some(false) => {}
                Some(true) => {
                    let mut branch = remaining.clone();
                    if !refine_condition_env(unit, condition, &mut branch, true) {
                        continue;
                    }
                    outcomes.push(flow_block(unit, body, branch));
                    falls_through = false;
                }
                None => {
                    let mut branch = remaining.clone();
                    if refine_condition_env(unit, condition, &mut branch, true) {
                        outcomes.push(flow_block(unit, body, branch));
                    }
                    if !refine_condition_env(unit, condition, &mut remaining, false) {
                        falls_through = false;
                    }
                }
            }
        } else {
            outcomes.push(flow_block(unit, body, remaining.clone()));
            falls_through = false;
        }
    }
    if falls_through {
        outcomes.push(FlowStates::from([(FlowExit::Normal, remaining)]));
    }
    let joined = merge_flow_states(unit, statement.span, outcomes);
    if let Some(env) = joined.get(&FlowExit::Normal) {
        record_join_for_env(unit, statement, env);
    }
    merge_into_paths(unit, statement.span, paths, joined);
}

fn flow_predicate_switch(
    unit: &mut SemanticUnit,
    statement: &SyntaxNode,
    state: &FlowEnv,
    paths: &mut FlowStates,
) {
    let mut branches = Vec::new();
    for (index, case) in statement.switch_cases().enumerate() {
        let [header, body] = case.children.as_slice() else {
            continue;
        };
        if index == 0 {
            if header.kind == SyntaxKind::MatchCatchAll {
                let joined = flow_block(unit, body, state.clone());
                if let Some(env) = joined.get(&FlowExit::Normal) {
                    record_join_for_env(unit, statement, env);
                }
                merge_into_paths(unit, statement.span, paths, joined);
                return;
            }
            branches.extend([header.children[0].clone(), body.clone()]);
        } else {
            let children = if header.kind == SyntaxKind::MatchCatchAll {
                vec![body.clone()]
            } else {
                vec![header.children[0].clone(), body.clone()]
            };
            branches.push(SyntaxNode::new(
                SyntaxKind::ElseClause,
                case.span,
                case.token_range.clone(),
                children,
            ));
        }
    }
    let conditional = SyntaxNode::new(
        SyntaxKind::IfStatement,
        statement.span,
        statement.token_range.clone(),
        branches,
    );
    flow_if(unit, &conditional, state, paths);
}

fn flow_case(unit: &mut SemanticUnit, case: &SyntaxNode, state: &FlowEnv) -> Option<FlowStates> {
    let header = case
        .children
        .iter()
        .find(|child| child.kind != SyntaxKind::Block);
    let body = case
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::Block)?;
    let mut arm = state.clone();
    if let Some(header) = header {
        if header.kind == SyntaxKind::Binding {
            if let Some(value) = header.children.iter().rev().find(|child| {
                child.kind != SyntaxKind::Name && child.kind != SyntaxKind::TypeExpression
            }) {
                record_flow_reads(unit, value, state);
            }
            if case.kind == SyntaxKind::SelectCase
                && let Some(binding) = unit
                    .typed_bindings
                    .iter()
                    .find(|binding| binding.span == header.span)
            {
                let identity = state
                    .binding_ids
                    .get(&binding.name)
                    .copied()
                    .unwrap_or(binding.span);
                if let Some(previous) = state.binding_ids.get(&binding.name).copied() {
                    unit.flow_replacements.insert(header.span, previous);
                }
                unit.flow_binding_ids.insert(
                    (header.span.file, header.span.start, header.span.end),
                    identity,
                );
                arm.types
                    .insert(binding.name.clone(), binding.value_type.clone());
                arm.uncertain.remove(&binding.name);
                arm.binding_ids.insert(binding.name.clone(), identity);
                arm.origins
                    .insert(binding.name.clone(), BTreeSet::from([identity]));
            }
        } else {
            record_flow_reads(unit, header, state);
        }
    }
    if case.kind == SyntaxKind::MatchCase
        && let Some(parameters) = case
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::ParameterList)
    {
        for parameter in &parameters.children {
            if let Some(binding) = unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == parameter.span)
            {
                arm.types
                    .insert(binding.name.clone(), binding.value_type.clone());
                arm.binding_ids.insert(binding.name.clone(), binding.span);
                arm.origins
                    .insert(binding.name.clone(), BTreeSet::from([binding.span]));
                arm.uncertain.remove(&binding.name);
            }
        }
    }
    Some(flow_block(unit, body, arm))
}

fn flow_cases(
    unit: &mut SemanticUnit,
    statement: &SyntaxNode,
    state: &FlowEnv,
    paths: &mut FlowStates,
) {
    if statement.kind == SyntaxKind::SwitchStatement && statement.switch_selector().is_none() {
        flow_predicate_switch(unit, statement, state, paths);
        return;
    }
    if let Some(selector) = statement.switch_selector() {
        record_flow_reads(unit, selector, state);
    } else if statement.kind != SyntaxKind::SwitchStatement {
        record_flow_reads(unit, statement.children.first().unwrap_or(statement), state);
    }
    // Valid enum matches cover every variant; enum validation rejects
    // missing coverage (including guarded-only arms).
    let exhaustive =
        statement.kind != SyntaxKind::SwitchStatement || statement.switch_has_default();
    let mut cases = Vec::new();
    for case in &statement.children {
        if !matches!(
            case.kind,
            SyntaxKind::SelectCase
                | SyntaxKind::MatchCase
                | SyntaxKind::ElseClause
                | SyntaxKind::SwitchCase
        ) {
            continue;
        }
        if let Some(branch) = flow_case(unit, case, state) {
            cases.push(branch);
        }
    }
    if !exhaustive {
        cases.push(FlowStates::from([(FlowExit::Normal, state.clone())]));
    }
    let joined = merge_flow_states(unit, statement.span, cases);
    if let Some(env) = joined.get(&FlowExit::Normal) {
        record_join_for_env(unit, statement, env);
    }
    merge_into_paths(unit, statement.span, paths, joined);
}

fn record_loop_header_reads(unit: &mut SemanticUnit, statement: &SyntaxNode, state: &FlowEnv) {
    for expression in statement.children.iter().filter(|child| {
        !matches!(
            child.kind,
            SyntaxKind::Block
                | SyntaxKind::ForTarget
                | SyntaxKind::Binding
                | SyntaxKind::Assignment
                | SyntaxKind::PostfixExpression
        )
    }) {
        record_flow_reads(unit, expression, state);
    }
}

fn loop_entry(
    unit: &mut SemanticUnit,
    statement: &SyntaxNode,
    mut state: FlowEnv,
    paths: &mut FlowStates,
) -> Option<(FlowEnv, bool)> {
    let initializer = statement
        .children
        .iter()
        .find(|child| matches!(child.kind, SyntaxKind::Binding | SyntaxKind::Assignment));
    let has_initializer = initializer.is_some();
    if statement.kind == SyntaxKind::ForStatement
        && let Some(initializer) = initializer
    {
        let mut entry_paths = FlowStates::new();
        flow_assignment(unit, initializer, state, &mut entry_paths);
        let Some(normal) = entry_paths.remove(&FlowExit::Normal) else {
            merge_into_paths(unit, statement.span, paths, entry_paths);
            return None;
        };
        state = normal;
        merge_into_paths(unit, statement.span, paths, entry_paths);
    }
    Some((state, has_initializer))
}

fn dead_iteration_locals(
    unit: &SemanticUnit,
    target: Option<&SyntaxNode>,
    state: &FlowEnv,
) -> Vec<(String, Span)> {
    target
        .into_iter()
        .flat_map(|target| &target.children)
        .filter(|name| {
            state
                .dead_iteration_outputs
                .as_ref()
                .is_some_and(|dead| dead.contains(&name.span))
        })
        .map(|name| (node_text(&unit.source, name).to_owned(), name.span))
        .collect()
}

fn flow_loop(
    unit: &mut SemanticUnit,
    statement: &SyntaxNode,
    state: FlowEnv,
    paths: &mut FlowStates,
) {
    let Some((state, has_initializer)) = loop_entry(unit, statement, state, paths) else {
        return;
    };
    let mut head = state.clone();
    let mut break_states = Vec::new();
    let body = statement
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::Block);
    let target = statement
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::ForTarget);
    let iteration_locals = dead_iteration_locals(unit, target, &state);
    let mut exits = Vec::new();
    if statement.kind == SyntaxKind::ForStatement {
        record_loop_header_reads(unit, statement, &state);
    }
    let condition = if statement.kind == SyntaxKind::WhileStatement {
        statement.children.first()
    } else if has_initializer {
        statement.children.get(1)
    } else {
        None
    };
    if condition.is_some_and(|condition| constant_boolean(unit, condition) == Some(false)) {
        record_loop_header_reads(unit, statement, &state);
        merge_into_paths(
            unit,
            statement.span,
            paths,
            FlowStates::from([(FlowExit::Normal, state)]),
        );
        return;
    }
    loop {
        if statement.kind == SyntaxKind::WhileStatement || has_initializer {
            record_loop_header_reads(unit, statement, &head);
        }
        let mut body_entry = head.clone();
        if let Some(target) = target {
            flow_iteration_entry(unit, target, &mut body_entry);
        }
        let result = if let Some(body) = body {
            flow_block(unit, body, body_entry)
        } else {
            FlowStates::from([(FlowExit::Normal, body_entry)])
        };
        // A dead iteration result needs no post-loop carrier. Live results
        // retain the ordinary function-owned joins and availability rules.
        let result = result
            .into_iter()
            .map(|(exit, env)| (exit, leave_region(env, &head, &iteration_locals)))
            .collect::<FlowStates>();
        if let Some(break_state) = result.get(&FlowExit::Break) {
            break_states.push(break_state.clone());
        }
        exits.extend(
            result
                .iter()
                .filter(|(exit, _)| matches!(exit, FlowExit::Return | FlowExit::Throw))
                .map(|(exit, env)| FlowStates::from([(*exit, env.clone())])),
        );
        let backedge = result
            .iter()
            .filter(|(exit, _)| matches!(exit, FlowExit::Normal | FlowExit::Continue))
            .map(|(_, env)| env.clone())
            .collect::<Vec<_>>();
        for env in &backedge {
            for update in statement
                .children
                .iter()
                .filter(|child| child.kind == SyntaxKind::PostfixExpression)
            {
                record_flow_reads(unit, update, env);
            }
        }
        if backedge.is_empty() {
            break;
        }
        // The ordinary reaching join promotes every assigned back-edge name,
        // preserving its canonical identity and entry-path uncertainty. Break,
        // return, and nested-function assignments cannot enter this loop head.
        let mut next = vec![state.clone()];
        next.extend(backedge);
        let joined = merge_envs(unit, statement.span, next);
        if joined == head {
            break;
        }
        head = joined;
    }
    let mut after = vec![state];
    after.push(head);
    after.extend(break_states);
    exits.push(FlowStates::from([(
        FlowExit::Normal,
        merge_envs(unit, statement.span, after),
    )]));
    let joined = merge_flow_states(unit, statement.span, exits);
    if let Some(env) = joined.get(&FlowExit::Normal) {
        record_join_for_env(unit, statement, env);
    }
    merge_into_paths(unit, statement.span, paths, joined);
}

fn assignment_destination_type(
    unit: &SemanticUnit,
    state: &FlowEnv,
    name: &str,
) -> Option<ValueType> {
    let identity = state.binding_ids.get(name)?;
    let declared = unit.flow_binding_types.get(identity).or_else(|| {
        unit.typed_bindings
            .iter()
            .find(|binding| binding.span == *identity)
            .map(|binding| &binding.value_type)
    })?;
    if matches!(declared, ValueType::Optional(_)) {
        Some(declared.clone())
    } else {
        state
            .types
            .get(name)
            .cloned()
            .or_else(|| Some(declared.clone()))
    }
}

fn is_region_acquisition(unit: &SemanticUnit, statement: &SyntaxNode) -> bool {
    let Some(binding) = unit
        .typed_bindings
        .iter()
        .find(|binding| binding.span == statement.span)
    else {
        return false;
    };
    binding
        .scope
        .and_then(|scope| super::ownership::find_node_by_span(&unit.tree.root, scope))
        .is_some_and(|region| {
            region.kind == SyntaxKind::WithRegion
                && region
                    .children
                    .first()
                    .is_some_and(|acquisition| acquisition.span == statement.span)
        })
}

fn assignment_flow_value(
    unit: &SemanticUnit,
    statement: &SyntaxNode,
    target: &SyntaxNode,
    value: Option<&SyntaxNode>,
    state: &FlowEnv,
) -> (String, bool, Option<ValueType>) {
    let name = node_text(&unit.source, target).to_owned();
    let region_acquisition = is_region_acquisition(unit, statement);
    let plain_assignment = !region_acquisition
        && (statement.kind == SyntaxKind::Assignment
            || (state.binding_ids.contains_key(&name)
                && !statement
                    .children
                    .iter()
                    .any(|child| child.kind == SyntaxKind::TypeExpression)));
    let value_type = value.and_then(|value| {
        let declared_union = unit.typed_bindings.iter().find(|binding| {
            binding.destination_arms.len() > 1
                && binding
                    .destination_arms
                    .iter()
                    .any(|arm| !super::types::is_numeric(*arm))
                && (binding.span == statement.span
                    || plain_assignment && state.binding_ids.get(&name) == Some(&binding.span))
        });
        if let Some(binding) = declared_union {
            return Some(ValueType::Union(
                binding
                    .destination_arms
                    .iter()
                    .copied()
                    .map(ValueType::Scalar)
                    .collect(),
            ));
        }
        plain_assignment
            .then(|| assignment_destination_type(unit, state, &name))
            .flatten()
            .or_else(|| {
                unit.typed_bindings
                    .iter()
                    .find(|binding| binding.span == statement.span)
                    .map(|binding| binding.value_type.clone())
            })
            .or_else(|| {
                infer_value_type(unit, value, &unit.typed_bindings)
                    .ok()
                    .flatten()
            })
    });
    (name, plain_assignment, value_type)
}

fn assignment_writes_through_reference(
    unit: &SemanticUnit,
    statement: &SyntaxNode,
    state: &FlowEnv,
) -> bool {
    if statement.kind != SyntaxKind::Assignment {
        return false;
    }
    let Some(target) = statement.assignment_target() else {
        return false;
    };
    state
        .binding_ids
        .get(node_text(&unit.source, target))
        .is_some_and(|declaration| *declaration != statement.span)
        && matches!(
            assignment_destination_type(unit, state, node_text(&unit.source, target)),
            Some(ValueType::MutableReference(_))
        )
}

fn record_assignment_reads(
    unit: &mut SemanticUnit,
    statement: &SyntaxNode,
    value: Option<&SyntaxNode>,
    state: &FlowEnv,
) {
    if statement.kind == SyntaxKind::Assignment
        && let Some(destination) = statement.assignment_target()
        && (destination.kind != SyntaxKind::Name
            || assignment_writes_through_reference(unit, statement, state))
    {
        // Evaluate a destination's receiver/index or exclusive handle without
        // treating replacement of its payload as replacement of that handle.
        record_flow_reads(unit, destination, state);
    }
    if let Some(value) = value {
        record_flow_reads(unit, value, state);
    }
}

fn assignment_target_and_value(
    statement: &SyntaxNode,
) -> (Option<&SyntaxNode>, Option<&SyntaxNode>) {
    let target = statement
        .assignment_target()
        .filter(|child| child.kind == SyntaxKind::Name);
    let value = if statement.kind == SyntaxKind::Binding {
        super::ownership::binding_initializer(statement)
    } else {
        statement.children.get(1)
    };
    (target, value)
}

fn binding_carrier_type(binding: &TypedBinding, value_type: &ValueType) -> ValueType {
    if binding.destination_arms.len() <= 1 {
        value_type.clone()
    } else {
        ValueType::Union(
            binding
                .destination_arms
                .iter()
                .copied()
                .map(ValueType::Scalar)
                .collect(),
        )
    }
}

fn flow_assignment(
    unit: &mut SemanticUnit,
    statement: &SyntaxNode,
    state: FlowEnv,
    paths: &mut FlowStates,
) {
    let mut outcomes = Vec::new();
    analyze_nested_function_flow(unit, statement, &state);
    let (target, value) = assignment_target_and_value(statement);
    record_assignment_reads(unit, statement, value, &state);
    // Writing through an exclusive handle reads that handle; it does not
    // replace its identity, initialization state, or reference provenance.
    if assignment_writes_through_reference(unit, statement, &state) {
        merge_into_paths(
            unit,
            statement.span,
            paths,
            FlowStates::from([(FlowExit::Normal, state)]),
        );
        return;
    }
    if let Some(target) = target.filter(|target| node_text(&unit.source, target) != "_") {
        let (name, plain_assignment, value_type) =
            assignment_flow_value(unit, statement, target, value, &state);
        if let Some(previous) = state.binding_ids.get(&name).copied() {
            unit.flow_replacements.insert(statement.span, previous);
        }
        let mut next = state;
        if let Some(value_type) = value_type {
            if let Some(carrier) = next
                .binding_ids
                .get(&name)
                .copied()
                .filter(|_| next.carrier_types.contains_key(&name))
            {
                let accumulated =
                    union_flow_types([next.carrier_types[&name].clone(), value_type.clone()])
                        .unwrap_or(value_type.clone());
                next.carrier_types.insert(name.clone(), accumulated.clone());
                unit.flow_binding_types.insert(carrier, accumulated);
            } else if (!plain_assignment
                && next.binding_ids.get(&name).is_none_or(|identity| {
                    next.types
                        .get(&name)
                        .or_else(|| unit.flow_binding_types.get(identity))
                        != Some(&value_type)
                })
                || !next.binding_ids.contains_key(&name))
                && let Some(binding) = unit
                    .typed_bindings
                    .iter()
                    .find(|binding| binding.span == statement.span)
            {
                next.binding_ids.insert(name.clone(), binding.span);
                next.origins
                    .insert(name.clone(), BTreeSet::from([binding.span]));
                let storage = binding_carrier_type(binding, &value_type);
                unit.flow_binding_types.insert(binding.span, storage);
            }
            if !next.binding_ids.contains_key(&name)
                && let Some(binding) = unit.typed_bindings.iter().rev().find(|binding| {
                    binding.name == name
                        && binding.value_type == value_type
                        && binding.is_visible_at(unit.source.id(), target.span.start)
                })
            {
                next.binding_ids.insert(name.clone(), binding.span);
                next.origins
                    .insert(name.clone(), BTreeSet::from([binding.span]));
            }
            record_assignment_origin(unit, statement, target, &name, &mut next);
            unit.flow_types.insert(
                (
                    statement.span.file,
                    statement.span.start,
                    statement.span.end,
                ),
                value_type.clone(),
            );
            next.types.insert(name.clone(), value_type);
            next.uncertain.remove(&name);
        } else if value.is_none()
            && let Some(binding) = unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == statement.span)
        {
            next.binding_ids.insert(name.clone(), binding.span);
            next.origins
                .insert(name.clone(), BTreeSet::from([binding.span]));
            unit.flow_binding_types
                .insert(binding.span, binding.value_type.clone());
            record_assignment_origin(unit, statement, target, &name, &mut next);
        }
        outcomes.push(FlowStates::from([(FlowExit::Normal, next)]));
    } else {
        outcomes.push(FlowStates::from([(FlowExit::Normal, state)]));
    }
    let joined = merge_flow_states(unit, statement.span, outcomes);
    merge_into_paths(unit, statement.span, paths, joined);
}

fn flow_iteration_entry(unit: &mut SemanticUnit, target: &SyntaxNode, body_entry: &mut FlowEnv) {
    for name in &target.children {
        let name_text = node_text(&unit.source, name).to_owned();
        if name_text == "_" {
            continue;
        }
        if let Some(binding) = unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == name.span)
        {
            let separate = body_entry
                .dead_iteration_outputs
                .as_ref()
                .is_some_and(|dead| dead.contains(&name.span));
            let identity = if separate {
                binding.span
            } else {
                body_entry
                    .binding_ids
                    .get(&name_text)
                    .copied()
                    .unwrap_or(binding.span)
            };
            let carrier = (!separate)
                .then(|| {
                    union_flow_types(
                        body_entry
                            .carrier_types
                            .get(&name_text)
                            .or_else(|| body_entry.types.get(&name_text))
                            .cloned()
                            .into_iter()
                            .chain(std::iter::once(binding.value_type.clone())),
                    )
                })
                .flatten();
            body_entry
                .types
                .insert(name_text.clone(), binding.value_type.clone());
            body_entry.binding_ids.insert(name_text.clone(), identity);
            body_entry
                .origins
                .insert(name_text.clone(), BTreeSet::from([binding.span]));
            body_entry.carrier_types.remove(&name_text);
            if let Some(carrier) = carrier {
                unit.flow_binding_types.insert(identity, carrier.clone());
                body_entry.carrier_types.insert(name_text.clone(), carrier);
            }
        }
        if let Some(identity) = body_entry.binding_ids.get(&name_text).copied() {
            unit.flow_binding_ids
                .insert((name.span.file, name.span.start, name.span.end), identity);
            body_entry.uncertain.remove(&name_text);
        }
    }
}

fn record_assignment_origin(
    unit: &mut SemanticUnit,
    statement: &SyntaxNode,
    target: &SyntaxNode,
    name: &str,
    next: &mut FlowEnv,
) {
    if let Some(identity) = next.binding_ids.get(name).copied() {
        if next.uncertain.contains(name)
            && let Some(previous) = unit.flow_replacements.get(&statement.span).copied()
            && previous != identity
        {
            unit.flow_availability.insert(
                (previous.file, previous.start, previous.end),
                FlowAvailability::MayBeUnassigned,
            );
        }
        unit.flow_binding_ids.insert(
            (
                statement.span.file,
                statement.span.start,
                statement.span.end,
            ),
            identity,
        );
        unit.flow_binding_ids.insert(
            (target.span.file, target.span.start, target.span.end),
            identity,
        );
    }
    // Value provenance belongs to every reaching write, not only writes that
    // introduce a TypedBinding. Storage identity stays in flow_binding_ids;
    // retaining the old declaration here loses replacement lenders when a
    // later alias reads an ordinary assignment.
    let origins = BTreeSet::from([statement.span]);
    unit.flow_read_bindings
        .entry((target.span.file, target.span.start, target.span.end))
        .or_default()
        .extend(&origins);
    next.origins.insert(name.to_owned(), origins);
}

#[cfg(test)]
mod tests {
    use super::FINALIZER_TRANSFERS;
    use std::fmt::Write;

    #[test]
    fn compatible_finalizer_transfers_scale() {
        let [shallow, deep] = [3, 8].map(|depth| {
            let mut source = String::from("namespace app\n\nfunction trial; stop bool\n");
            for level in 1..=depth {
                let indent = "    ".repeat(level);
                writeln!(
                    source,
                    "{indent}try\n{indent}    if stop\n{indent}        return\n{indent}finally",
                )
                .unwrap();
            }
            writeln!(source, "{}print; 'cleanup'", "    ".repeat(depth + 1)).unwrap();
            source.push_str("\nfunction main;\n    trial; false\n");

            FINALIZER_TRANSFERS.set(0);
            crate::compile("finalizer-transfers.trn", source).unwrap();
            FINALIZER_TRANSFERS.get()
        });
        assert!(
            shallow > 0 && deep > shallow && deep <= 3 * shallow,
            "{shallow} vs {deep} transfers"
        );
    }
}
