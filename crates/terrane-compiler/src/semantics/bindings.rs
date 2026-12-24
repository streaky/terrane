mod async_tasks;
mod callbacks;
mod capture_lifetimes;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::{
    InvocationMode, Span,
    syntax::{SyntaxKind, SyntaxNode},
};

use super::{
    diagnostics::{failure, node_text, unary_operator_text},
    model::{SemanticFailure, SemanticPackage, SemanticUnit, SymbolKind, TypedBinding, ValueType},
    mutation::{
        ClosureWrites, MutationIndex, binding_span_has_interior_mutation, binding_span_is_mutated,
    },
    scopes::lexical_scope_chain,
};

pub(super) use async_tasks::{
    AutoTraitObligation, FutureOverrides, infer_task_transferability,
    synchronize_execution_requirements, validate_suspension_ownership, validate_task_consumption,
    validate_task_transferability, value_type_is_owned_static, value_type_satisfies_auto_trait,
};
pub(crate) use callbacks::{callback_contract, projected_function_for_call};
pub(in crate::semantics) use callbacks::{
    guard_lends_native_result, projected_argument_for_parameter,
    projected_function_binding_for_call, projected_macro_for_call, projected_receiver_chain_role,
    validate_native_expression_lender, validate_projected_callback_arguments,
};

pub(super) fn validate_constant_reassignment(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    fn visit_declarations(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
    ) -> Result<(), SemanticFailure> {
        if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
            && node.children.iter().any(|child| {
                child.kind == SyntaxKind::DeclarationQualifier
                    && node_text(&unit.source, child) == "constant"
            })
            && let Some(target) = first_write_to(package, unit, node.span, &unit.tree.root)
        {
            let name = node
                .assignment_target()
                .filter(|child| child.kind == SyntaxKind::Name)
                .map_or("constant", |child| node_text(&unit.source, child));
            return Err(failure(
                &unit.source,
                "S2022",
                format!("constant binding `{name}` cannot be reassigned"),
                target.span,
            ));
        }
        if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
            && node.children.iter().any(|child| {
                child.kind == SyntaxKind::DeclarationQualifier
                    && node_text(&unit.source, child) == "global"
            })
            && let Some(target) = node
                .assignment_target()
                .filter(|child| child.kind == SyntaxKind::Name)
            && let Some(symbol) =
                package.resolve_name_at(unit, target.span.start, node_text(&unit.source, target))
            && symbol
                .declaration_span
                .is_some_and(|span| declaration_is_constant(package, span))
        {
            return Err(failure(
                &unit.source,
                "S2022",
                format!(
                    "constant binding `{}` cannot be reassigned",
                    node_text(&unit.source, target)
                ),
                target.span,
            ));
        }
        for child in &node.children {
            visit_declarations(package, unit, child)?;
        }
        Ok(())
    }

    for unit in &package.units {
        visit_declarations(package, unit, &unit.tree.root)?;
    }
    Ok(())
}

pub(super) fn declaration_is_constant_in_unit(unit: &SemanticUnit, span: Span) -> bool {
    if span.file != unit.source.id() {
        return false;
    }
    if unit.bundled && unit.namespace.starts_with("/deps/") {
        // Projected fields are either instance storage or native associated
        // constants. Their declaration spans have no source qualifier nodes.
        return unit.descriptors.iter().any(|descriptor| {
            descriptor
                .fields
                .iter()
                .any(|field| field.span == span && field.is_static)
        });
    }
    super::ownership::find_node_by_span(&unit.tree.root, span).is_some_and(|node| {
        node.children.iter().any(|child| {
            child.kind == SyntaxKind::DeclarationQualifier
                && node_text(&unit.source, child) == "constant"
        })
    })
}

pub(super) fn declaration_is_constant(package: &SemanticPackage, span: Span) -> bool {
    package
        .units
        .iter()
        .find(|unit| unit.source.id() == span.file)
        .is_some_and(|unit| declaration_is_constant_in_unit(unit, span))
}

pub(super) fn validate_namespace_storage(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        namespace_level: bool,
    ) -> Result<(), SemanticFailure> {
        if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
            && (namespace_level || node.children.iter().any(|child| {
                child.kind == SyntaxKind::DeclarationQualifier
                    && node_text(&unit.source, child) == "global"
            }))
            && let Some(name) = node.assignment_target().filter(|child| child.kind == SyntaxKind::Name)
            && let Some(symbol) =
                package.resolve_name_at(unit, name.span.start, node_text(&unit.source, name))
            && symbol.declaration_span == Some(node.span)
            && let Some(binding) = unit.typed_bindings.iter().find(|binding| binding.span == node.span)
            // Descriptor and callable declarations carry compiler-resolved identities;
            // this restriction concerns materialized namespace data, not those contracts.
            && !matches!(
                binding.value_type,
                ValueType::Scalar(_)
                    | ValueType::Descriptor(_)
                    | ValueType::Function(..)
                    | ValueType::AsyncFunction(..)
            )
        {
            return Err(failure(
                &unit.source,
                "T0226",
                format!(
                    "namespace storage does not support `{}` values; use a local binding or parameter instead",
                    binding.value_type
                ),
                node.span,
            ));
        }
        for child in &node.children {
            visit(package, unit, child, false)?;
        }
        Ok(())
    }

    for unit in &package.units {
        for node in &unit.tree.root.children {
            visit(package, unit, node, true)?;
        }
    }
    Ok(())
}

