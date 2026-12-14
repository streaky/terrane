use super::prelude::*;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Root {
    Binding(Span),
    This(Span),
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct FieldPath {
    root: Root,
    fields: Vec<String>,
}

type Moves = BTreeSet<FieldPath>;

fn path_at(unit: &SemanticUnit, node: &SyntaxNode) -> Option<FieldPath> {
    let node = super::types::ungrouped_expression(node);
    if node.kind == SyntaxKind::Name {
        if node_text(&unit.source, node) == "this" {
            let owner = unit
                .functions_containing(node.span)
                .filter(|function| function.owner.is_some())
                .min_by_key(|function| function.span.end - function.span.start)?;
            return Some(FieldPath {
                root: Root::This(owner.span),
                fields: Vec::new(),
            });
        }
        let span = unit
            .flow_binding_ids
            .get(&(node.span.file, node.span.start, node.span.end))
            .copied()
            .or_else(|| {
                unit.typed_bindings
                    .iter()
                    .rev()
                    .find(|binding| {
                        binding.name == node_text(&unit.source, node)
                            && binding.is_visible_at(unit.source.id(), node.span.start)
                    })
                    .map(|binding| binding.span)
            })?;
        return Some(FieldPath {
            root: Root::Binding(span),
            fields: Vec::new(),
        });
    }
    if node.kind != SyntaxKind::MemberExpression {
        return None;
    }
    let [receiver, member] = node.children.as_slice() else {
        return None;
    };
    let mut path = path_at(unit, receiver)?;
    path.fields.push(node_text(&unit.source, member).to_owned());
    Some(path)
}

fn field_owner(
    unit: &SemanticUnit,
    access: &SyntaxNode,
) -> Result<Option<ObjectIdentity>, SemanticFailure> {
    let Some(receiver) = access.children.first() else {
        return Ok(None);
    };
    let Some(ty) = infer_value_type(unit, receiver, &unit.typed_bindings)? else {
        return Ok(None);
    };
    let mut ty = &ty;
    loop {
        match ty {
            ValueType::Reference(inner)
            | ValueType::MutableReference(inner)
            | ValueType::SharedReference(inner) => {
                ty = inner.value_type_ref();
            }
            ValueType::Optional(inner) => ty = inner,
            ValueType::Object(identity) => return Ok(Some(identity.clone())),
            _ => return Ok(None),
        }
    }
}

pub(crate) fn field_access_transfers(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    access: &SyntaxNode,
    implicit: bool,
) -> Result<bool, SemanticFailure> {
    let Some(owner) = field_owner(unit, access)? else {
        return Ok(false);
    };
    let Some(member) = access.children.last() else {
        return Ok(false);
    };
    let ty = match object_field_type(unit, &owner, node_text(&unit.source, member), false) {
        Some(ty) => Some(ty),
        None => infer_value_type(unit, access, &unit.typed_bindings)?,
    };
    let Some(ty) = ty else { return Ok(false) };
    if matches!(
        ty,
        ValueType::Reference(_) | ValueType::MutableReference(_) | ValueType::SharedReference(_)
    ) {
        return Ok(false);
    }
    if implicit
        && (package.native_value_is_copyable(&ty)
            || matches!(&ty, ValueType::Object(identity)
                if package.projection.item(&identity.namespace, &identity.name).is_some()
                    && super::objects::value_type_is_cloneable(package, unit, &ty)))
    {
        return Ok(false);
    }
    // Source fields have slot-taking semantics even when their value is Clone.
    let native_owner = package
        .projection
        .item(&owner.namespace, &owner.name)
        .is_some();
    if native_owner
        && (package.native_value_is_copyable(&ty)
            || super::objects::value_type_is_cloneable(package, unit, &ty))
    {
        return Ok(false);
    }
    // Native fields move directly when no reusable native conversion exists.
    if native_owner {
        return Ok(true);
    }
    Ok(!matches!(ty, ValueType::Optional(_)))
}

fn overlaps(left: &FieldPath, right: &FieldPath) -> bool {
    left.root == right.root
        && (left.fields.starts_with(&right.fields) || right.fields.starts_with(&left.fields))
}

fn check_access(
    unit: &SemanticUnit,
    path: &FieldPath,
    moved: &Moves,
    span: Span,
) -> Result<(), SemanticFailure> {
    if moved.iter().any(|old| overlaps(old, path)) {
        return Err(failure(
            &unit.source,
            "T0101",
            "use of a field or owner after a field was moved",
            span,
        ));
    }
    Ok(())
}

fn join(branches: impl IntoIterator<Item = Moves>) -> Moves {
    branches.into_iter().flatten().collect()
}

// An absent route is distinct from a reachable route with no moved fields.
type Exit = Option<Moves>;

fn merge_exit(destination: &mut Exit, source: Exit) {
    if let Some(source) = source {
        if let Some(destination) = destination {
            destination.extend(source);
        } else {
            *destination = Some(source);
        }
    }
}

#[derive(Clone, Default)]
struct FieldFlow {
    normal: bool,
    breaks: Exit,
    continues: Exit,
    terminated: Exit,
}

impl FieldFlow {
    fn normal() -> Self {
        Self {
            normal: true,
            ..Self::default()
        }
    }

    fn merge_exits(&mut self, other: Self) {
        merge_exit(&mut self.breaks, other.breaks);
        merge_exit(&mut self.continues, other.continues);
        merge_exit(&mut self.terminated, other.terminated);
    }
}

fn visit_children(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    moved: &mut Moves,
) -> Result<FieldFlow, SemanticFailure> {
    let mut flow = FieldFlow::normal();
    for (index, child) in node.children.iter().enumerate() {
        if flow.normal && super::scope_flow::is_flow_value_child(node, index, child) {
            let child_flow = visit(package, unit, child, moved)?;
            flow.normal = child_flow.normal;
            flow.merge_exits(child_flow);
        }
    }
    Ok(flow)
}

fn visit_if(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    moved: &mut Moves,
) -> Result<FieldFlow, SemanticFailure> {
    let mut flow = FieldFlow::default();
    for child in &node.children {
        if !matches!(child.kind, SyntaxKind::Block | SyntaxKind::ElseClause) {
            flow.merge_exits(visit(package, unit, child, moved)?);
        }
    }
    let mut branches = Vec::new();
    let mut has_else = false;
    for child in &node.children {
        if matches!(child.kind, SyntaxKind::Block | SyntaxKind::ElseClause) {
            has_else |= child.kind == SyntaxKind::ElseClause;
            let mut branch = moved.clone();
            let outcome = visit(package, unit, child, &mut branch)?;
            if outcome.normal {
                branches.push(branch);
            }
            flow.merge_exits(outcome);
        }
    }
    if !has_else {
        branches.push(moved.clone());
    }
    flow.normal = !branches.is_empty();
    *moved = join(branches);
    Ok(flow)
}

fn visit_loop(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    moved: &mut Moves,
) -> Result<FieldFlow, SemanticFailure> {
    let (body, condition, update, targets) = match (node.kind, node.children.as_slice()) {
        (SyntaxKind::WhileStatement, [condition, body]) => (body, Some(condition), None, None),
        (SyntaxKind::ForStatement, [initial, condition, update, body]) => {
            visit(package, unit, initial, moved)?;
            (body, Some(condition), Some(update), None)
        }
        (SyntaxKind::ForStatement, [targets, collection, body]) => {
            visit(package, unit, collection, moved)?;
            (body, None, None, Some(targets))
        }
        _ => return visit_children(package, unit, node, moved),
    };
    if let Some(condition) = condition {
        visit(package, unit, condition, moved)?;
    }
    let mut head = std::mem::take(moved);
    let mut breaks = Moves::new();
    let mut terminated = None;
    loop {
        let mut after = head.clone();
        if let Some(targets) = targets {
            for name in &targets.children {
                if let Some(path) = path_at(unit, name) {
                    after.retain(|old| old.root != path.root);
                }
            }
        }
        let flow = visit(package, unit, body, &mut after)?;
        breaks.extend(flow.breaks.into_iter().flatten());
        merge_exit(&mut terminated, flow.terminated);
        let mut backedge = flow.continues;
        if flow.normal {
            merge_exit(&mut backedge, Some(after));
        }
        let Some(mut next) = backedge else { break };
        // A real continue runs the counted update before testing the condition.
        // Neither an overridden continue nor a break executes this header.
        for header in update.into_iter().chain(condition) {
            visit(package, unit, header, &mut next)?;
        }
        if next.is_subset(&head) {
            break;
        }
        // The initial head and real backedges may exit at the condition.
        head.extend(next);
    }
    head.extend(breaks);
    *moved = head;
    Ok(FieldFlow {
        normal: true,
        terminated,
        ..FieldFlow::default()
    })
}

fn visit_cases(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    moved: &mut Moves,
) -> Result<FieldFlow, SemanticFailure> {
    let cases: Vec<_> = if node.kind == SyntaxKind::SwitchStatement {
        if let Some(selector) = node.switch_selector() {
            visit(package, unit, selector, moved)?;
        }
        node.switch_cases().collect()
    } else if node.kind == SyntaxKind::MatchStatement {
        if let Some(scrutinee) = node.children.first() {
            visit(package, unit, scrutinee, moved)?;
        }
        node.children.iter().skip(1).collect()
    } else {
        node.children.iter().collect()
    };
    for case in &cases {
        for header in case.children.iter().filter(|child| {
            child.kind != SyntaxKind::Block && child.kind != SyntaxKind::MatchCatchAll
        }) {
            visit(package, unit, header, moved)?;
        }
    }
    let mut flow = FieldFlow::default();
    let mut branches = Vec::new();
    for case in cases {
        if let Some(body) = case
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        {
            let mut branch = moved.clone();
            let outcome = visit(package, unit, body, &mut branch)?;
            if outcome.normal {
                branches.push(branch);
            }
            flow.merge_exits(outcome);
        }
    }
    if node.kind == SyntaxKind::SwitchStatement && !node.switch_has_default() {
        branches.push(moved.clone());
    }
    flow.normal = !branches.is_empty();
    *moved = join(branches);
    Ok(flow)
}

fn visit_try(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    moved: &mut Moves,
) -> Result<FieldFlow, SemanticFailure> {
    let mut flow = FieldFlow::default();
    let mut branches = Vec::new();
    let mut tried = moved.clone();
    if let Some(body) = node
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::Block)
    {
        let outcome = visit(package, unit, body, &mut tried)?;
        if outcome.normal {
            branches.push(tried.clone());
        }
        flow.merge_exits(outcome);
    }
    for clause in node
        .children
        .iter()
        .filter(|child| child.kind == SyntaxKind::CatchClause)
    {
        if let Some(body) = clause
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        {
            let mut branch = join(
                [moved.clone(), tried.clone()]
                    .into_iter()
                    .chain(flow.terminated.iter().cloned()),
            );
            let outcome = visit(package, unit, body, &mut branch)?;
            if outcome.normal {
                branches.push(branch);
            }
            flow.merge_exits(outcome);
        }
    }
    if let Some(finally) = node
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::FinallyClause)
        .and_then(|clause| clause.children.first())
    {
        // This cache lives only as long as this attempt. Keep the whole
        // transfer, since a normal path needs both the updated move set and
        // the finalizer's own exits, while a pending exit needs the move set.
        let mut transfers = BTreeMap::<Moves, (Moves, FieldFlow)>::new();
        let mut apply_finally = |state: &mut Moves| -> Result<FieldFlow, SemanticFailure> {
            use std::collections::btree_map::Entry;
            match transfers.entry(state.clone()) {
                Entry::Occupied(entry) => {
                    let (next, outcome) = entry.get();
                    if *state != *next {
                        state.clone_from(next);
                    }
                    Ok(outcome.clone())
                }
                Entry::Vacant(entry) => {
                    let outcome = visit(package, unit, finally, state)?;
                    entry.insert((state.clone(), outcome.clone()));
                    Ok(outcome)
                }
            }
        };
        let mut normal = Vec::new();
        let pending = std::mem::take(&mut flow);
        for mut branch in branches {
            let outcome = apply_finally(&mut branch)?;
            if outcome.normal {
                normal.push(branch);
            }
            flow.merge_exits(outcome);
        }
        branches = normal;
        // A finalizer's abrupt completion replaces the pending route.
        // Only its normal completion can forward the original exit.
        let mut forwarded = FieldFlow::default();
        for (path, destination) in [
            (pending.breaks, &mut forwarded.breaks),
            (pending.continues, &mut forwarded.continues),
            (pending.terminated, &mut forwarded.terminated),
        ] {
            if let Some(mut state) = path {
                let outcome = apply_finally(&mut state)?;
                if outcome.normal {
                    *destination = Some(state);
                }
                flow.merge_exits(outcome);
            }
        }
        flow.merge_exits(forwarded);
    }
    flow.normal = !branches.is_empty();
    *moved = join(branches);
    Ok(flow)
}

