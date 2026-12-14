//! Distinguish actual moved-value errors from generated try capture restrictions.
use super::super::capabilities::rust_value_is_copy;
use super::super::prelude::*;
use super::liveness::{CompletionReads, Flow};
use std::cell::OnceCell;

fn named_value(mut node: &SyntaxNode) -> &SyntaxNode {
    while node.kind == SyntaxKind::GroupExpression && node.children.len() == 1 {
        node = &node.children[0];
    }
    node
}

fn rebinds(unit: &SemanticUnit, node: &SyntaxNode, binding: Span) -> bool {
    (node.kind == SyntaxKind::Assignment
        && node
            .children
            .first()
            .and_then(|target| super::binding_identity_at(unit, target))
            == Some(binding))
        || node
            .children
            .iter()
            .any(|child| rebinds(unit, child, binding))
}

// Ordinary by-value arguments can be cloned. Explicit moves and consuming
// receivers transfer even a reusable value.
fn transfers_ownership(package: &SemanticPackage, unit: &SemanticUnit, ty: &ValueType) -> bool {
    !super::super::objects::value_type_is_cloneable(package, unit, ty)
        || application_is_resource_owning(package, ty)
}

fn captured_transfer(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    statement: &SyntaxNode,
    value: &SyntaxNode,
    explicit: bool,
) -> Option<(Span, Span)> {
    let value = named_value(value);
    let ty = unit.inferred_value_type(value)?;
    let binding = super::binding_identity_at(unit, value)?;
    (binding.start < statement.span.start
        && !rust_value_is_copy(&ty)
        && !package.native_value_is_copyable(&ty)
        && !matches!(
            ty,
            ValueType::Reference(_)
                | ValueType::MutableReference(_)
                | ValueType::SharedReference(_)
        )
        && (explicit || transfers_ownership(package, unit, &ty))
        && rebinds(unit, statement, binding))
    .then_some((value.span, binding))
}

fn visit_consumption(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    consume: &mut impl FnMut(&SyntaxNode, bool) -> Result<(), SemanticFailure>,
) -> Result<(), SemanticFailure> {
    let receiver = if node.kind == SyntaxKind::CallExpression
        && let Some(callee) = node.children.first()
        && let Some((receiver, ty, member)) =
            super::super::diagnostics::typed_member_call(unit, callee)
        && super::super::diagnostics::member_invocation_mode_at(
            package, unit, receiver, &ty, &member,
        ) == InvocationMode::Consuming
    {
        let native_clone_conversion = matches!(&ty, ValueType::Object(identity)
            if package.projection.item(&identity.namespace, &identity.name).is_some()
                && super::super::objects::value_type_is_cloneable(package, unit, &ty));
        Some((receiver, !native_clone_conversion))
    } else if node.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, node).as_deref() == Some("move")
    {
        node.children.last().map(|value| (value, true))
    } else {
        None
    };
    if let Some((receiver, explicit)) = receiver {
        // Source consuming receivers and explicit moves transfer; projected owned
        // Clone receivers retain their canonical clone conversion.
        consume(receiver, explicit)?;
    }
    if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
        && let Some(contract) = function_contract_for_call(package, unit, callee)
    {
        let projected = super::super::bindings::projected_function_for_call(
            package,
            unit,
            callee,
            crate::syntax::call_is_unsafe(node),
        );
        for (index, parameter) in contract.parameters.iter().enumerate() {
            let borrowed = projected
                .and_then(|function| function.parameters.get(index))
                .is_some_and(|parameter| parameter.borrowed)
                || parameter.element_value_type().is_some_and(|ty| {
                    matches!(
                        ty,
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_)
                    )
                });
            if !borrowed
                && let Some(value) = argument_for_parameter(unit, arguments, contract, index)
            {
                consume(value, false)?;
            }
        }
    }
    for child in &node.children {
        if !matches!(
            child.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            visit_consumption(package, unit, child, consume)?;
        }
    }
    Ok(())
}

fn contains_try(node: &SyntaxNode) -> bool {
    node.kind == SyntaxKind::TryStatement
        || node.children.iter().any(|child| {
            !matches!(
                child.kind,
                SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
            ) && contains_try(child)
        })
}

struct CaptureValidation<'a> {
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    function: &'a SyntaxNode,
    captures: Flow,
    execution: OnceCell<CompletionReads>,
}

impl CaptureValidation<'_> {
    fn visit(
        &self,
        node: &SyntaxNode,
        regions: &mut BTreeSet<Span>,
    ) -> Result<(), SemanticFailure> {
        let Self { package, unit, .. } = *self;
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            return collect_inline_regions(package, unit, node, regions);
        }
        if node.kind == SyntaxKind::TryStatement {
            let asynchronous = OnceCell::new();
            visit_consumption(package, unit, node, &mut |value, explicit| {
                let Some((value, binding)) =
                    captured_transfer(package, unit, node, value, explicit)
                else {
                    return Ok(());
                };
                if !self
                    .captures
                    .completion_reads_without_rewrite(node, value, binding)
                {
                    return Ok(());
                }
                if !*asynchronous
                    .get_or_init(|| crate::syntax::contains_await(node, unit.source.text()))
                {
                    match self
                        .execution
                        .get_or_init(|| CompletionReads::new(package, unit, self.function))
                        .reads_after_transfer(value, binding)
                    {
                        Some(false) => {
                            regions.insert(node.span);
                            return Ok(());
                        }
                        Some(true) => {
                            return Err(failure(
                                &unit.source,
                                "T0058",
                                "a completion path reads a moved value before it is rebound",
                                value,
                            ));
                        }
                        None => {}
                    }
                }
                Err(failure(
                    &unit.source,
                    "T0058",
                    "a try closure cannot restore an outer non-Copy value after consuming it; acquire and consume the value inside the try or move consumption outside the try",
                    value,
                ))
            })?;
        }
        for child in &node.children {
            self.visit(child, regions)?;
        }
        Ok(())
    }
}