#[expect(
    clippy::too_many_lines,
    reason = "the global assignment transfer rules remain visible as one analysis"
)]
pub(super) fn validate_global_definite_assignment(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    fn has_qualifier(unit: &SemanticUnit, node: &SyntaxNode, qualifier: &str) -> bool {
        node.children.iter().any(|child| {
            child.kind == SyntaxKind::DeclarationQualifier
                && node_text(&unit.source, child) == qualifier
        })
    }

    fn has_initializer(unit: &SemanticUnit, node: &SyntaxNode) -> bool {
        unit.source.text()[node.span.start..node.span.end].contains('=')
    }

    fn global_name<'a>(unit: &'a SemanticUnit, node: &'a SyntaxNode) -> Option<&'a str> {
        node.assignment_target()
            .filter(|child| child.kind == SyntaxKind::Name)
            .map(|child| node_text(&unit.source, child))
    }

    fn collect_writes(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        writes: &mut BTreeSet<String>,
    ) {
        if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
            && has_qualifier(unit, node, "global")
            && has_initializer(unit, node)
            && let Some(name) = global_name(unit, node)
        {
            writes.insert(name.to_owned());
        } else if node.kind == SyntaxKind::PostfixExpression
            && let Some(target) = node.children.first()
            && package
                .resolve_name_at(unit, target.span.start, node_text(&unit.source, target))
                .is_some_and(|symbol| symbol.global)
        {
            writes.insert(node_text(&unit.source, target).to_owned());
        }
        for child in &node.children {
            collect_writes(package, unit, child, writes);
        }
    }

    fn validate_node(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        relevant: &BTreeSet<String>,
        assigned: &mut BTreeSet<String>,
    ) -> Result<(), SemanticFailure> {
        if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
            && has_qualifier(unit, node, "global")
        {
            let name_node = node
                .assignment_target()
                .filter(|child| child.kind == SyntaxKind::Name);
            for child in &node.children {
                if Some(child.span) != name_node.map(|name| name.span) {
                    validate_node(package, unit, child, relevant, assigned)?;
                }
            }
            if has_initializer(unit, node)
                && let Some(name) = name_node.map(|name| node_text(&unit.source, name))
            {
                assigned.insert(name.to_owned());
            }
            return Ok(());
        }
        if node.kind == SyntaxKind::PostfixExpression
            && let Some(target) = node.children.first()
            && let Some(symbol) =
                package.resolve_name_at(unit, target.span.start, node_text(&unit.source, target))
            && symbol.global
        {
            let name = node_text(&unit.source, target);
            if relevant.contains(name) && !assigned.contains(name) {
                return Err(failure(
                    &unit.source,
                    "T0007",
                    format!("`{name}` may be read before it is assigned"),
                    target.span,
                ));
            }
            assigned.insert(name.to_owned());
            return Ok(());
        }
        if node.kind == SyntaxKind::Name
            && let Some(symbol) =
                package.resolve_name_at(unit, node.span.start, node_text(&unit.source, node))
            && symbol.global
        {
            let name = node_text(&unit.source, node);
            if relevant.contains(name) && !assigned.contains(name) {
                return Err(failure(
                    &unit.source,
                    "T0007",
                    format!("`{name}` may be read before it is assigned"),
                    node.span,
                ));
            }
            return Ok(());
        }
        if node.kind == SyntaxKind::IfStatement {
            if let Some(condition) = node.children.first() {
                validate_node(package, unit, condition, relevant, assigned)?;
            }
            let incoming = assigned.clone();
            let mut branch_results = Vec::new();
            for branch in node.children.iter().skip(1) {
                let branch_block = if branch.kind == SyntaxKind::Block {
                    Some(branch)
                } else {
                    branch
                        .children
                        .iter()
                        .find(|child| child.kind == SyntaxKind::Block)
                };
                if let Some(branch_block) = branch_block {
                    let mut branch_assigned = incoming.clone();
                    validate_node(package, unit, branch_block, relevant, &mut branch_assigned)?;
                    branch_results.push(branch_assigned);
                }
            }
            if !node
                .children
                .iter()
                .any(|child| child.kind == SyntaxKind::ElseClause)
            {
                branch_results.push(incoming);
            }
            if let Some(first) = branch_results.first() {
                *assigned = branch_results
                    .iter()
                    .skip(1)
                    .fold(first.clone(), |common, branch| {
                        common.intersection(branch).cloned().collect()
                    });
            }
            return Ok(());
        }
        if matches!(
            node.kind,
            SyntaxKind::SelectStatement | SyntaxKind::MatchStatement | SyntaxKind::SwitchStatement
        ) {
            if node.kind == SyntaxKind::MatchStatement
                && let Some(scrutinee) = node.children.first()
            {
                validate_node(package, unit, scrutinee, relevant, assigned)?;
            }
            if let Some(selector) = node.switch_selector() {
                validate_node(package, unit, selector, relevant, assigned)?;
            }
            let incoming = assigned.clone();
            let mut branch_results = Vec::with_capacity(node.children.len() + 1);
            for case in node.children.iter().filter(|child| {
                matches!(
                    child.kind,
                    SyntaxKind::SelectCase
                        | SyntaxKind::MatchCase
                        | SyntaxKind::ElseClause
                        | SyntaxKind::SwitchCase
                )
            }) {
                let Some(block) = case
                    .children
                    .last()
                    .filter(|child| child.kind == SyntaxKind::Block)
                else {
                    continue;
                };
                if let Some(header) = case.children.first() {
                    if node.kind == SyntaxKind::SwitchStatement
                        && header.kind == SyntaxKind::ArgumentList
                    {
                        for expression in &header.children {
                            validate_node(
                                package,
                                unit,
                                expression,
                                relevant,
                                &mut assigned.clone(),
                            )?;
                        }
                    } else if node.kind == SyntaxKind::SwitchStatement
                        && header.kind != SyntaxKind::MatchCatchAll
                    {
                        validate_node(package, unit, header, relevant, &mut assigned.clone())?;
                    } else if case.kind == SyntaxKind::SelectCase {
                        validate_node(package, unit, header, relevant, assigned)?;
                    }
                }
                let mut branch_assigned = incoming.clone();
                validate_node(package, unit, block, relevant, &mut branch_assigned)?;
                branch_results.push(branch_assigned);
            }
            if node.kind == SyntaxKind::SwitchStatement && !node.switch_has_default() {
                branch_results.push(incoming);
            }
            if let Some(first) = branch_results.first() {
                *assigned = branch_results
                    .iter()
                    .skip(1)
                    .fold(first.clone(), |common, branch| {
                        common.intersection(branch).cloned().collect()
                    });
            }
            return Ok(());
        }

        if node.kind == SyntaxKind::WhileStatement {
            let before = assigned.clone();
            for child in &node.children {
                let mut branch = before.clone();
                validate_node(package, unit, child, relevant, &mut branch)?;
            }
            return Ok(());
        }
        for child in &node.children {
            validate_node(package, unit, child, relevant, assigned)?;
        }
        Ok(())
    }

    let mut uninitialized = package
        .globals
        .values()
        .filter(|symbol| symbol.kind == SymbolKind::Binding)
        .map(|symbol| symbol.name.clone())
        .collect::<BTreeSet<_>>();
    for unit in &package.units {
        for node in &unit.tree.root.children {
            if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
                && has_qualifier(unit, node, "global")
                && has_initializer(unit, node)
                && let Some(name) = global_name(unit, node)
            {
                uninitialized.remove(name);
            }
        }
    }
    if uninitialized.is_empty() {
        return Ok(());
    }

    let mut writes = BTreeSet::new();
    for unit in &package.units {
        collect_writes(package, unit, &unit.tree.root, &mut writes);
    }
    for unit in &package.units {
        for function in unit
            .tree
            .root
            .children
            .iter()
            .filter(|node| node.kind == SyntaxKind::FunctionDeclaration)
        {
            let mut function_writes = BTreeSet::new();
            collect_writes(package, unit, function, &mut function_writes);
            let relevant = uninitialized
                .iter()
                .filter(|name| function_writes.contains(*name) || !writes.contains(*name))
                .cloned()
                .collect();
            validate_node(package, unit, function, &relevant, &mut BTreeSet::new())?;
        }
    }
    Ok(())
}