fn check_rust_access(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    moved: &Moves,
) -> Result<(), SemanticFailure> {
    let identifiers = crate::rust_ir::rust_free_value_identifiers(node_text(&unit.source, node));
    for path in moved {
        let reads_root = match path.root {
            Root::Binding(span) => identifiers
                .iter()
                .filter_map(|identifier| {
                    crate::lowering::rust_value_binding_at(unit, node.span.start, identifier)
                })
                .any(|(_, binding)| binding.span == span),
            Root::This(span) => {
                span.file == node.span.file
                    && span.start <= node.span.start
                    && node.span.end <= span.end
                    && (identifiers.contains("self") || identifiers.contains("this"))
            }
        };
        if reads_root {
            check_access(
                unit,
                &FieldPath {
                    root: path.root.clone(),
                    fields: Vec::new(),
                },
                moved,
                node.span,
            )?;
        }
    }
    Ok(())
}

fn visit_assignment(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    moved: &mut Moves,
) -> Result<FieldFlow, SemanticFailure> {
    let mut flow = FieldFlow::normal();
    for child in node.children.iter().skip(1) {
        let outcome = visit(package, unit, child, moved)?;
        flow.normal = outcome.normal;
        flow.merge_exits(outcome);
        if !flow.normal {
            return Ok(flow);
        }
    }
    if let Some(target) = node.children.first() {
        if let Some(path) = path_at(unit, target) {
            // A missing parent cannot be used to restore one of its children.
            if moved.iter().any(|old| {
                old.root == path.root
                    && old.fields.len() < path.fields.len()
                    && path.fields.starts_with(&old.fields)
            }) {
                check_access(unit, &path, moved, target.span)?;
            }
            moved.retain(|old| old.root != path.root || !old.fields.starts_with(&path.fields));
        } else {
            flow.merge_exits(visit(package, unit, target, moved)?);
        }
    }
    Ok(flow)
}

