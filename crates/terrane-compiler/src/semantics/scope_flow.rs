// Reaching-path facts, loop fixed points, and function-owned storage identities.
use super::prelude::*;
fn canonical_binding_span(unit: &SemanticUnit, name: &str, position: usize) -> Option<Span> {
    let function_span = unit
        .enclosing_function_spans
        .get(&position)
        .copied()
        .flatten()?;
    let scope = unit
        .bindings_named(name)
        .filter_map(|binding| binding.scope)
        .filter(|scope| {
            scope.file == function_span.file
                && scope.start <= position
                && position <= scope.end
                && scope.start <= function_span.start
                && function_span.end <= scope.end
        })
        .max_by_key(|scope| scope.start)?;
    unit.bindings_named(name)
        .filter(|binding| binding.scope == Some(scope))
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
        let binding = unit.binding_by_span(node.span);
        let previous = unit
            .flow_binding_ids
            .get(&key)
            .copied()
            .or_else(|| binding.map(|b| b.span));
        let written_type = binding
            .map(|binding| &binding.value_type)
            .or_else(|| unit.flow_types.get(&key));
        let storage_type = unit.flow_binding_types.get(&identity).or_else(|| {
            unit.binding_by_span(identity)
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
                env.context
                    .as_ref()
                    .map(|context| &context.dead_iteration_outputs),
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
    if node.kind == SyntaxKind::Binding {
        // Both names in `item string = other` have the syntax role "name".
        // Only the initializer reads a value before the new store commits.
        return super::ownership::binding_initializer(node)
            .is_some_and(|initializer| initializer.span == child.span);
    }
    !(is_argument_label(node, index, child)
        || (node.kind == SyntaxKind::ConstructionExpression && index == 0)
        || matches!(
            node.kind.child_field(index, child.kind),
            "member" | "target" | "type" | "variant"
        ))
}

fn record_flow_reads(unit: &mut SemanticUnit, node: &SyntaxNode, active: &FlowEnv) {
    if matches!(
        node.kind,
        SyntaxKind::CallExpression | SyntaxKind::ConstructionExpression
    ) {
        // A call can re-enter the program before even the enclosing assignment
        // commits. A callback need not mention the global at this call site.
        active.expose_globals(unit);
    }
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

// Both inventories belong to the unit, not an individual reaching path.
#[derive(Debug, Default)]
struct FlowContext {
    dead_iteration_outputs: BTreeSet<Span>,
    finalizer_names: std::sync::OnceLock<FinalizerNames>,
}

#[derive(Debug, Default)]
struct FinalizerNames {
    names: BTreeMap<String, Vec<usize>>,
    opaque: Vec<usize>,
}

impl FinalizerNames {
    fn new(unit: &SemanticUnit) -> Self {
        fn visit(unit: &SemanticUnit, node: &SyntaxNode, index: &mut FinalizerNames) {
            match node.kind {
                SyntaxKind::Name => index
                    .names
                    .entry(node_text(&unit.source, node).to_owned())
                    .or_default()
                    .push(node.span.start),
                // Embedded Rust may refer to storage without a Terrane Name.
                // Select can introduce a write stamped with an incoming carrier
                // identity rather than the location of the write.
                SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock | SyntaxKind::SelectCase => {
                    index.opaque.push(node.span.start);
                }
                _ => {}
            }
            for child in &node.children {
                visit(unit, child, index);
            }
        }
        let mut index = Self::default();
        visit(unit, &unit.tree.root, &mut index);
        for binding in &unit.typed_bindings {
            index
                .names
                .entry(binding.name.clone())
                .or_default()
                .push(binding.span.start);
        }
        for positions in index.names.values_mut() {
            positions.sort_unstable();
            positions.dedup();
        }
        index.opaque.sort_unstable();
        index
    }

    fn intersects(positions: &[usize], region: Span) -> bool {
        positions
            .get(positions.partition_point(|&position| position < region.start))
            .is_some_and(|&position| position < region.end)
    }
}

#[derive(Clone, Debug, Default)]
struct FlowEnv {
    types: BTreeMap<String, ValueType>,
    binding_ids: BTreeMap<String, Span>,
    carrier_types: BTreeMap<String, ValueType>,
    uncertain: BTreeSet<String>,
    origins: BTreeMap<String, BTreeSet<Span>>,
    // Only global writes need observation across invocations. Keep them out
    // of local read provenance: an increment reads one value and writes another.
    global_writes: BTreeMap<Span, BTreeSet<Span>>,
    context: Option<std::sync::Arc<FlowContext>>,
}

impl PartialEq for FlowEnv {
    fn eq(&self, other: &Self) -> bool {
        // Paths compared within a function share the immutable pass context.
        self.same_storage(other) && self.origins == other.origins
    }
}

impl Eq for FlowEnv {}

impl FlowEnv {
    fn record_global_write(&mut self, unit: &SemanticUnit, store: Span) {
        if let Some(&declaration) = unit.global_stores.declarations.get(&store) {
            self.global_writes
                .insert(declaration, BTreeSet::from([store]));
        }
    }

    fn merge_global_writes(&mut self, paths: Vec<Self>) {
        for path in paths {
            if self.global_writes.is_empty() {
                self.global_writes = path.global_writes;
                continue;
            }
            for (declaration, stores) in path.global_writes {
                self.global_writes
                    .entry(declaration)
                    .or_default()
                    .extend(stores);
            }
        }
    }

    fn expose_globals(&self, unit: &mut SemanticUnit) {
        unit.global_stores
            .exposed
            .extend(self.global_writes.values().flatten());
    }

    fn take_unmentioned(&mut self, index: &FinalizerNames, region: Span) -> Self {
        let unmentioned = |name: &String| {
            index
                .names
                .get(name)
                .is_none_or(|positions| !FinalizerNames::intersects(positions, region))
        };
        Self {
            types: self
                .types
                .extract_if(.., |name, _| unmentioned(name))
                .collect(),
            binding_ids: self
                .binding_ids
                .extract_if(.., |name, _| unmentioned(name))
                .collect(),
            carrier_types: self
                .carrier_types
                .extract_if(.., |name, _| unmentioned(name))
                .collect(),
            uncertain: self.uncertain.extract_if(.., unmentioned).collect(),
            origins: self
                .origins
                .extract_if(.., |name, _| unmentioned(name))
                .collect(),
            // An unmentioned global can still be observed by a finalizer call.
            global_writes: BTreeMap::new(),
            context: None,
        }
    }

    fn restore_unmentioned(&mut self, mut other: Self) {
        self.types.append(&mut other.types);
        self.binding_ids.append(&mut other.binding_ids);
        self.carrier_types.append(&mut other.carrier_types);
        self.uncertain.append(&mut other.uncertain);
        self.origins.append(&mut other.origins);
    }

    fn same_storage(&self, other: &Self) -> bool {
        self.types == other.types
            && self.binding_ids == other.binding_ids
            && self.carrier_types == other.carrier_types
            && self.uncertain == other.uncertain
            && self.global_writes == other.global_writes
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
            unit.binding_by_span(*identity)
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
            let mut merged = FlowEnv {
                context: envs[0].context.clone(),
                ..FlowEnv::default()
            };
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
            merged.merge_global_writes(envs);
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
        // Declaring a nested function does not invoke it.
        active.global_writes.clear();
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
            flow_function_body(unit, body, active);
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

fn flow_function_body(unit: &mut SemanticUnit, body: &SyntaxNode, initial: FlowEnv) {
    // Observe actual completions after loop exits and finalizers, not the
    // source position of a return or break that may still cross a write.
    for state in flow_block(unit, body, initial).values() {
        state.expose_globals(unit);
    }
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
                let mut state = state;
                if statement.kind == SyntaxKind::PostfixExpression {
                    state.record_global_write(unit, statement.span);
                }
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
    .unwrap_or_default()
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
            let Some(binding) = unit.binding_by_span(name.span) else {
                continue;
            };
            let needs_join = unit.bindings_named(&binding.name).any(|other| {
                other.scope == binding.scope && other.value_type != binding.value_type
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
    let mut context = std::sync::Arc::new(FlowContext::default());
    loop {
        unit.rust_storage_names.take();
        unit.plain_field_roots.take();
        unit.flow_types.clear();
        unit.flow_binding_ids.clear();
        unit.flow_binding_types.clear();
        unit.flow_availability.clear();
        unit.uncertain_reads.take();
        unit.mutations.conditional_updates.clear();
        unit.flow_replacements.clear();
        unit.flow_read_bindings.clear();
        unit.global_stores.exposed.clear();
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
            let mut active = FlowEnv {
                context: Some(context.clone()),
                ..FlowEnv::default()
            };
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
                flow_function_body(unit, block, active);
                validate_assignment_block(unit, block, &mut declared, &mut assigned)?;
            }
        }
        if !context.dead_iteration_outputs.is_empty() {
            break;
        }
        let mut dead = BTreeSet::new();
        collect_dead_iteration_outputs(unit, &tree.root, &mut dead);
        if dead.is_empty() {
            break;
        }
        context = std::sync::Arc::new(FlowContext {
            dead_iteration_outputs: dead,
            finalizer_names: std::sync::OnceLock::new(),
        });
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
            && let Some(index) = unit.binding_index_at(alias.span)
        {
            let binding = &unit.typed_bindings[index];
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
    pub(super) static FINALIZER_GRAPH_EDGES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn transfer_finalizer(unit: &mut SemanticUnit, finally: &SyntaxNode, entry: FlowEnv) -> FlowStates {
    #[cfg(test)]
    FINALIZER_TRANSFERS.with(|count| count.set(count.get() + 1));
    flow_block(unit, finally, entry)
}

struct FinalizerPath {
    exit: FlowExit,
    entry: FlowEnv,
    untouched: FlowEnv,
}

impl FinalizerPath {
    fn resume(self, states: FlowStates, finalized: &mut Vec<FlowStates>) {
        let count = states.len();
        let mut untouched = self.untouched;
        for (index, (exit, mut state)) in states.into_iter().enumerate() {
            state.restore_unmentioned(if index + 1 == count {
                std::mem::take(&mut untouched)
            } else {
                untouched.clone()
            });
            let exit = if exit == FlowExit::Normal {
                self.exit
            } else {
                exit
            };
            finalized.push(FlowStates::from([(exit, state)]));
        }
    }
}

// Origins are the reaching definitions of a *single* name. If the storage,
// type and availability agree, the finalizer either carries those definitions
// through, replaces them with its own writes, or takes their union. An entry
// definition outside the finalizer cannot be regenerated by an internal write.
// Keep exact transfer for overlapping origins (e.g. a loop backedge) and for
// an empty vs. nonempty origin set, which can affect narrowing at a flow join.
// In particular, joined_flow_value_type only compares origin sets for the
// same name within one transfer. Substituting another nonempty external set
// preserves every such equality: two sets are equal exactly when both have
// (or both lack) the entry definitions and have the same internal writes.
fn combine_finalizer_origins(
    pending: &[FinalizerPath],
    region: Span,
) -> Option<BTreeMap<String, BTreeSet<Span>>> {
    let first = &pending[0].entry;
    let outside = |origin: &Span| {
        origin.file != region.file || origin.start < region.start || region.end < origin.end
    };
    let mut combined = BTreeMap::<String, BTreeSet<Span>>::new();
    for path in &pending[1..] {
        if !first.same_storage(&path.entry) || first.origins.len() != path.entry.origins.len() {
            return None;
        }
        for (name, initial) in &first.origins {
            let other = path.entry.origins.get(name)?;
            if initial != other {
                if initial.is_empty()
                    || other.is_empty()
                    || !initial.iter().all(outside)
                    || !other.iter().all(outside)
                {
                    return None;
                }
                combined
                    .entry(name.clone())
                    .or_insert_with(|| initial.clone())
                    .extend(other);
            }
        }
    }
    Some(combined)
}

fn transfer_compatible_finalizer(
    unit: &mut SemanticUnit,
    finally: &SyntaxNode,
    mut pending: Vec<FinalizerPath>,
    origins: &BTreeMap<String, BTreeSet<Span>>,
) -> Vec<FlowStates> {
    let mut input = std::mem::take(&mut pending[0].entry);
    for (name, joined) in origins {
        let initial = input.origins.insert(name.clone(), joined.clone()).unwrap();
        pending[0].entry.origins.insert(name.clone(), initial);
    }
    let mut states = transfer_finalizer(unit, finally, input);
    let mut finalized = Vec::new();
    let count = pending.len();
    for (index, path) in pending.into_iter().enumerate() {
        let mut result = if index + 1 == count {
            std::mem::take(&mut states)
        } else {
            states.clone()
        };
        for state in result.values_mut() {
            for (name, joined) in origins {
                if let Some(writes) = state.origins.get_mut(name)
                    && !writes.is_disjoint(joined)
                {
                    writes.retain(|origin| !joined.contains(origin));
                    writes.extend(&path.entry.origins[name]);
                }
            }
        }
        path.resume(result, &mut finalized);
    }
    finalized
}

fn flow_finally(
    unit: &mut SemanticUnit,
    finally: &SyntaxNode,
    outcomes: Vec<FlowStates>,
) -> Vec<FlowStates> {
    let mut pending = outcomes
        .into_iter()
        .flatten()
        .map(|(exit, entry)| FinalizerPath {
            exit,
            entry,
            untouched: FlowEnv::default(),
        })
        .collect::<Vec<_>>();
    let Some(first) = pending.first() else {
        return Vec::new();
    };
    // Strip pass-through storage only when actually needed. Otherwise common
    // equal-input finalizers need neither the index nor a projected environment.
    if pending[1..].iter().any(|path| path.entry != first.entry) {
        let context = first.entry.context.clone().expect("active flow context");
        let names = context
            .finalizer_names
            .get_or_init(|| FinalizerNames::new(unit));
        if !FinalizerNames::intersects(&names.opaque, finally.span) {
            for path in &mut pending {
                path.untouched = path.entry.take_unmentioned(names, finally.span);
            }
            if let Some(origins) = combine_finalizer_origins(&pending, finally.span) {
                return transfer_compatible_finalizer(unit, finally, pending, &origins);
            }
        }
    }
    // A true distinction in the facts used by this finalizer needs its own
    // transfer. Deduplicate exact inputs, but never deduplicate destinations.
    let mut entries = Vec::<(FlowEnv, usize)>::new();
    let pending = pending
        .into_iter()
        .map(|mut path| {
            let entry =
                if let Some(index) = entries.iter().position(|(entry, _)| *entry == path.entry) {
                    entries[index].1 += 1;
                    index
                } else {
                    entries.push((std::mem::take(&mut path.entry), 1));
                    entries.len() - 1
                };
            (path, entry)
        })
        .collect::<Vec<_>>();
    let shared_entries =
        (entries.len() > 1).then(|| entries.iter().map(|(env, _)| env.clone()).collect());
    let mut transfers = entries
        .into_iter()
        .map(|(entry, count)| (transfer_finalizer(unit, finally, entry), count))
        .collect::<Vec<_>>();
    let mut finalized = Vec::new();
    for (path, entry) in pending {
        let (states, remaining) = &mut transfers[entry];
        *remaining -= 1;
        let states = if *remaining == 0 {
            std::mem::take(states)
        } else {
            states.clone()
        };
        path.resume(states, &mut finalized);
    }
    if let Some(entries) = shared_entries {
        // Source-point facts must describe all entries, not the last
        // completion's particular narrowing.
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
                && let Some(index) = unit.binding_index_at(header.span)
            {
                let binding = &unit.typed_bindings[index];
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
            if let Some(binding) = unit.binding_by_span(parameter.span) {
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
                .context
                .as_ref()
                .is_some_and(|context| context.dead_iteration_outputs.contains(&name.span))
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
        let mut backedge = result
            .iter()
            .filter(|(exit, _)| matches!(exit, FlowExit::Normal | FlowExit::Continue))
            .map(|(_, env)| env.clone())
            .collect::<Vec<_>>();
        for env in &mut backedge {
            for update in statement
                .children
                .iter()
                .filter(|child| child.kind == SyntaxKind::PostfixExpression)
            {
                record_flow_reads(unit, update, env);
                env.record_global_write(unit, update.span);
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
        unit.binding_by_span(*identity)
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
    let Some(binding) = unit.binding_by_span(statement.span) else {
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
        let previous = state.binding_ids.get(&name).filter(|_| plain_assignment);
        let declared_union = unit
            .binding_indices_at(statement.span)
            .iter()
            .chain(
                previous
                    .into_iter()
                    .flat_map(|&span| unit.binding_indices_at(span)),
            )
            .copied()
            .filter(|&index| {
                let arms = &unit.typed_bindings[index].destination_arms;
                arms.len() > 1 && arms.iter().any(|arm| !super::types::is_numeric(*arm))
            })
            .min()
            .map(|index| &unit.typed_bindings[index]);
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
                unit.binding_by_span(statement.span)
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
        next.record_global_write(unit, statement.span);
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
                && let Some(index) = unit.binding_index_at(statement.span)
            {
                let binding = &unit.typed_bindings[index];
                next.binding_ids.insert(name.clone(), binding.span);
                next.origins
                    .insert(name.clone(), BTreeSet::from([binding.span]));
                let storage = binding_carrier_type(binding, &value_type);
                unit.flow_binding_types.insert(binding.span, storage);
            }
            if !next.binding_ids.contains_key(&name)
                && let Some(binding) = unit.bindings_named(&name).rev().find(|binding| {
                    binding.value_type == value_type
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
            && let Some(index) = unit.binding_index_at(statement.span)
        {
            let binding = &unit.typed_bindings[index];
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
        if let Some(index) = unit.binding_index_at(name.span) {
            let binding = &unit.typed_bindings[index];
            let separate = body_entry
                .context
                .as_ref()
                .is_some_and(|context| context.dead_iteration_outputs.contains(&name.span));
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
        {
            if previous == identity {
                // Only a later update must find an existing shared handle.
                // A declaration revisited via a loop backedge initializes a
                // fresh handle and must not keep the previous payload alive.
                if statement.span != identity {
                    unit.mutations.conditional_updates.insert(identity);
                }
            } else {
                unit.flow_availability.insert(
                    (previous.file, previous.start, previous.end),
                    FlowAvailability::MayBeUnassigned,
                );
            }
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
#[path = "../../tests/finalizer_growth/cases.rs"]
mod finalizer_cases;

#[cfg(test)]
mod tests {
    use super::finalizer_cases::{Variant, distinct_finalizers};
    use super::{FINALIZER_GRAPH_EDGES, FINALIZER_TRANSFERS};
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

    #[test]
    fn distinct_finalizer_work_scales() {
        for variant in Variant::ALL {
            let [(shallow, shallow_edges), (deep, deep_edges)] = [4, 10].map(|depth| {
                FINALIZER_TRANSFERS.set(0);
                FINALIZER_GRAPH_EDGES.set(0);
                crate::compile("finalizer-work.trn", distinct_finalizers(depth, variant)).unwrap();
                (FINALIZER_TRANSFERS.get(), FINALIZER_GRAPH_EDGES.get())
            });
            assert!(
                shallow > 0 && deep > shallow && deep <= 3 * shallow,
                "{variant:?}: {shallow} vs {deep} transfers",
            );
            assert!(
                shallow_edges > 0 && deep_edges > shallow_edges && deep_edges <= 4 * shallow_edges,
                "{variant:?}: {shallow_edges} vs {deep_edges} CFG edges",
            );
        }
    }
}