pub(super) fn first_write_to<'a>(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    declaration_span: Span,
    node: &'a SyntaxNode,
) -> Option<&'a SyntaxNode> {
    if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
        && let Some(function) =
            projected_function_for_call(package, unit, callee, crate::syntax::call_is_unsafe(node))
    {
        let projected_parameters = unit
            .projected_call_specializations
            .get(&(node.span.file, node.span.start, node.span.end))
            .map_or(function.parameters.as_slice(), |specialization| {
                specialization.projected_parameters.as_slice()
            });
        let mut positional = 0;
        for argument in &arguments.children {
            let named = argument
                .children
                .first()
                .filter(|child| child.kind == SyntaxKind::Name && argument.children.len() > 1);
            let index = named.map_or_else(
                || {
                    let index = positional;
                    positional += 1;
                    index
                },
                |name| {
                    projected_parameters
                        .iter()
                        .position(|parameter| parameter.name == node_text(&unit.source, name))
                        .unwrap_or(usize::MAX)
                },
            );
            let value = argument.children.last().unwrap_or(argument);
            let value = if value.kind == SyntaxKind::UnaryExpression
                && unary_operator_text(unit, value).as_deref() == Some("ref")
            {
                value.children.last().unwrap_or(value)
            } else {
                value
            };
            if projected_parameters
                .get(index)
                .is_some_and(|parameter| parameter.mutable_borrow)
                && value.kind == SyntaxKind::Name
                && package
                    .resolve_name_at(unit, value.span.start, node_text(&unit.source, value))
                    .is_some_and(|symbol| symbol.declaration_span == Some(declaration_span))
            {
                return Some(value);
            }
        }
    }
    if matches!(
        node.kind,
        SyntaxKind::Assignment | SyntaxKind::PostfixExpression
    ) && node.span != declaration_span
        && let Some(target) = node.children.first()
        && let target = super::types::ungrouped_expression(target)
        && target.kind == SyntaxKind::Name
        && package
            .resolve_name_at(unit, target.span.start, node_text(&unit.source, target))
            .is_some_and(|symbol| symbol.declaration_span == Some(declaration_span))
    {
        return Some(target);
    }
    node.children
        .iter()
        .find_map(|child| first_write_to(package, unit, declaration_span, child))
}

pub(super) fn record_binding_mutability(package: &mut SemanticPackage) {
    let phase = crate::compilation_progress::start(
        "reconciling binding mutability",
        package.root.display(),
    );
    let mut pending = Vec::new();
    let mut late_mutations = BTreeSet::new();
    let indexes = loop {
        let indexes: Vec<_> = package
            .units
            .iter()
            .map(|unit| MutationIndex::resolve(package, unit))
            .collect();
        for (unit_index, unit) in package.units.iter().enumerate() {
            for (function_index, function) in unit.functions.iter().enumerate() {
                for (parameter_index, parameter) in function.parameters.iter().enumerate() {
                    if !parameter.mutable
                        && indexes[unit_index].is_mutated(
                            parameter.span,
                            true,
                            ClosureWrites::Include,
                        )
                    {
                        pending.push((unit_index, function_index, parameter_index));
                    }
                }
            }
        }
        if pending.is_empty() {
            break indexes;
        }
        for (unit, function, parameter) in pending.drain(..) {
            let unit = &mut package.units[unit];
            let parameter = &mut unit.functions.edit()[function].parameters[parameter];
            parameter.mutable = true;
            if unit.checked_calls.get().is_some() {
                late_mutations.insert(parameter.span);
            }
        }
    };
    let mutable_bindings = package
        .units
        .iter()
        .zip(indexes)
        .map(|(unit, index)| {
            unit.typed_bindings
                .iter()
                .map(|binding| {
                    let initially_assigned =
                        unit.source.text()[binding.span.start..binding.span.end].contains('=');
                    index.is_mutated(binding.span, initially_assigned, ClosureWrites::Include)
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    for (unit, binding_mutability) in package.units.iter_mut().zip(mutable_bindings) {
        if !late_mutations.is_empty()
            && let Some(calls) = unit.checked_calls.get_mut()
        {
            for parameter in calls
                .closed_mut()
                .flat_map(|contract| &mut contract.parameters)
            {
                parameter.mutable |= late_mutations.contains(&parameter.span);
            }
        }
        for (binding, mutable) in unit.typed_bindings.iter_mut().zip(binding_mutability) {
            binding.mutable = mutable;
        }
    }
    phase.finish();
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ControlRegion {
    Conditional(Span),
    Arm(Span, usize),
    Protected { attempt: Span, last: usize },
}

#[derive(Clone, Debug)]
pub(super) enum BindingEvent {
    Read {
        span: Span,
        loops: Vec<Span>,
        regions: Vec<ControlRegion>,
    },
    Write {
        span: Span,
        declaration_store: bool,
        loops: Vec<Span>,
        regions: Vec<ControlRegion>,
    },
}

pub(super) fn span_key(span: Span) -> (u32, usize, usize) {
    (span.file, span.start, span.end)
}

/// Check every use of a single-initialization slot, including reads that
/// resolve through flow bindings rather than the declaration spelling.
pub(crate) fn binding_reads_confined(
    package: &SemanticPackage,
    declaration: Span,
    accepts: impl FnMut(Span) -> bool,
) -> bool {
    binding_uses_confined(package, declaration, accepts, |span| span == declaration)
}

/// Check the indexed uses of a storage identity with an explicit policy for
/// the whole-slot writes that can separate its reaching values.
pub(crate) fn binding_uses_confined(
    package: &SemanticPackage,
    declaration: Span,
    mut accepts_read: impl FnMut(Span) -> bool,
    mut accepts_write: impl FnMut(Span) -> bool,
) -> bool {
    let Some(events) = package.binding_events.get(&span_key(declaration)) else {
        return false;
    };
    let mut read = false;
    for event in events {
        match event {
            BindingEvent::Read { span, .. } => {
                if !accepts_read(*span) {
                    return false;
                }
                read = true;
            }
            BindingEvent::Write { span, .. } if !accepts_write(*span) => return false,
            BindingEvent::Write { .. } => {}
        }
    }
    read
}

pub(super) fn binding_event_child_repeats(node: &SyntaxNode, index: usize) -> bool {
    if matches!(
        node.kind,
        SyntaxKind::WhileStatement | SyntaxKind::ForStatement
    ) && let Some(body) = node
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::Block)
        && !super::scope_validation::loop_body_may_repeat(body)
    {
        return false;
    }
    if node.kind == SyntaxKind::ForStatement
        && node
            .children
            .get(index)
            .is_some_and(|child| child.kind == SyntaxKind::ForTarget)
    {
        return true;
    }
    match node.kind {
        SyntaxKind::WhileStatement => true,
        SyntaxKind::ForStatement if node.children.len() == 3 => index == 2,
        SyntaxKind::ForStatement if node.children.len() == 4 => index != 0,
        _ => false,
    }
}

pub(super) fn binding_event_child_region(
    node: &SyntaxNode,
    child: &SyntaxNode,
    index: usize,
) -> Option<ControlRegion> {
    if (node.kind == SyntaxKind::ForStatement && child.kind == SyntaxKind::ForTarget)
        || node.kind == SyntaxKind::WithRegion
    {
        return Some(ControlRegion::Conditional(node.span));
    }
    if node.kind == SyntaxKind::TryStatement {
        return match child.kind {
            SyntaxKind::Block => child.children.last().map(|last| ControlRegion::Protected {
                attempt: node.span,
                last: last.span.start,
            }),
            SyntaxKind::CatchClause => Some(ControlRegion::Arm(node.span, index)),
            _ => None,
        };
    }
    if (node.kind == SyntaxKind::IfStatement
        && matches!(child.kind, SyntaxKind::Block | SyntaxKind::ElseClause))
        || (node.kind == SyntaxKind::SelectStatement && child.kind == SyntaxKind::SelectCase)
        || (node.kind == SyntaxKind::MatchStatement
            && matches!(child.kind, SyntaxKind::MatchCase | SyntaxKind::ElseClause))
        || (node.kind == SyntaxKind::SwitchStatement && child.kind == SyntaxKind::SwitchCase)
    {
        return Some(ControlRegion::Arm(node.span, index));
    }
    if child.kind != SyntaxKind::Block {
        return None;
    }
    let statement = match node.kind {
        SyntaxKind::WhileStatement | SyntaxKind::ForStatement => node.span,
        SyntaxKind::FinallyClause => child.span,
        _ => return None,
    };
    Some(ControlRegion::Conditional(statement))
}

pub(super) fn node_may_declare_typed_binding(node: &SyntaxNode) -> bool {
    matches!(
        node.kind,
        SyntaxKind::Binding
            | SyntaxKind::Assignment
            | SyntaxKind::Parameter
            | SyntaxKind::ForTarget
            | SyntaxKind::CatchBinding
    )
}

/// Index positions, not types or reaching facts. The original order breaks
/// ties for repeated names and for declarations sharing a source span.
#[derive(Clone, Debug)]
pub(super) struct BindingIndex {
    by_span: Vec<usize>,
    by_name: Vec<usize>,
}

impl SemanticUnit {
    fn binding_index(&self) -> &BindingIndex {
        self.binding_index.get_or_init(|| {
            let bindings = &self.typed_bindings;
            let mut by_span: Vec<_> = (0..bindings.len()).collect();
            let mut by_name = by_span.clone();
            by_span.sort_unstable_by_key(|&i| (bindings[i].span, i));
            by_name.sort_unstable_by_key(|&i| (&bindings[i].name, i));
            BindingIndex { by_span, by_name }
        })
    }

    pub(super) fn binding_indices_at(&self, span: Span) -> &[usize] {
        let indices = &self.binding_index().by_span;
        let start = indices.partition_point(|&i| self.typed_bindings[i].span < span);
        let rest = &indices[start..];
        &rest[..rest.partition_point(|&i| self.typed_bindings[i].span == span)]
    }

    pub(super) fn binding_index_at(&self, span: Span) -> Option<usize> {
        self.binding_indices_at(span).first().copied()
    }

    pub(super) fn binding_by_span(&self, span: Span) -> Option<&TypedBinding> {
        self.binding_index_at(span).map(|i| &self.typed_bindings[i])
    }

    pub(super) fn binding_indices_named(&self, name: &str) -> &[usize] {
        let indices = &self.binding_index().by_name;
        let start = indices.partition_point(|&i| self.typed_bindings[i].name.as_str() < name);
        let rest = &indices[start..];
        &rest[..rest.partition_point(|&i| self.typed_bindings[i].name == name)]
    }

    pub(super) fn bindings_named(
        &self,
        name: &str,
    ) -> impl DoubleEndedIterator<Item = &TypedBinding> {
        self.binding_indices_named(name)
            .iter()
            .map(|&i| &self.typed_bindings[i])
    }

    pub(super) fn visible_binding_in<'a>(
        &self,
        bindings: &'a [TypedBinding],
        name: &str,
        position: usize,
    ) -> Option<&'a TypedBinding> {
        let visible = |binding: &&TypedBinding| binding.is_visible_at(self.source.id(), position);
        // Provisional and nested inference slices have their own ordering.
        if std::ptr::eq(bindings, self.typed_bindings.as_slice()) {
            self.binding_indices_named(name)
                .iter()
                .map(|&i| &bindings[i])
                .filter(visible)
                .max_by_key(|binding| binding.visible_from)
        } else {
            bindings
                .iter()
                .filter(|binding| binding.name == name && visible(binding))
                .max_by_key(|binding| binding.visible_from)
        }
    }
}

pub(super) fn declared_bindings_at_node<'a>(
    unit: &'a SemanticUnit,
    node: &SyntaxNode,
) -> impl Iterator<Item = &'a TypedBinding> {
    let iteration = node.kind == SyntaxKind::ForTarget;
    let indices = if iteration {
        &[][..]
    } else {
        unit.binding_indices_at(node.span)
    };
    indices.iter().map(|&i| &unit.typed_bindings[i]).chain(
        iteration
            .then_some(&unit.typed_bindings)
            .into_iter()
            .flatten()
            .filter(move |binding| node.children.iter().any(|name| binding.span == name.span)),
    )
}