#[expect(
    clippy::too_many_lines,
    reason = "field ownership follows control exits, closure captures and consuming accesses in one traversal"
)]
fn visit(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    moved: &mut Moves,
) -> Result<FieldFlow, SemanticFailure> {
    if matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    ) {
        let mut nested = moved.clone();
        let outcome = visit_children(package, unit, node, &mut nested)?;
        if node.kind == SyntaxKind::AnonymousFunction {
            nested.extend(outcome.terminated.into_iter().flatten());
            moved.extend(nested.into_iter().filter(|path| match path.root {
                Root::Binding(span) => {
                    !(span.file == node.span.file
                        && node.span.start <= span.start
                        && span.end <= node.span.end)
                }
                Root::This(_) => true,
            }));
        }
        return Ok(FieldFlow::normal());
    }
    if node.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, node).as_deref() == Some("move")
        && let Some(access) = node.children.last().map(super::types::ungrouped_expression)
        && access.kind == SyntaxKind::MemberExpression
        && let Some(path) = path_at(unit, access)
    {
        check_access(unit, &path, moved, access.span)?;
        if field_access_transfers(package, unit, access, false)? {
            moved.insert(path);
        }
        return Ok(FieldFlow::normal());
    }
    if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment) {
        return visit_assignment(package, unit, node, moved);
    }
    match node.kind {
        SyntaxKind::IfStatement => return visit_if(package, unit, node, moved),
        SyntaxKind::WhileStatement | SyntaxKind::ForStatement => {
            return visit_loop(package, unit, node, moved);
        }
        SyntaxKind::SwitchStatement | SyntaxKind::MatchStatement | SyntaxKind::SelectStatement => {
            return visit_cases(package, unit, node, moved);
        }
        SyntaxKind::TryStatement => return visit_try(package, unit, node, moved),
        SyntaxKind::BreakStatement => {
            return Ok(FieldFlow {
                breaks: Some(moved.clone()),
                ..FieldFlow::default()
            });
        }
        SyntaxKind::ContinueStatement => {
            return Ok(FieldFlow {
                continues: Some(moved.clone()),
                ..FieldFlow::default()
            });
        }
        SyntaxKind::ReturnStatement | SyntaxKind::ThrowStatement => {
            visit_children(package, unit, node, moved)?;
            return Ok(FieldFlow {
                terminated: Some(moved.clone()),
                ..FieldFlow::default()
            });
        }
        _ => {}
    }
    if node.kind == SyntaxKind::CallExpression
        && let Some(callee) = node
            .children
            .first()
            .map(super::types::ungrouped_expression)
        && let [receiver, _] = callee.children.as_slice()
        && callee.kind == SyntaxKind::MemberExpression
        && super::namespaces::function_contract_for_call(package, unit, callee).is_some_and(
            |contract| {
                contract.owner.is_some()
                    && contract.written_invocation_mode == InvocationMode::Consuming
            },
        )
        && let receiver = super::types::ungrouped_expression(receiver)
        && let Some(path) = path_at(unit, receiver)
        && receiver.kind == SyntaxKind::MemberExpression
    {
        let flow = visit_children(package, unit, node, moved)?;
        if field_access_transfers(package, unit, receiver, true)? {
            moved.insert(path);
        }
        return Ok(flow);
    }
    if !moved.is_empty() {
        if matches!(
            node.kind,
            SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock
        ) {
            check_rust_access(unit, node, moved)?;
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(callee) = node
                .children
                .first()
                .map(super::types::ungrouped_expression)
            && callee.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = callee.children.as_slice()
            && let Some(path) = path_at(unit, receiver)
            && let Some(owner) = field_owner(unit, callee)?
            && object_field_type(unit, &owner, node_text(&unit.source, member), false).is_none()
        {
            check_access(unit, &path, moved, receiver.span)?;
        }
        if matches!(node.kind, SyntaxKind::MemberExpression | SyntaxKind::Name)
            && let Some(path) = path_at(unit, node)
        {
            check_access(unit, &path, moved, node.span)?;
            return Ok(FieldFlow::normal());
        }
    }
    visit_children(package, unit, node, moved)
}

pub(super) fn validate(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    for unit in &package.units {
        visit(package, unit, &unit.tree.root, &mut Moves::new())?;
    }
    Ok(())
}