fn collect_inline_regions(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    regions: &mut BTreeSet<Span>,
) -> Result<(), SemanticFailure> {
    if matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    ) && contains_try(node)
    {
        let validation = CaptureValidation {
            package,
            unit,
            function: node,
            captures: Flow::new(package, unit, node),
            execution: OnceCell::new(),
        };
        for child in &node.children {
            validation.visit(child, regions)?;
        }
        return Ok(());
    }
    for child in &node.children {
        collect_inline_regions(package, unit, child, regions)?;
    }
    Ok(())
}

pub(super) fn inline_completion_regions(
    package: &SemanticPackage,
    unit: &SemanticUnit,
) -> Result<BTreeSet<Span>, SemanticFailure> {
    let mut regions = BTreeSet::new();
    collect_inline_regions(package, unit, &unit.tree.root, &mut regions)?;
    Ok(regions)
}

fn collect(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    writes_only: bool,
    bindings: &mut BTreeSet<Span>,
) {
    if matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    ) {
        return;
    }
    let target = if writes_only {
        (node.kind == SyntaxKind::Assignment)
            .then(|| node.children.first())
            .flatten()
    } else {
        (node.kind == SyntaxKind::Name).then_some(node)
    };
    if let Some(binding) = target.and_then(|target| super::binding_identity_at(unit, target)) {
        bindings.insert(binding);
    }
    for child in &node.children {
        collect(unit, child, writes_only, bindings);
    }
}

fn completion_uses(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    statement: &SyntaxNode,
    loop_start: Option<usize>,
) -> (BTreeSet<Span>, BTreeSet<Span>) {
    let mut uses = BTreeSet::new();
    let mut carried = BTreeSet::new();
    let repeating =
        loop_start.filter(|_| crate::syntax::contains_await(statement, unit.source.text()));
    visit_consumption(package, unit, statement, &mut |value, explicit| {
        let value = named_value(value);
        let Some(binding) = super::binding_identity_at(unit, value) else {
            return Ok(());
        };
        let implicit = if explicit {
            None
        } else {
            unit.inferred_value_type(value)
        };
        if matches!(
            implicit,
            Some(ValueType::Function(..) | ValueType::AsyncFunction(..))
        ) {
            return Ok(());
        }
        uses.insert(binding);
        // A future captures the owner before choosing an exit. A move may
        // only return, yet a different route can start another iteration.
        if repeating.is_some_and(|start| binding.end <= start)
            && (explicit || implicit.is_some_and(|ty| transfers_ownership(package, unit, &ty)))
        {
            carried.insert(binding);
        }
        Ok(())
    })
    .expect("collecting completion transfers is infallible");
    (uses, carried)
}

pub(super) fn completion_capture_slots(
    package: &SemanticPackage,
    unit: &SemanticUnit,
) -> BTreeSet<Span> {
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        flow: Option<&Flow>,
        function: Option<Span>,
        loop_start: Option<usize>,
        slots: &mut BTreeSet<Span>,
    ) {
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            let flow = contains_try(node).then(|| Flow::new(package, unit, node));
            for child in &node.children {
                visit(
                    package,
                    unit,
                    child,
                    flow.as_ref(),
                    Some(node.span),
                    None,
                    slots,
                );
            }
            return;
        }
        let loop_start = match (node.kind, node.children.as_slice()) {
            // A C-style for initializer runs once, so its bindings also
            // live across iterations. For-each targets are rebound each time.
            (SyntaxKind::ForStatement, [_, _, _, body]) => Some(body.span.start),
            (SyntaxKind::WhileStatement | SyntaxKind::ForStatement, _) => Some(node.span.start),
            _ => loop_start,
        };
        if node.kind == SyntaxKind::TryStatement
            && let Some(flow) = flow
        {
            let mut writes = BTreeSet::new();
            let (body_uses, carried_transfers) = completion_uses(package, unit, node, loop_start);
            let mut uses = BTreeSet::new();
            collect(unit, node, true, &mut writes);
            if let Some(finally) = node
                .children
                .iter()
                .find(|clause| clause.kind == SyntaxKind::FinallyClause)
            {
                collect(unit, finally, false, &mut uses);
            }
            for binding in unit.typed_bindings.iter().filter(|binding| {
                binding.span.end <= node.span.start
                    && ((binding.scope == function
                        && !matches!(binding.name.as_str(), "self" | "this")
                        && carried_transfers.contains(&binding.span))
                        || (writes.contains(&binding.span)
                            && body_uses.contains(&binding.span)
                            && (uses.contains(&binding.span)
                                || flow.reads_after_without_rewrite(node, binding.span))))
            }) {
                if !rust_value_is_copy(&binding.value_type)
                    && !package.native_value_is_copyable(&binding.value_type)
                    && !matches!(
                        &binding.value_type,
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_)
                    )
                {
                    slots.insert(binding.span);
                }
            }
        }
        for child in &node.children {
            visit(package, unit, child, flow, function, loop_start, slots);
        }
    }
    let mut slots = BTreeSet::new();
    visit(package, unit, &unit.tree.root, None, None, None, &mut slots);
    slots
}