pub(super) fn initial_store_span(node: &SyntaxNode, binding: &TypedBinding) -> Span {
    if node.kind == SyntaxKind::ForTarget {
        binding.span
    } else {
        node.span
    }
}

pub(super) fn record_declared_binding_writes(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    declares_binding: bool,
    events: &mut BTreeMap<(u32, usize, usize), Vec<BindingEvent>>,
    loops: &[Span],
    regions: &[ControlRegion],
) -> bool {
    if node.kind == SyntaxKind::ForTarget {
        let mut recorded = false;
        for name in &node.children {
            // Match the canonical flow identity used by reads, including
            // iteration outputs that flow deliberately gives separate storage.
            let identity = unit
                .flow_binding_ids
                .get(&span_key(name.span))
                .copied()
                .or_else(|| {
                    unit.typed_bindings
                        .iter()
                        .find(|binding| binding.span == name.span)
                        .map(|binding| binding.span)
                })
                .or_else(|| {
                    unit.typed_bindings
                        .iter()
                        .rev()
                        .find(|binding| {
                            binding.name == node_text(&unit.source, name)
                                && binding.scope
                                    == lexical_scope_chain(unit, name.span.start)
                                        .next()
                                        .map(|scope| scope.span)
                                && binding.is_visible_at(unit.source.id(), name.span.start)
                        })
                        .map(|binding| binding.span)
                });
            if let Some(identity) = identity {
                events
                    .entry(span_key(identity))
                    .or_default()
                    .push(BindingEvent::Write {
                        span: name.span,
                        declaration_store: true,
                        loops: loops.to_vec(),
                        regions: regions.to_vec(),
                    });
                recorded = true;
            }
        }
        return recorded;
    }
    if !declares_binding {
        return false;
    }
    let initial_store = matches!(
        node.kind,
        SyntaxKind::ForTarget | SyntaxKind::Parameter | SyntaxKind::CatchBinding
    ) || unit.source.text()[node.span.start..node.span.end].contains('=');
    if !initial_store {
        return false;
    }
    let mut recorded = false;
    for binding in declared_bindings_at_node(unit, node) {
        recorded = true;
        // Redeclarations retain their own source store spans, but reads and
        // replacements address the same canonical function-owned storage.
        let identity = unit
            .flow_binding_ids
            .get(&span_key(binding.span))
            .copied()
            .unwrap_or(binding.span);
        events
            .entry(span_key(identity))
            .or_default()
            .push(BindingEvent::Write {
                span: initial_store_span(node, binding),
                declaration_store: true,
                loops: loops.to_vec(),
                regions: regions.to_vec(),
            });
    }
    recorded
}

fn record_rust_binding_reads(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    events: &mut BTreeMap<(u32, usize, usize), Vec<BindingEvent>>,
    loops: &[Span],
    regions: &[ControlRegion],
) {
    let identifiers = crate::rust_ir::rust_free_value_identifiers(node_text(&unit.source, node));
    for (_, binding) in identifiers.iter().filter_map(|identifier| {
        crate::lowering::rust_value_binding_at(unit, node.span.start, identifier)
    }) {
        let identity = unit
            .flow_binding_ids
            .get(&span_key(binding.span))
            .copied()
            .unwrap_or(binding.span);
        events
            .entry(span_key(identity))
            .or_default()
            .push(BindingEvent::Read {
                span: node.span,
                loops: loops.to_vec(),
                regions: regions.to_vec(),
            });
    }
}

pub(super) fn collect_binding_events(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    events: &mut BTreeMap<(u32, usize, usize), Vec<BindingEvent>>,
    declaration_name: bool,
    loops: &mut Vec<Span>,
    regions: &mut Vec<ControlRegion>,
) {
    match node.kind {
        SyntaxKind::NamespaceDeclaration | SyntaxKind::ImportDeclaration => return,
        SyntaxKind::Name => {
            record_binding_reads(
                package,
                unit,
                node,
                events,
                declaration_name,
                loops,
                regions,
            );
            return;
        }
        SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock => {
            record_rust_binding_reads(unit, node, events, loops, regions);
            return;
        }
        _ => {}
    }
    let declares_binding = node_may_declare_typed_binding(node)
        && declared_bindings_at_node(unit, node).next().is_some();
    let assignment_target = if matches!(
        node.kind,
        SyntaxKind::Assignment | SyntaxKind::PostfixExpression
    ) && !declares_binding
    {
        node.children
            .first()
            .map(super::types::ungrouped_expression)
            .filter(|target| {
                target.kind == SyntaxKind::Name
                    && !matches!(
                        unit.inferred_value_type(target),
                        Some(ValueType::MutableReference(_))
                    )
            })
    } else {
        None
    };

    for (index, child) in node.children.iter().enumerate() {
        // Selectors and labels are not lexical reads, even in `stash = stash`.
        if (node.kind == SyntaxKind::MemberExpression && index == 1)
            || super::scope_flow::is_argument_label(node, index, child)
        {
            continue;
        }
        let declares_child = child.kind == SyntaxKind::Name
            && if node.kind == SyntaxKind::ForTarget {
                true
            } else {
                (declares_binding || node.kind == SyntaxKind::Parameter)
                    && !node.children[..index]
                        .iter()
                        .any(|prior| prior.kind == SyntaxKind::Name)
            };
        let plain_assignment_target = (assignment_target.is_some() || declares_binding)
            && node.kind == SyntaxKind::Assignment
            && index == 0;
        if !plain_assignment_target {
            let repeats = binding_event_child_repeats(node, index);
            let region = binding_event_child_region(node, child, index);
            if repeats {
                loops.push(node.span);
            }
            if let Some(region) = region {
                regions.push(region);
            }
            collect_binding_events(package, unit, child, events, declares_child, loops, regions);
            if region.is_some() {
                regions.pop();
            }
            if repeats {
                loops.pop();
            }
        }
    }
    if !record_declared_binding_writes(unit, node, declares_binding, events, loops, regions)
        && let Some(target) = assignment_target
    {
        let mut record = |declaration_span| {
            events
                .entry(span_key(declaration_span))
                .or_default()
                .push(BindingEvent::Write {
                    span: node.span,
                    declaration_store: false,
                    loops: loops.clone(),
                    regions: regions.clone(),
                });
        };
        if let Some(identity) = unit.flow_binding_ids.get(&span_key(target.span)) {
            // Writes mutate canonical storage. Reaching value origins identify
            // producers and need not introduce a TypedBinding of their own.
            record(*identity);
        } else if let Some(declaration_span) = package
            .resolve_name_at(unit, target.span.start, node_text(&unit.source, target))
            .and_then(|symbol| symbol.declaration_span)
        {
            record(declaration_span);
        }
    }
}

pub(super) fn record_binding_events(package: &mut SemanticPackage) {
    let mut events = BTreeMap::new();
    for unit in &package.units {
        collect_binding_events(
            package,
            unit,
            &unit.tree.root,
            &mut events,
            false,
            &mut Vec::new(),
            &mut Vec::new(),
        );
    }
    package.binding_events = events;
}

pub(super) fn regions_conflict(left: &[ControlRegion], right: &[ControlRegion]) -> bool {
    left.iter().any(|left| {
        right.iter().any(|right| {
            matches!((left, right), (ControlRegion::Arm(a, i), ControlRegion::Arm(b, j))
                if a == b && i != j)
        })
    })
}

/// Immutable, per-source index for the final lowering snapshot. A flow slot
/// usually has just its own declaration; store only the additional aliases.
pub(crate) struct BindingStorage<'a> {
    unit: &'a SemanticUnit,
    flow_slots: HashSet<Span>,
    aliases: HashMap<Span, Vec<&'a TypedBinding>>,
    exclusive_owners: HashSet<Span>,
    replacements: HashSet<Span>,
}

impl<'a> BindingStorage<'a> {
    pub(crate) fn new(unit: &'a SemanticUnit) -> Self {
        let canonical = |span| {
            unit.flow_binding_ids
                .get(&span_key(span))
                .copied()
                .unwrap_or(span)
        };
        let mut aliases = HashMap::<_, Vec<_>>::new();
        let mut exclusive_owners = HashSet::new();
        for binding in &unit.typed_bindings {
            let span = binding.span;
            let slot = canonical(span);
            if slot != span {
                aliases.entry(slot).or_default().push(binding);
            }
            if matches!(binding.value_type, ValueType::MutableReference(_))
                && let Some(loan) = unit.reference_provenance.get(&(span.start, span.end))
                && loan.authority == super::model::ReferenceAuthority::Exclusive
            {
                exclusive_owners.insert(loan.owner);
            }
        }
        // A target or a join can also supply the canonical storage identity.
        let flow_slots = unit.flow_binding_ids.values().copied().collect();
        let replacements = unit
            .flow_replacements
            .iter()
            .filter_map(|(&statement, &previous)| {
                let slot = canonical(statement);
                (slot == canonical(previous)).then_some(slot)
            })
            .collect();
        Self {
            unit,
            flow_slots,
            aliases,
            exclusive_owners,
            replacements,
        }
    }

    pub(crate) fn binding(&self, span: Span) -> Option<&'a TypedBinding> {
        self.unit.binding_by_span(span)
    }

    pub(crate) fn has_flow_slot(&self, span: Span) -> bool {
        self.flow_slots.contains(&span)
    }

    fn declarations(&self, slot: Span) -> impl Iterator<Item = &'a TypedBinding> {
        let own = self.binding(slot).filter(|_| {
            self.unit
                .flow_binding_ids
                .get(&span_key(slot))
                .is_none_or(|&id| id == slot)
        });
        own.into_iter()
            .chain(self.aliases.get(&slot).into_iter().flatten().copied())
    }

    pub(crate) fn has_conditional_update(&self, slot: Span) -> bool {
        self.unit.mutations.conditional_updates.contains(&slot)
    }
}

impl SemanticUnit {
    pub(crate) fn may_be_unassigned(&self, slot: Span, hoisted: bool) -> bool {
        let uncertain_reads = self.uncertain_reads.get_or_init(|| {
            self.flow_availability
                .iter()
                .filter_map(|(key, availability)| {
                    if *availability != super::model::FlowAvailability::MayBeUnassigned {
                        return None;
                    }
                    let &slot = self.flow_binding_ids.get(key)?;
                    ((key.1, key.2) != (slot.start, slot.end)).then_some(slot)
                })
                .collect()
        });
        // An inline declaration initializes its slot before it can be captured.
        uncertain_reads.contains(&slot)
            || (hoisted
                && self.flow_availability.get(&span_key(slot))
                    == Some(&super::model::FlowAvailability::MayBeUnassigned)
                && self.flow_binding_ids.get(&span_key(slot)) == Some(&slot))
    }
}

pub(crate) fn binding_requires_mutable_storage(
    package: &SemanticPackage,
    storage: &BindingStorage<'_>,
    declaration_span: Span,
    initially_assigned: bool,
    closure_writes: ClosureWrites,
) -> bool {
    let unit = storage.unit;
    if storage.binding(declaration_span).is_some_and(|binding| {
        matches!(
            binding.value_type,
            ValueType::Reference(_)
                | ValueType::MutableReference(_)
                | ValueType::SharedReference(_)
        )
    }) {
        return binding_storage_is_replaced(
            package,
            storage,
            declaration_span,
            closure_writes,
            false,
        );
    }
    if storage.exclusive_owners.contains(&declaration_span) {
        return true;
    }
    if initially_assigned {
        return binding_span_is_mutated(package, unit, declaration_span, true, closure_writes);
    }
    // Interior mutation needs a mutable place even when reaching paths only
    // initialize the carrier once.
    if storage.declarations(declaration_span).any(|binding| {
        !matches!(
            binding.value_type,
            ValueType::Reference(_)
                | ValueType::MutableReference(_)
                | ValueType::SharedReference(_)
        ) && binding_span_has_interior_mutation(package, unit, binding.span, closure_writes)
    }) {
        return true;
    }
    binding_storage_is_replaced(package, storage, declaration_span, closure_writes, false)
}

pub(super) fn binding_writes(
    package: &SemanticPackage,
    identity: Span,
) -> impl Iterator<Item = Span> + '_ {
    package
        .binding_events
        .get(&span_key(identity))
        .into_iter()
        .flatten()
        .filter_map(|event| match event {
            BindingEvent::Write { span, .. } => Some(*span),
            BindingEvent::Read { .. } => None,
        })
}

/// Whether a scope replaces the handle/value itself, rather than its referent.
pub(crate) fn binding_storage_is_written_in(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    declaration_span: Span,
    scope: Span,
) -> bool {
    let identity = unit
        .flow_binding_ids
        .get(&span_key(declaration_span))
        .copied()
        .unwrap_or(declaration_span);
    binding_writes(package, identity)
        .any(|span| span.file == scope.file && scope.start <= span.start && span.end <= scope.end)
}

pub(crate) fn binding_storage_is_replaced(
    package: &SemanticPackage,
    storage: &BindingStorage<'_>,
    declaration_span: Span,
    closure_writes: ClosureWrites,
    declarations_only: bool,
) -> bool {
    let unit = storage.unit;
    let declaration_function = unit
        .enclosing_function_spans
        .get(&declaration_span.start)
        .copied()
        .flatten();
    let writes = storage
        .declarations(declaration_span)
        .filter_map(|binding| package.binding_events.get(&span_key(binding.span)))
        .flatten()
        .filter_map(|event| match event {
            BindingEvent::Write {
                span,
                declaration_store,
                loops,
                regions,
            } if (!declarations_only || *declaration_store)
                && (closure_writes == ClosureWrites::Include
                    || unit
                        .enclosing_function_spans
                        .get(&span.start)
                        .copied()
                        .flatten()
                        == declaration_function) =>
            {
                Some((loops, regions))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    writes.iter().any(|(loops, _)| !loops.is_empty())
        || (storage.replacements.contains(&declaration_span)
            && writes.iter().enumerate().any(|(index, (_, left))| {
                writes
                    .iter()
                    .skip(index + 1)
                    .any(|(_, right)| !regions_conflict(left, right))
            }))
}

pub(super) fn later_store_replaces(earlier: &[ControlRegion], later: &[ControlRegion]) -> bool {
    later.iter().all(|region| earlier.contains(region))
}

pub(crate) fn descriptor_binding_is_materialized(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    declaration_span: Span,
) -> bool {
    fn read_materializes(node: &SyntaxNode, read_span: Span, is_designator: bool) -> Option<bool> {
        if node.kind == SyntaxKind::Name && node.span == read_span {
            return Some(!is_designator);
        }
        node.children.iter().enumerate().find_map(|(index, child)| {
            let child_is_designator = index == 0
                && matches!(
                    node.kind,
                    SyntaxKind::ConstructionExpression | SyntaxKind::StaticMemberExpression
                );
            read_materializes(child, read_span, child_is_designator)
        })
    }

    package
        .binding_events
        .get(&span_key(declaration_span))
        .is_some_and(|events| {
            events.iter().any(|event| {
                let BindingEvent::Read { span, .. } = event else {
                    return false;
                };
                read_materializes(&unit.tree.root, *span, false).unwrap_or(false)
            })
        })
}

/// The first proof that an owned read cannot take its backing storage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ReadReuse {
    LaterRead(Span),
    Completion(Span),
    EarlierLoan(Span),
    Loop(Span),
    Capture(Span),
}

fn read_where(events: &[BindingEvent], predicate: impl Fn(Span) -> bool) -> Option<Span> {
    events.iter().find_map(|event| match event {
        BindingEvent::Read { span, .. } if predicate(*span) => Some(*span),
        _ => None,
    })
}

impl SemanticPackage {
    /// An absent event means the read was not tracked, not a proven last use.
    pub(crate) fn ownership_binding<'a>(
        &self,
        unit: &'a SemanticUnit,
        value: &SyntaxNode,
    ) -> Option<&'a TypedBinding> {
        (value.kind == SyntaxKind::Name).then_some(())?;
        let identity = unit.flow_binding_ids.get(&span_key(value.span))?;
        let binding = unit.binding_by_span(*identity)?;
        binding.scope?;
        let events = self.binding_events.get(&span_key(*identity))?;
        read_where(events, |read| read == value.span)?;
        Some(binding)
    }
}

fn binding_read_crosses_completion_capture(
    package: &SemanticPackage,
    declaration: Span,
    read: Span,
    later: &[BindingEvent],
) -> Option<ReadReuse> {
    fn visit(
        node: &SyntaxNode,
        declaration: Span,
        read: Span,
        later: &[BindingEvent],
    ) -> Option<ReadReuse> {
        if node.span.start > read.start || read.end > node.span.end {
            return None;
        }
        if node.kind == SyntaxKind::TryStatement
            && declaration.start < node.span.start
            && let Some(clause) = node.children.iter().find(|child| {
                matches!(
                    child.kind,
                    SyntaxKind::Block | SyntaxKind::CatchClause | SyntaxKind::FinallyClause
                ) && child.span.start <= read.start
                    && read.end <= child.span.end
            })
            && let Some(witness) = read_where(later, |span| {
                span.start < clause.span.start || clause.span.end < span.end
            })
        {
            // Rebinding inside a lowered closure does not return ownership of
            // a moved capture to its outer storage. Preserve that storage when
            // another completion clause or a later statement still reads it.
            return Some(ReadReuse::Completion(witness));
        }
        node.children
            .iter()
            .find_map(|child| visit(child, declaration, read, later))
    }
    package
        .units
        .iter()
        .find(|unit| unit.source.id() == read.file)
        .and_then(|unit| visit(&unit.tree.root, declaration, read, later))
}
fn binding_read_return_span(package: &SemanticPackage, read: Span) -> Option<Span> {
    fn visit(node: &SyntaxNode, read: Span, return_span: Option<Span>) -> Option<Span> {
        if node.span.start > read.start || read.end > node.span.end {
            return None;
        }
        let return_span = match node.kind {
            SyntaxKind::AnonymousFunction => None,
            SyntaxKind::ReturnStatement => Some(node.span),
            _ => return_span,
        };
        if node.kind == SyntaxKind::Name && node.span == read {
            return return_span;
        }
        node.children
            .iter()
            .find_map(|child| visit(child, read, return_span))
    }
    package
        .units
        .iter()
        .find(|unit| unit.source.id() == read.file)
        .and_then(|unit| visit(&unit.tree.root, read, None))
}

pub(crate) fn binding_return_requires_preservation(
    package: &SemanticPackage,
    declaration: Span,
    read: Span,
) -> bool {
    return_preservation(package, declaration, read).is_some()
}

fn return_preservation(
    package: &SemanticPackage,
    declaration: Span,
    read: Span,
) -> Option<ReadReuse> {
    fn visit(
        unit: &SemanticUnit,
        node: &SyntaxNode,
        declaration: Span,
        read: Span,
        events: &[BindingEvent],
        mut preserve: Option<ReadReuse>,
    ) -> Option<ReadReuse> {
        if node.span.start > read.start || read.end > node.span.end {
            return None;
        }
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            preserve = (node.kind == SyntaxKind::AnonymousFunction
                && !(node.span.start <= declaration.start && declaration.end <= node.span.end)
                && unit.functions.iter().any(|function| {
                    function.span == node.span
                        && function.written_invocation_mode != InvocationMode::Consuming
                }))
            .then_some(ReadReuse::Capture(node.span));
        }
        if node.kind == SyntaxKind::TryStatement && preserve.is_none() {
            preserve = node
                .children
                .iter()
                .find_map(|clause| {
                    if clause.kind == SyntaxKind::FinallyClause
                        && !(clause.span.start <= read.start && read.end <= clause.span.end)
                    {
                        read_where(events, |span| {
                            clause.span.start <= span.start && span.end <= clause.span.end
                        })
                    } else if declaration.start < node.span.start
                        && matches!(
                            clause.kind,
                            SyntaxKind::Block | SyntaxKind::CatchClause | SyntaxKind::FinallyClause
                        )
                        && clause.span.start <= read.start
                        && read.end <= clause.span.end
                    {
                        read_where(events, |span| {
                            read.end <= span.start && clause.span.end < span.end
                        })
                    } else {
                        None
                    }
                })
                .map(ReadReuse::Completion);
        }
        if node.kind == SyntaxKind::Name && node.span == read {
            return preserve;
        }
        node.children
            .iter()
            .find_map(|child| visit(unit, child, declaration, read, events, preserve))
    }
    let events = package.binding_events.get(&span_key(declaration))?;
    if let Some(return_span) = binding_read_return_span(package, read)
        && let Some(witness) = read_where(events, |span| {
            read.end <= span.start && span.end <= return_span.end
        })
    {
        return Some(ReadReuse::LaterRead(witness));
    }
    package
        .units
        .iter()
        .find(|unit| unit.source.id() == read.file)
        .and_then(|unit| visit(unit, &unit.tree.root, declaration, read, events, None))
}

fn earlier_argument_loan(package: &SemanticPackage, read: Span) -> Option<Span> {
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        read: Span,
    ) -> Option<Span> {
        if node.span.start > read.start || read.end > node.span.end {
            return None;
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(arguments) = node.children.get(1)
            && let Some(loan) = arguments.children.iter().find_map(|argument| {
                let value = argument.children.last().unwrap_or(argument);
                (super::ungrouped_expression(value).span == read).then_some(())?;
                super::ownership::call_argument_borrow_authority(package, unit, node, value)
                    .map(|(_, span)| span)
            })
        {
            return Some(loan);
        }
        node.children
            .iter()
            .find_map(|child| visit(package, unit, child, read))
    }
    package
        .units
        .iter()
        .find(|unit| unit.source.id() == read.file)
        .and_then(|unit| visit(package, unit, &unit.tree.root, read))
}

pub(crate) fn binding_read_value_is_reused(
    package: &SemanticPackage,
    declaration_span: Span,
    read_span: Span,
) -> bool {
    binding_read_reuse(package, declaration_span, read_span).is_some()
}

pub(super) fn binding_read_reuse(
    package: &SemanticPackage,
    declaration_span: Span,
    read_span: Span,
) -> Option<ReadReuse> {
    if let Some(loan) = earlier_argument_loan(package, read_span) {
        return Some(ReadReuse::EarlierLoan(loan));
    }
    let events = package.binding_events.get(&span_key(declaration_span))?;
    let (read, read_loops, read_regions) =
        events.iter().enumerate().find_map(|(index, event)| {
            let BindingEvent::Read {
                span,
                loops,
                regions,
            } = event
            else {
                return None;
            };
            (*span == read_span).then_some((index, loops, regions))
        })?;
    if binding_read_return_span(package, read_span).is_some() {
        return return_preservation(package, declaration_span, read_span);
    }
    let mut intervening_stores: Vec<&[ControlRegion]> = Vec::new();
    for event in &events[read + 1..] {
        match event {
            BindingEvent::Read { span, regions, .. }
                if !regions_conflict(read_regions, regions)
                    && !intervening_stores
                        .iter()
                        .any(|intervening| later_store_replaces(regions, intervening)) =>
            {
                return Some(ReadReuse::LaterRead(*span));
            }
            BindingEvent::Write { regions, .. } => {
                if later_store_replaces(read_regions, regions) {
                    return binding_read_crosses_completion_capture(
                        package,
                        declaration_span,
                        read_span,
                        &events[read + 1..],
                    );
                }
                intervening_stores.push(regions.as_slice());
            }
            BindingEvent::Read { .. } => {}
        }
    }
    let loop_span = *read_loops.last()?;
    (declaration_span.file != loop_span.file
        || declaration_span.start < loop_span.start
        || loop_span.end < declaration_span.end)
        .then_some(ReadReuse::Loop(loop_span))
}

/// A snapshot capture reads the reaching store at closure creation. A Rust
/// local can represent that store only when all its consumers are dominated
/// by it inside the same declaration block, with no live flow join.
fn captured_reference_stores_are_independent(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    binding: &TypedBinding,
) -> bool {
    fn containing_block(node: &SyntaxNode, span: Span) -> Option<Span> {
        if node.span.file != span.file || node.span.start > span.start || span.end > node.span.end {
            return None;
        }
        // Do not descend into the initializer, which may itself be a closure.
        if node.span == span {
            return None;
        }
        node.children
            .iter()
            .find_map(|child| containing_block(child, span))
            .or_else(|| (node.kind == SyntaxKind::Block).then_some(node.span))
    }

    let Some(events) = package.binding_events.get(&span_key(binding.span)) else {
        return false;
    };
    let Some(scope) = binding.scope else {
        return false;
    };
    let mut stores = BTreeMap::new();
    for event in events {
        if let BindingEvent::Write {
            span,
            declaration_store,
            ..
        } = event
        {
            // Only ordinary assignments are emitted as new shadowing
            // locals; keep redeclarations and writes across closures shared.
            if (*span != binding.span && *declaration_store)
                || unit.enclosing_function_spans.get(&span.start) != Some(&Some(scope))
            {
                return false;
            }
            let Some(block) = containing_block(&unit.tree.root, *span) else {
                return false;
            };
            stores.insert(*span, block);
        }
    }
    stores.len() > 1
        && events.iter().all(|event| {
            let BindingEvent::Read { span, .. } = event else {
                return true;
            };
            let Some(origins) = unit.flow_read_bindings.get(&span_key(*span)) else {
                return false;
            };
            origins.len() == 1
                && origins.first().is_some_and(|origin| {
                    stores
                        .get(origin)
                        .is_some_and(|block| origin.end <= span.start && span.end <= block.end)
                })
        })
}

/// Unread straight-line stores may use independent Rust bindings rather than
/// tying distinct borrowed values to one Rust storage lifetime. Addressable
/// and live joined storage retain their existing place.
pub(crate) fn binding_stores_are_independent(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    binding: &TypedBinding,
) -> bool {
    fn body(node: &SyntaxNode, scope: Span) -> Option<&SyntaxNode> {
        if node.span == scope {
            return node
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::Block);
        }
        node.children.iter().find_map(|child| body(child, scope))
    }
    fn stores(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        binding: Span,
        direct: bool,
    ) -> Option<usize> {
        let writes = matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
            && (node.span == binding
                || node.assignment_target().is_some_and(|target| {
                    target.kind == SyntaxKind::Name
                        && package
                            .resolve_name_at(
                                unit,
                                target.span.start,
                                node_text(&unit.source, target),
                            )
                            .is_some_and(|symbol| symbol.declaration_span == Some(binding))
                }));
        if writes && !direct && binding_store_value_is_read(package, binding, node.span) {
            return None;
        }
        node.children
            .iter()
            .try_fold(usize::from(writes), |count, child| {
                stores(package, unit, child, binding, false).map(|nested| count + nested)
            })
    }
    let independent_store_type = matches!(&binding.value_type, ValueType::Reference(_))
        || (matches!(
            &binding.value_type,
            ValueType::InvocationScopedNative { .. }
        ) && package.native_value_is_copyable(&binding.value_type));
    if !independent_store_type
        || unit
            .reference_owner_spans
            .contains(&(binding.span.start, binding.span.end))
        || unit.completion_capture_slots.contains(&binding.span)
        || binding_span_has_interior_mutation(package, unit, binding.span, ClosureWrites::Include)
    {
        return false;
    }
    if unit.local_functions().any(|function| {
        function.captures.contains(&binding.name)
            && package
                .resolve_name_at(unit, function.span.start, &binding.name)
                .and_then(|symbol| symbol.declaration_span)
                == Some(binding.span)
    }) {
        return matches!(binding.value_type, ValueType::Reference(_))
            && captured_reference_stores_are_independent(package, unit, binding);
    }
    let Some(body) = binding.scope.and_then(|scope| body(&unit.tree.root, scope)) else {
        return false;
    };
    body.children
        .iter()
        .try_fold(0, |count, statement| {
            stores(package, unit, statement, binding.span, true).map(|writes| count + writes)
        })
        .is_some_and(|stores| stores > 1)
}

// The last store in a protected body commits only on its normal exit. Its
// operands can throw, but a handler then observes the old value. Earlier
// stores can reach handlers, and a finalizer can see either outcome.
fn skips_store(store: Span, written: &[ControlRegion], read: &[ControlRegion]) -> bool {
    written.iter().any(|region| {
        matches!(region, ControlRegion::Protected { attempt, last }
            if *last == store.start
                && read.iter().any(|r| matches!(r, ControlRegion::Arm(owner, _) if owner == attempt)))
    })
}

pub(crate) fn binding_store_value_is_read(
    package: &SemanticPackage,
    declaration_span: Span,
    store_span: Span,
) -> bool {
    let events = package
        .binding_events
        .get(&span_key(declaration_span))
        .or_else(|| {
            let unit = package
                .units
                .iter()
                .find(|unit| unit.source.id() == declaration_span.file)?;
            let identity = unit.flow_binding_ids.get(&span_key(declaration_span))?;
            package.binding_events.get(&span_key(*identity))
        });
    let Some(events) = events else {
        return false;
    };
    let Some((store, store_loops, store_regions)) =
        events.iter().enumerate().find_map(|(index, event)| {
            let BindingEvent::Write {
                span,
                loops,
                regions,
                ..
            } = event
            else {
                return None;
            };
            (*span == store_span).then_some((index, loops, regions))
        })
    else {
        return false;
    };
    let mut intervening_stores: Vec<&[ControlRegion]> = Vec::new();
    for event in &events[store + 1..] {
        match event {
            BindingEvent::Read { regions, .. }
                if !regions_conflict(store_regions, regions)
                    && !skips_store(store_span, store_regions, regions)
                    && !intervening_stores
                        .iter()
                        .any(|intervening| later_store_replaces(regions, intervening)) =>
            {
                return true;
            }
            BindingEvent::Write { regions, .. } => {
                if later_store_replaces(store_regions, regions) {
                    return false;
                }
                intervening_stores.push(regions.as_slice());
            }
            BindingEvent::Read { .. } => {}
        }
    }
    !store_loops.is_empty()
        && events.iter().any(|event| {
            let BindingEvent::Read {
                loops: read_loops, ..
            } = event
            else {
                return false;
            };
            store_loops
                .iter()
                .any(|store_loop| read_loops.contains(store_loop))
        })
}

fn record_binding_reads(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    events: &mut BTreeMap<(u32, usize, usize), Vec<BindingEvent>>,
    declaration_name: bool,
    loops: &[Span],
    regions: &[ControlRegion],
) {
    let function_span = unit
        .enclosing_function_spans
        .get(&node.span.start)
        .copied()
        .flatten();
    let typed_declaration = unit.typed_bindings.iter().rev().find(|binding| {
        binding.name == node_text(&unit.source, node)
            && binding.is_visible_at(unit.source.id(), node.span.start)
            && unit
                .enclosing_function_spans
                .get(&binding.span.start)
                .copied()
                .flatten()
                == function_span
    });
    let declaration_span = typed_declaration.map(|binding| binding.span).or_else(|| {
        package
            .resolve_name_at(unit, node.span.start, node_text(&unit.source, node))
            .and_then(|symbol| symbol.declaration_span)
    });
    if !declaration_name {
        let mut record = |declaration_span| {
            events
                .entry(span_key(declaration_span))
                .or_default()
                .push(BindingEvent::Read {
                    span: node.span,
                    loops: loops.to_vec(),
                    regions: regions.to_vec(),
                });
        };
        if let Some(identity) = unit.flow_binding_ids.get(&span_key(node.span)) {
            // Pair reads with writes on the same storage identity; value
            // provenance is tracked independently by flow_read_bindings.
            record(*identity);
        } else if let Some(declaration_span) = declaration_span {
            record(declaration_span);
        }
    }
}
