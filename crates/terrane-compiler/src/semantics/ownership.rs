use super::{
    mutation::{ClosureWrites, binding_span_is_mutated_in},
    prelude::*,
    types::ungrouped_expression,
};
use crate::rust_interop::projection::NativeOperation;
mod callable_captures;
#[cfg(test)]
mod evaluation_tests;
mod exclusive_loans;
pub(super) mod implicit_transfers;
mod lifetime_ends;
mod reference_uses;
use exclusive_loans::{
    OwnerAccessWindow, first_owner_access_between, has_exclusive_lineage, owner_paths_overlap,
    owner_place_path, reference_descends_from,
};
use lifetime_ends::LifetimeEnds;
use reference_uses::ReferenceUses;

// An escaping read owns its lender. In particular, a non-Clone list must
// transfer, even when the future eventually passes only a slice to Rust.
fn retains_sequence(
    unit: &SemanticUnit,
    call: Span,
    asynchronous: bool,
    parameter: &crate::rust_interop::projection::ProjectedParameter,
) -> bool {
    asynchronous
        && parameter.borrows_sequence()
        && immediate_await(unit, &unit.tree.root, call).is_none()
}

fn native_loan(
    unit: &SemanticUnit,
    call: Span,
    function: Option<&NativeOperation>,
    index: usize,
) -> Option<ReferenceAuthority> {
    let function = function?;
    let parameter = function.parameters.get(index)?;
    if unit
        .projected_call_specializations
        .get(&(call.file, call.start, call.end))
        .is_some_and(|plan| plan.lends_callback(index))
    {
        return Some(ReferenceAuthority::ReadOnly);
    }
    if !parameter.borrowed || retains_sequence(unit, call, function.is_async(), parameter) {
        return None;
    }
    Some(if parameter.mutable_borrow {
        ReferenceAuthority::Exclusive
    } else {
        ReferenceAuthority::ReadOnly
    })
}

pub(super) fn immediate_await(
    unit: &SemanticUnit,
    ancestor: &SyntaxNode,
    call: Span,
) -> Option<Span> {
    if ancestor.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, ancestor).as_deref() == Some("await")
        && ancestor
            .children
            .last()
            .is_some_and(|operand| ungrouped_expression(operand).span == call)
    {
        return Some(ancestor.span);
    }
    ancestor
        .span_candidates(call)
        .iter()
        .filter(|child| {
            child.span.start <= call.start && call.end <= child.span.end && child.span != call
        })
        .find_map(|child| immediate_await(unit, child, call))
}

fn requires_noncopyable_projection_access(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    snapshot: bool,
) -> Result<bool, SemanticFailure> {
    let value = ungrouped_expression(value);
    if !matches!(
        value.kind,
        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression
    ) {
        return Ok(false);
    }
    let Some(value_type) = infer_value_type(unit, value, &unit.typed_bindings)? else {
        return Ok(false);
    };
    if matches!(&value_type, ValueType::TypeParameter(_)) {
        return Ok(true);
    }
    if snapshot
        && matches!(value_type, ValueType::Object(_))
        && super::collections::field_base(value).kind == SyntaxKind::IndexExpression
        && !value_type_is_cloneable(package, unit, &value_type)
    {
        return Ok(true);
    }
    if value.kind == SyntaxKind::IndexExpression {
        return Ok(false);
    }
    let mut payload_type = &value_type;
    while let ValueType::Optional(inner) = payload_type {
        payload_type = inner;
    }
    if super::collection_uses_unique_storage(package, payload_type) {
        return is_instance_field(package, unit, value);
    }
    if matches!(
        payload_type,
        ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects)
            if effects.modes.written == InvocationMode::Consuming
    ) {
        return is_instance_field(package, unit, value);
    }
    if snapshot
        && matches!(
            payload_type,
            ValueType::List(_)
                | ValueType::Tuple(_, _)
                | ValueType::Map(_, _)
                | ValueType::Set(_)
                | ValueType::UnorderedMap(_, _)
                | ValueType::UnorderedSet(_)
        )
    {
        let mut depends_on_parameter = false;
        super::capabilities::walk_value_type(payload_type, &mut |part| {
            depends_on_parameter |= matches!(part, ValueType::TypeParameter(_));
        });
        // Direct fields of fresh owned receivers can be transferred. Check
        // snapshots of existing storage, not those transfers or ordinary borrows.
        if depends_on_parameter
            && !value_type_is_cloneable(package, unit, payload_type)
            && let Some(receiver) = value.children.first().map(ungrouped_expression)
            && (!matches!(
                receiver.kind,
                SyntaxKind::CallExpression | SyntaxKind::ConstructionExpression
            ) || !matches!(
                infer_value_type(unit, receiver, &unit.typed_bindings)?,
                Some(ValueType::Object(_))
            ))
        {
            return is_instance_field(package, unit, value);
        }
    }
    Ok(matches!(value_type, ValueType::MutableReference(_))
        || (!matches!(
            value_type,
            ValueType::Reference(_) | ValueType::SharedReference(_)
        ) && value_type_contains_nonclone_foreign(unit, &value_type)))
}

fn is_instance_field(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    callee: &SyntaxNode,
) -> Result<bool, SemanticFailure> {
    let callee = ungrouped_expression(callee);
    if callee.kind != SyntaxKind::MemberExpression {
        return Ok(false);
    }
    let [receiver, member] = callee.children.as_slice() else {
        return Ok(false);
    };
    let Some(receiver_type) =
        super::member_inference::infer_receiver_value_type(unit, receiver, &unit.typed_bindings)?
    else {
        return Ok(false);
    };
    let mut receiver_type = &receiver_type;
    while let ValueType::Reference(inner)
    | ValueType::MutableReference(inner)
    | ValueType::SharedReference(inner) = receiver_type
    {
        receiver_type = inner.value_type_ref();
    }
    let ValueType::Object(identity) = receiver_type else {
        return Ok(false);
    };
    Ok(package
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .find(|object| object.identity.base() == identity.base())
        .is_some_and(|object| {
            super::objects::effective_object_fields(package, object)
                .iter()
                .any(|field| !field.is_static && field.name == node_text(&unit.source, member))
        }))
}

fn validate_callable_field_invocation(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    callee: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    let callee = ungrouped_expression(callee);
    if is_instance_field(package, unit, callee)?
        && matches!(
            infer_value_type(unit, callee, &unit.typed_bindings)?,
            Some(ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects))
                if effects.modes.written == InvocationMode::Consuming
        )
    {
        return Err(SemanticFailure {
            source: unit.source.clone(),
            diagnostics: vec![Diagnostic::error(
                "T0135",
                "a consuming callable field must be explicitly moved out before invocation",
                callee.span,
            )
            .with_help(
                "when ownership permits, bind `callback = move owner.field`, then invoke `callback;`",
            )],
        });
    }
    Ok(())
}

fn validate_static_callable_field_read(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    if value.kind != SyntaxKind::StaticMemberExpression {
        return Ok(());
    }
    let [receiver, member] = value.children.as_slice() else {
        return Ok(());
    };
    let Some(identity) = class_designator_identity(unit, receiver) else {
        return Ok(());
    };
    let field = package
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .find(|object| object.identity.base() == identity.base())
        .is_some_and(|object| {
            super::objects::effective_object_fields(package, object)
                .iter()
                .any(|field| field.is_static && field.name == node_text(&unit.source, member))
        });
    if !field {
        return Ok(());
    }
    let Some(mut value_type) = infer_value_type(unit, value, &unit.typed_bindings)? else {
        return Ok(());
    };
    while let ValueType::Optional(inner) = value_type {
        value_type = *inner;
    }
    if matches!(
        value_type,
        ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects)
            if effects.modes.written == InvocationMode::Consuming
    ) {
        return Err(failure(
            &unit.source,
            "T0135",
            "static consuming callable fields cannot be read or moved; static slots require Clone snapshots",
            value.span,
        ));
    }
    Ok(())
}

fn validate_field_snapshot(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    let value = ungrouped_expression(value);
    // Indexed snapshots are checked with their borrow/observation mode in
    // collections::validate_index_read, including the element's copy capability.
    if value.kind == SyntaxKind::MemberExpression
        && requires_noncopyable_projection_access(package, unit, value, true)?
    {
        return Err(failure(
            &unit.source,
            "T0135",
            "field snapshot cannot copy a non-Clone or unconstrained value; borrow the field or use explicit `move` through a mutable receiver",
            value.span,
        ));
    }
    Ok(())
}

pub(super) fn validate_async_field_borrow(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    if requires_noncopyable_projection_access(package, unit, value, false)? {
        validate_async_receiver_field_borrow(unit, value)?;
    }
    Ok(())
}

fn validate_async_receiver_field_borrow(
    unit: &SemanticUnit,
    value: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    if ungrouped_expression(value).kind != SyntaxKind::MemberExpression {
        return Ok(());
    }
    let mut root = ungrouped_expression(value);
    while matches!(
        root.kind,
        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression
    ) {
        root = ungrouped_expression(&root.children[0]);
    }
    if root.kind == SyntaxKind::Name
        && node_text(&unit.source, root) == "this"
        && unit
            .functions_containing(value.span)
            .filter(|function| function.owner.is_some())
            .min_by_key(|function| function.span.end - function.span.start)
            .is_some_and(|function| {
                function.is_async
                    && !function.is_static
                    && function.written_invocation_mode != InvocationMode::Consuming
            })
    {
        return Err(SemanticFailure {
            source: unit.source.clone(),
            diagnostics: vec![Diagnostic::error(
                "T0135",
                "borrowing an inline field of an async receiver requires an unsupported scoped lender",
                ungrouped_expression(value).span,
            ).with_help(
                "call a synchronous helper through `this`; for copyable fields, bind an owned snapshot before awaiting; when mutation is permitted, explicitly take an optional field before use",
            )],
        });
    }
    Ok(())
}

fn moved_binding_failure(
    unit: &SemanticUnit,
    binding: usize,
    span: Span,
    already: bool,
) -> SemanticFailure {
    let binding = &unit.typed_bindings[binding];
    if matches!(binding.value_type, ValueType::MutableReference(_)) {
        return SemanticFailure {
            source: unit.source.clone(),
            diagnostics: vec![
                Diagnostic::error(
                    "T0058",
                    format!("`{}` was moved and is no longer available", binding.name),
                    span,
                )
                .with_help("bind a new name with `mutable ref` to establish another loan"),
            ],
        };
    }
    let already = if already { "already " } else { "" };
    failure(
        &unit.source,
        "T0058",
        format!(
            "`{}` was {already}moved and is unavailable until rebound",
            binding.name
        ),
        span,
    )
}

pub(super) fn native_await_consumed_name<'a>(
    unit: &SemanticUnit,
    await_node: &SyntaxNode,
    mut operand: &'a SyntaxNode,
) -> Option<&'a SyntaxNode> {
    unit.checked_native_await_at(await_node.span)?;
    // A grouped or explicitly moved name still consumes the same storage.
    loop {
        operand = ungrouped_expression(operand);
        match operand.kind {
            SyntaxKind::Name => return Some(operand),
            SyntaxKind::UnaryExpression
                if unary_operator_text(unit, operand).as_deref() == Some("move") =>
            {
                operand = operand.children.last()?;
            }
            _ => return None,
        }
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "move provenance and its control-flow join remain one auditable analysis"
)]
pub(super) fn validate_moves(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    fn binding_at(unit: &SemanticUnit, name: &str, position: usize) -> Option<usize> {
        let identity = unit
            .flow_binding_ids
            .get(&(unit.source.id(), position, position + name.len()))
            .copied();
        identity
            .and_then(|span| unit.binding_index_at(span))
            .or_else(|| {
                unit.binding_indices_named(name)
                    .iter()
                    .rev()
                    .copied()
                    .find(|&i| unit.typed_bindings[i].is_visible_at(unit.source.id(), position))
            })
    }

    fn noncopyable_value_type(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        value_type: &ValueType,
    ) -> bool {
        if let ValueType::Union(arms) = value_type {
            return arms
                .iter()
                .any(|arm| noncopyable_value_type(package, unit, arm));
        }
        if matches!(value_type, ValueType::InvocationScopedNative { .. }) {
            return !package.native_value_is_copyable(value_type);
        }
        matches!(
            value_type,
            ValueType::MutableReference(_)
                | ValueType::Task(_, _)
                | ValueType::ScopedTask(_, _)
                | ValueType::TaskGroup(_)
                | ValueType::Iterator(_)
        ) || matches!(
            value_type,
            ValueType::Function(_, _, effects)
                | ValueType::AsyncFunction(_, _, _, effects)
                if effects.modes.written == InvocationMode::Consuming
        ) || super::objects::application_is_resource_owning(package, value_type)
            || !super::objects::value_type_is_cloneable(package, unit, value_type)
            || matches!(
                value_type,
                ValueType::Object(identity) if source_iterator_object(unit, identity)
            )
    }

    fn noncopyable_binding(package: &SemanticPackage, unit: &SemanticUnit, binding: usize) -> bool {
        fn binding_is_noncopyable(
            package: &SemanticPackage,
            unit: &SemanticUnit,
            binding_index: usize,
            visiting: &mut BTreeSet<Span>,
        ) -> bool {
            let binding = &unit.typed_bindings[binding_index];
            if !visiting.insert(binding.span) {
                return true;
            }
            let value_type = unit
                .flow_binding_types
                .get(&binding.span)
                .unwrap_or(&binding.value_type);
            let noncopyable = noncopyable_value_type(package, unit, value_type)
                || binding_source_initializer(unit, binding).is_some_and(|initializer| {
                    initializer_captures_noncopyable(package, unit, initializer, visiting)
                });
            visiting.remove(&binding.span);
            noncopyable
        }

        fn initializer_captures_noncopyable(
            package: &SemanticPackage,
            unit: &SemanticUnit,
            node: &SyntaxNode,
            visiting: &mut BTreeSet<Span>,
        ) -> bool {
            if node.kind == SyntaxKind::AnonymousFunction
                && let Some(contract) = super::bindings::callback_contract(package, unit, node)
                && contract.captures.iter().any(|capture| {
                    package
                        .resolve_name_at(unit, node.span.start, capture)
                        .and_then(|symbol| symbol.declaration_span)
                        .and_then(|span| {
                            let captured_index = unit.binding_index_at(span)?;
                            Some(binding_is_noncopyable(
                                package,
                                unit,
                                captured_index,
                                visiting,
                            ))
                        })
                        .unwrap_or(false)
                })
            {
                return true;
            }
            node.children
                .iter()
                .any(|child| initializer_captures_noncopyable(package, unit, child, visiting))
        }

        binding_is_noncopyable(package, unit, binding, &mut BTreeSet::new())
    }

    fn resource_type(package: &SemanticPackage, value_type: &ValueType) -> bool {
        match value_type {
            ValueType::Union(arms) => arms.iter().any(|arm| resource_type(package, arm)),
            _ => super::objects::application_is_resource_owning(package, value_type),
        }
    }

    fn resource_binding(package: &SemanticPackage, unit: &SemanticUnit, binding: usize) -> bool {
        let binding = &unit.typed_bindings[binding];
        let value_type = unit
            .flow_binding_types
            .get(&binding.span)
            .unwrap_or(&binding.value_type);
        resource_type(package, value_type)
    }

    fn source_iterator_object(unit: &SemanticUnit, identity: &ObjectIdentity) -> bool {
        object_method_contract(unit, identity, "next", false).is_some_and(|function| {
            matches!(function.return_type, Some(ValueType::IterationStep(_)))
        })
    }

    fn method_consumes_receiver(
        package: &SemanticPackage,
        object_identity: &ObjectIdentity,
        method_name: &str,
    ) -> bool {
        crate::rust_interop::projection::bound_operation(package.projection.bind_native_method(
            &object_identity.namespace,
            &object_identity.name,
            object_identity.native_projection.as_deref(),
            method_name,
            false,
            false,
        ))
        .is_some_and(|method| {
            method
                .receiver
                .is_some_and(crate::rust_interop::projection::Receiver::consumes)
        }) || method_contract(package, object_identity, method_name, false)
            .is_some_and(|method| method.written_invocation_mode == InvocationMode::Consuming)
    }

    #[derive(Default)]
    struct LoopMoveExits {
        breaks: Option<BTreeSet<usize>>,
        continues: Option<BTreeSet<usize>>,
        returns: Option<BTreeSet<usize>>,
        throws: Option<BTreeSet<usize>>,
    }
    impl LoopMoveExits {
        fn merge(&mut self, other: Self) {
            for (destination, source) in [
                (&mut self.breaks, other.breaks),
                (&mut self.continues, other.continues),
                (&mut self.returns, other.returns),
                (&mut self.throws, other.throws),
            ] {
                if let Some(source) = source {
                    destination.get_or_insert_with(BTreeSet::new).extend(source);
                }
            }
        }
    }

    // Branch/call bookkeeping belongs only to those nodes, not every operand
    // frame of a left-associated expression on a default-stack editor worker.
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        write_place: bool,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<(), SemanticFailure> {
        validate_node_reads(package, unit, node, write_place)?;
        if visit_operation(
            package,
            unit,
            node,
            moved,
            write_place,
            resource_objects,
            loop_exits,
        )? {
            Ok(())
        } else {
            visit_children(
                package,
                unit,
                node,
                moved,
                write_place,
                resource_objects,
                loop_exits,
            )
        }
    }

    #[inline(never)]
    fn validate_node_reads(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        write_place: bool,
    ) -> Result<(), SemanticFailure> {
        if !write_place {
            validate_static_callable_field_read(package, unit, node)?;
        }
        if matches!(
            node.kind,
            SyntaxKind::Binding | SyntaxKind::Assignment | SyntaxKind::ReturnStatement
        ) && let Some(value) = node.children.last()
        {
            validate_field_snapshot(package, unit, value)?;
        }
        if node.kind == SyntaxKind::UnaryExpression
            && unary_operator_text(unit, node).as_deref() == Some("move")
            && let Some(value) = node.children.last().map(ungrouped_expression)
            && matches!(
                value.kind,
                SyntaxKind::IndexExpression | SyntaxKind::MemberExpression
            )
            && super::collections::resource_indexed_place(package, unit, value)
        {
            return Err(failure(
                &unit.source,
                "T0135",
                "cannot move out of an indexed resource; remove the item to take ownership",
                value.span,
            ));
        }
        if node.kind == SyntaxKind::BinaryExpression
            && let [left, right] = node.children.as_slice()
        {
            let operator = unit.source.text()[left.span.end..right.span.start].trim();
            // Equality against none observes presence, not an owned field value.
            let presence = matches!(operator, "==" | "!=")
                && (infer_value_type(unit, left, &unit.typed_bindings)?
                    == Some(ValueType::Scalar(ScalarType::None))
                    || infer_value_type(unit, right, &unit.typed_bindings)?
                        == Some(ValueType::Scalar(ScalarType::None)));
            if !presence {
                validate_field_snapshot(package, unit, left)?;
                validate_field_snapshot(package, unit, right)?;
            }
        }
        if matches!(
            node.kind,
            SyntaxKind::IfStatement | SyntaxKind::WhileStatement
        ) && let Some(condition) = node.children.first()
        {
            validate_field_snapshot(package, unit, condition)?;
        }
        if node.kind == SyntaxKind::IndexExpression
            && let Some(index) = node.children.get(1)
        {
            validate_field_snapshot(package, unit, index)?;
        }
        if node.kind == SyntaxKind::ForStatement
            && let Some(collection) = node.children.get(1)
            && !infer_value_type(unit, collection, &unit.typed_bindings)?
                .is_some_and(|ty| super::collections::implicitly_borrows_iteration(package, &ty))
        {
            validate_field_snapshot(package, unit, collection)?;
        }
        if node.kind == SyntaxKind::TypeMembershipExpression
            && let Some(value) = node.children.first()
        {
            validate_field_snapshot(package, unit, value)?;
        }
        if let Some(selector) = node.switch_selector() {
            validate_field_snapshot(package, unit, selector)?;
        }
        if node.kind == SyntaxKind::UnaryExpression
            && !matches!(
                unary_operator_text(unit, node).as_deref(),
                Some("ref" | "mutable ref" | "move")
            )
            && let Some(operand) = node.children.last()
        {
            validate_field_snapshot(package, unit, operand)?;
        }
        Ok(())
    }

    fn visit_children(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        write_place: bool,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<(), SemanticFailure> {
        for (index, child) in node.children.iter().enumerate() {
            if !super::scope_flow::is_flow_value_child(node, index, child) {
                continue;
            }
            visit(
                package,
                unit,
                child,
                moved,
                write_place && node.kind == SyntaxKind::GroupExpression,
                resource_objects,
                loop_exits,
            )?;
            if matches!(node.kind, SyntaxKind::Block | SyntaxKind::ElseClause)
                && !super::scope_validation::statement_may_fall_through(child)
            {
                break;
            }
        }
        match node.kind {
            SyntaxKind::BreakStatement => loop_exits
                .breaks
                .get_or_insert_with(BTreeSet::new)
                .extend(moved.iter().copied()),
            SyntaxKind::ContinueStatement => loop_exits
                .continues
                .get_or_insert_with(BTreeSet::new)
                .extend(moved.iter().copied()),
            SyntaxKind::ReturnStatement => loop_exits
                .returns
                .get_or_insert_with(BTreeSet::new)
                .extend(moved.iter().copied()),
            SyntaxKind::ThrowStatement => loop_exits
                .throws
                .get_or_insert_with(BTreeSet::new)
                .extend(moved.iter().copied()),
            _ => {}
        }
        Ok(())
    }

    #[inline(never)]
    fn visit_operation(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        write_place: bool,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<bool, SemanticFailure> {
        validate_call_values(package, unit, node)?;
        Ok(
            visit_deferred(package, unit, node, moved, resource_objects, loop_exits)?
                || visit_transfers(package, unit, node, moved, resource_objects, loop_exits)?
                || visit_binding(
                    package,
                    unit,
                    node,
                    moved,
                    write_place,
                    resource_objects,
                    loop_exits,
                )?
                || visit_try(package, unit, node, moved, resource_objects, loop_exits)?
                || visit_match(package, unit, node, moved, resource_objects, loop_exits)?
                || visit_switch(package, unit, node, moved, resource_objects, loop_exits)?
                || visit_select(package, unit, node, moved, resource_objects, loop_exits)?
                || visit_if(package, unit, node, moved, resource_objects, loop_exits)?
                || visit_loop(package, unit, node, moved, resource_objects, loop_exits)?,
        )
    }

    #[inline(never)]
    #[expect(
        clippy::too_many_lines,
        reason = "call read checks retain diagnostic precedence"
    )]
    fn validate_call_values(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
    ) -> Result<(), SemanticFailure> {
        if node.kind == SyntaxKind::CallExpression
            && let [callee, arguments] = node.children.as_slice()
        {
            let enum_payload = ungrouped_expression(callee).kind
                == SyntaxKind::ConstructionExpression
                && infer_value_type(unit, node, &unit.typed_bindings)?.is_some_and(|ty| {
                    matches!(ty, ValueType::Object(identity)
                        if unit.descriptors.iter().any(|descriptor|
                            descriptor.kind == ObjectKind::Enum
                                && descriptor.identity.base() == identity.base()))
                });
            if enum_payload
                || ungrouped_expression(callee).kind == SyntaxKind::Name
                    && package
                        .resolve_name_at(
                            unit,
                            callee.span.start,
                            node_text(&unit.source, ungrouped_expression(callee)),
                        )
                        .is_some_and(|symbol| {
                            symbol.identity == "/core/output::print"
                                || symbol.identity.starts_with("/core/collections::")
                                    && matches!(
                                        symbol.name.as_str(),
                                        "list"
                                            | "tuple"
                                            | "map"
                                            | "set"
                                            | "unordered-map"
                                            | "unordered-set"
                                    )
                        })
            {
                for argument in &arguments.children {
                    if let Some(value) = argument.children.last() {
                        validate_field_snapshot(package, unit, value)?;
                    }
                }
            }
            let callee = ungrouped_expression(callee);
            validate_callable_field_invocation(package, unit, callee)?;
            let projected = super::bindings::projected_function_for_call(
                package,
                unit,
                callee,
                crate::syntax::call_is_unsafe(node),
            );
            if let Some(function) = projected
                && !function.immediate()
                && function.receiver.is_some()
                && !function
                    .receiver
                    .is_some_and(crate::rust_interop::projection::Receiver::consumes)
                && callee.kind == SyntaxKind::MemberExpression
                && let Some(receiver) = callee.children.first()
            {
                validate_async_field_borrow(package, unit, receiver)?;
            }
            if callee.kind == SyntaxKind::MemberExpression
                && let [receiver, member] = callee.children.as_slice()
            {
                let root = super::collections::field_base(receiver);
                if (matches!(
                    infer_value_type(unit, root, &unit.typed_bindings)?,
                    Some(
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_),
                    )
                ) || super::collections::resource_indexed_place(package, unit, root))
                    && let Some(receiver_type) =
                        infer_value_type(unit, receiver, &unit.typed_bindings)?
                    && super::diagnostics::member_invocation_mode_at(
                        package,
                        unit,
                        receiver,
                        &receiver_type,
                        node_text(&unit.source, member),
                    ) == InvocationMode::Consuming
                {
                    let receiver_type = match &receiver_type {
                        ValueType::Reference(inner)
                        | ValueType::MutableReference(inner)
                        | ValueType::SharedReference(inner) => inner.value_type_ref(),
                        value_type => value_type,
                    };
                    let cloneable_projected = matches!(receiver_type, ValueType::Object(identity)
                        if package.projection.item(&identity.namespace, &identity.name).is_some()
                            && value_type_is_cloneable(package, unit, receiver_type));
                    if !cloneable_projected {
                        return Err(failure(
                            &unit.source,
                            "T0135",
                            "a consuming method cannot move out of a borrowed receiver",
                            root.span,
                        ));
                    }
                }
            }
            if let Some(contract) = function_contract_for_call(package, unit, callee)
                && callee.kind == SyntaxKind::MemberExpression
                && matches!(
                    contract.written_invocation_mode,
                    InvocationMode::Mutable | InvocationMode::Consuming
                )
                && let Some(receiver) = callee.children.first()
                && ungrouped_expression(receiver).kind == SyntaxKind::IndexExpression
                && requires_noncopyable_projection_access(package, unit, receiver, false)?
            {
                return Err(failure(
                    &unit.source,
                    "T0135",
                    "indexed bounded receivers cannot be moved or mutably borrowed without a concrete typed adapter",
                    ungrouped_expression(receiver).span,
                ));
            }
            if let Some(contract) = function_contract_for_call(package, unit, callee) {
                if projected.is_none()
                    && contract.owner.is_some()
                    && !contract.is_static
                    && contract.is_async
                    && matches!(
                        contract.written_invocation_mode,
                        InvocationMode::Shared | InvocationMode::Mutable
                    )
                    && callee.kind == SyntaxKind::MemberExpression
                    && let Some(receiver) = callee.children.first()
                    && matches!(
                        infer_value_type(unit, receiver, &unit.typed_bindings)?,
                        Some(ValueType::Object(_))
                    )
                {
                    validate_async_receiver_field_borrow(unit, receiver)?;
                }
                let asynchronous = projected.is_some_and(|function| function.is_async());
                for (index, parameter) in contract.parameters.iter().enumerate() {
                    let native = projected.and_then(|function| function.parameters.get(index));
                    let retained = native.is_some_and(|parameter| {
                        retains_sequence(unit, node.span, asynchronous, parameter)
                    });
                    let borrowed = native.is_some_and(|parameter| parameter.borrowed)
                        || parameter.value_type.as_ref().is_some_and(|value_type| {
                            matches!(
                                value_type,
                                ValueType::Reference(_)
                                    | ValueType::MutableReference(_)
                                    | ValueType::SharedReference(_)
                            )
                        });
                    if let Some(value) = argument_for_parameter(unit, arguments, contract, index) {
                        if let Some(parameter) = native
                            && parameter.mutable_borrow
                            && parameter.borrows_sequence()
                            && asynchronous
                            && (retained || observation_needs_guard(package, unit, value))
                        {
                            return Err(failure(
                                &unit.source,
                                "T0106",
                                "a writable native sequence needs a stable, guard-free place and an immediate await",
                                value.span,
                            ));
                        }
                        if retained
                            && let Some(
                                ValueType::Reference(inner)
                                | ValueType::MutableReference(inner)
                                | ValueType::SharedReference(inner),
                            ) = unit.inferred_value_type(value)
                            && !value_type_is_cloneable(package, unit, inner.value_type_ref())
                        {
                            return Err(failure(
                                &unit.source,
                                "T0135",
                                "a retained native read cannot copy a move-only list through a reference; await the read immediately or transfer the list",
                                value.span,
                            ));
                        }
                        if borrowed && !retained {
                            validate_async_field_borrow(package, unit, value)?;
                        } else {
                            validate_field_snapshot(package, unit, value)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[inline(never)]
    fn visit_deferred(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<bool, SemanticFailure> {
        if matches!(
            node.kind,
            SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock
        ) {
            let identifiers =
                crate::rust_ir::rust_free_value_identifiers(node_text(&unit.source, node));
            if let Some((_, binding)) = identifiers
                .iter()
                .filter_map(|identifier| {
                    crate::lowering::rust_value_binding_at(unit, node.span.start, identifier)
                })
                .find(|(binding_index, _)| {
                    let binding = &unit.typed_bindings[*binding_index];
                    let value_type = unit
                        .flow_binding_types
                        .get(&binding.span)
                        .unwrap_or(&binding.value_type);
                    !matches!(
                        value_type,
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_)
                    ) && noncopyable_binding(package, unit, *binding_index)
                })
            {
                return Err(failure(
                    &unit.source,
                    "T0134",
                    format!(
                        "inline Rust cannot directly access non-copyable binding `{}`; use a typed Terrane adapter",
                        binding.name
                    ),
                    node.span,
                ));
            }
            return Ok(true);
        }
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            let owned_captures = unit
                .functions
                .iter()
                .find(|contract| contract.span == node.span && !contract.captures.is_empty())
                .filter(|_| {
                    infer_value_type(unit, node, &unit.typed_bindings)
                        .ok()
                        .flatten()
                        .as_ref()
                        .is_some_and(super::bindings::value_type_is_owned_static)
                })
                .into_iter()
                .flat_map(|contract| &contract.captures)
                .filter_map(|capture| binding_at(unit, capture, node.span.start))
                .filter(|index| {
                    let ty = &unit.typed_bindings[*index].value_type;
                    !super::scoped_regions::field_has_native_loan(package, ty)
                        && noncopyable_value_type(package, unit, ty)
                })
                .collect::<Vec<_>>();
            for &binding in &owned_captures {
                if moved.contains(&binding) {
                    return Err(moved_binding_failure(unit, binding, node.span, true));
                }
            }
            let mut nested_moved = moved.clone();
            for child in &node.children {
                visit(
                    package,
                    unit,
                    child,
                    &mut nested_moved,
                    false,
                    resource_objects,
                    loop_exits,
                )?;
            }
            if node.kind == SyntaxKind::AnonymousFunction {
                let captured = nested_moved
                    .difference(moved)
                    .copied()
                    .filter(|binding| unit.typed_bindings[*binding].scope != Some(node.span))
                    .collect::<Vec<_>>();
                moved.extend(captured);
                moved.extend(owned_captures);
            }
            return Ok(true);
        }
        Ok(false)
    }

    #[inline(never)]
    #[expect(
        clippy::too_many_lines,
        reason = "call transfer cases retain diagnostic precedence"
    )]
    fn visit_transfers(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<bool, SemanticFailure> {
        if node.kind == SyntaxKind::UnaryExpression
            && let Some(operand) = node.children.last().map(ungrouped_expression)
            && unary_operator_text(unit, node).as_deref() == Some("move")
            && operand.kind == SyntaxKind::Name
        {
            let name = node_text(&unit.source, operand);
            if let Some(binding) = binding_at(unit, name, operand.span.start)
                && !moved.insert(binding)
            {
                return Err(moved_binding_failure(unit, binding, operand.span, true));
            }
            return Ok(true);
        }
        if node.kind == SyntaxKind::UnaryExpression
            && let Some(operand) = node.children.last()
            && unary_operator_text(unit, node).as_deref() == Some("await")
            && let native_name = native_await_consumed_name(unit, node, operand)
            && let operand = native_name.unwrap_or_else(|| ungrouped_expression(operand))
            && operand.kind == SyntaxKind::Name
            && let Some(binding) =
                binding_at(unit, node_text(&unit.source, operand), operand.span.start)
            && (native_name.is_some()
                || matches!(
                    unit.typed_bindings[binding].value_type,
                    ValueType::Task(_, _)
                ))
        {
            if native_name.is_some()
                && package.binding_uses_shared_storage(unit, &unit.typed_bindings[binding])
            {
                return Err(failure(
                    &unit.source,
                    "T0058",
                    format!(
                        "cannot await `{}` because it is stored in shared storage",
                        unit.typed_bindings[binding].name
                    ),
                    operand.span,
                ));
            }
            visit(
                package,
                unit,
                operand,
                moved,
                false,
                resource_objects,
                loop_exits,
            )?;
            moved.insert(binding);
            return Ok(true);
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(callee) = node.children.first().map(ungrouped_expression)
            && callee.kind == SyntaxKind::Name
            && let Some(binding) =
                binding_at(unit, node_text(&unit.source, callee), callee.span.start)
            && matches!(
                infer_value_type(unit, callee, &unit.typed_bindings)?,
                Some(ValueType::Function(_, _, effects)
                    | ValueType::AsyncFunction(_, _, _, effects))
                    if effects.modes.written == InvocationMode::Consuming
            )
        {
            for child in &node.children {
                visit(
                    package,
                    unit,
                    child,
                    moved,
                    false,
                    resource_objects,
                    loop_exits,
                )?;
            }
            moved.insert(binding);
            return Ok(true);
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(callee) = node.children.first()
            && callee.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = callee.children.as_slice()
            && receiver.kind == SyntaxKind::Name
            && let Ok(Some(ValueType::Object(identity))) =
                infer_value_type(unit, receiver, &unit.typed_bindings)
            && matches!(
                object_field_type(
                    unit,
                    &identity,
                    node_text(&unit.source, member),
                    false,
                ),
                Some(
                    ValueType::Function(_, _, effects)
                        | ValueType::AsyncFunction(_, _, _, effects)
                ) if effects.modes.written == InvocationMode::Consuming
            )
            && let Some(binding) =
                binding_at(unit, node_text(&unit.source, receiver), receiver.span.start)
        {
            for child in &node.children {
                visit(
                    package,
                    unit,
                    child,
                    moved,
                    false,
                    resource_objects,
                    loop_exits,
                )?;
            }
            moved.insert(binding);
            return Ok(true);
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(callee) = node.children.first()
            && callee.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = callee.children.as_slice()
            && receiver.kind == SyntaxKind::Name
            && node_text(&unit.source, member) == "drain"
            && matches!(
                infer_value_type(unit, receiver, &unit.typed_bindings),
                Ok(Some(ValueType::TaskGroup(_)))
            )
            && let Some(binding) =
                binding_at(unit, node_text(&unit.source, receiver), receiver.span.start)
        {
            for child in &node.children {
                visit(
                    package,
                    unit,
                    child,
                    moved,
                    false,
                    resource_objects,
                    loop_exits,
                )?;
            }
            moved.insert(binding);
            return Ok(true);
        }
        if node.kind == SyntaxKind::CallExpression
            && let [callee, arguments] = node.children.as_slice()
            && callee.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = callee.children.as_slice()
            && matches!(
                infer_value_type(unit, receiver, &unit.typed_bindings),
                Ok(Some(ValueType::TaskScope | ValueType::TaskGroup(_)))
            )
            && matches!(node_text(&unit.source, member), "spawn" | "join")
            && let Some(argument) = arguments.children.first()
            && let value = argument.children.last().unwrap_or(argument)
            && value.kind == SyntaxKind::Name
            && let Some(binding) =
                binding_at(unit, node_text(&unit.source, value), value.span.start)
            && match node_text(&unit.source, member) {
                "spawn" => matches!(
                    unit.typed_bindings[binding].value_type,
                    ValueType::Task(_, _)
                ),
                "join" => matches!(
                    unit.typed_bindings[binding].value_type,
                    ValueType::ScopedTask(_, _)
                ),
                _ => false,
            }
        {
            for child in &node.children {
                visit(
                    package,
                    unit,
                    child,
                    moved,
                    false,
                    resource_objects,
                    loop_exits,
                )?;
            }
            moved.insert(binding);
            return Ok(true);
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(callee) = node.children.first()
            && callee.kind == SyntaxKind::MemberExpression
            && let [receiver, member, ..] = callee.children.as_slice()
            && receiver.kind != SyntaxKind::Name
            && let Ok(Some(receiver_type)) = infer_value_type(unit, receiver, &unit.typed_bindings)
            && let ValueType::Object(object_name)
            | ValueType::InvocationScopedNative {
                family: object_name,
                ..
            } = &receiver_type
            && method_consumes_receiver(package, object_name, node_text(&unit.source, member))
            && crate::rust_interop::projection::bound_operation(
                package.projection.bind_native_method(
                    &object_name.namespace,
                    &object_name.name,
                    object_name.native_projection.as_deref(),
                    node_text(&unit.source, member),
                    false,
                    false,
                ),
            )
            .is_none_or(|method| method.chain_role.is_none())
            && match &receiver_type {
                ValueType::InvocationScopedNative { .. } => {
                    matches!(
                        ungrouped_expression(receiver).kind,
                        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression
                    ) && !package.native_value_is_copyable(&receiver_type)
                }
                ValueType::Object(_) => resolved_object_span(package, object_name)
                    .is_some_and(|span| resource_objects.contains(&span_key(span))),
                _ => false,
            }
        {
            return Err(failure(
                &unit.source,
                "T0101",
                "a resource-consuming call requires a named binding; move the member into a binding first",
                receiver.span,
            ));
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(callee) = node.children.first()
            && callee.kind == SyntaxKind::MemberExpression
            && let [receiver, member, ..] = callee.children.as_slice()
            && receiver.kind == SyntaxKind::Name
            && node_text(&unit.source, member) == "close"
            && matches!(
                infer_value_type(unit, receiver, &unit.typed_bindings),
                Ok(Some(
                    ValueType::ChannelSender(_) | ValueType::ChannelReceiver(_)
                ))
            )
            && let Some(binding) =
                binding_at(unit, node_text(&unit.source, receiver), receiver.span.start)
        {
            for child in &node.children {
                visit(
                    package,
                    unit,
                    child,
                    moved,
                    false,
                    resource_objects,
                    loop_exits,
                )?;
            }
            moved.insert(binding);
            return Ok(true);
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(callee) = node.children.first()
            && callee.kind == SyntaxKind::MemberExpression
            && let [receiver, member, ..] = callee.children.as_slice()
        {
            let mut grouped = receiver;
            while grouped.kind == SyntaxKind::GroupExpression {
                let Some(inner) = grouped.children.first() else {
                    break;
                };
                grouped = inner;
            }
            if grouped.kind == SyntaxKind::Name
                && let Some(receiver_type) = infer_value_type(unit, grouped, &unit.typed_bindings)
                    .ok()
                    .flatten()
                && let ValueType::Object(object_name)
                | ValueType::InvocationScopedNative {
                    family: object_name,
                    ..
                } = &receiver_type
                && method_consumes_receiver(package, object_name, node_text(&unit.source, member))
                && let Some(binding) =
                    binding_at(unit, node_text(&unit.source, grouped), grouped.span.start)
                && match &receiver_type {
                    ValueType::InvocationScopedNative { .. } => {
                        !package.native_value_is_copyable(&receiver_type)
                    }
                    ValueType::Object(_) => resource_binding(package, unit, binding),
                    _ => false,
                }
            {
                for (index, child) in node.children.iter().enumerate() {
                    visit(
                        package,
                        unit,
                        child,
                        moved,
                        false,
                        resource_objects,
                        loop_exits,
                    )?;
                    if index == 0 {
                        moved.insert(binding);
                    }
                }
                return Ok(true);
            }
        }
        if node.kind == SyntaxKind::CallExpression
            && let [callee, arguments] = node.children.as_slice()
            && super::collections::collection_constructor_identity(unit, node, &unit.typed_bindings)
                .is_some()
        {
            visit(
                package,
                unit,
                callee,
                moved,
                false,
                resource_objects,
                loop_exits,
            )?;
            for argument in &arguments.children {
                visit(
                    package,
                    unit,
                    argument,
                    moved,
                    false,
                    resource_objects,
                    loop_exits,
                )?;
                let value = ungrouped_expression(argument.children.last().unwrap_or(argument));
                if value.kind == SyntaxKind::Name
                    && let Some(binding) =
                        binding_at(unit, node_text(&unit.source, value), value.span.start)
                    && noncopyable_binding(package, unit, binding)
                {
                    moved.insert(binding);
                }
            }
            return Ok(true);
        }
        if node.kind == SyntaxKind::Assignment
            && let Some(target) = node.assignment_target().map(ungrouped_expression)
            && target.kind == SyntaxKind::IndexExpression
            && let Some(receiver) = target.children.first()
            && let Some(ty) = infer_receiver_value_type(unit, receiver, &unit.typed_bindings)?
            && super::collection_uses_unique_storage(package, &ty)
            && let Some(value) = node.children.last().map(ungrouped_expression)
            && value.kind == SyntaxKind::Name
            && let Some(binding) =
                binding_at(unit, node_text(&unit.source, value), value.span.start)
            && resource_binding(package, unit, binding)
        {
            for child in &node.children {
                visit(
                    package,
                    unit,
                    child,
                    moved,
                    false,
                    resource_objects,
                    loop_exits,
                )?;
            }
            moved.insert(binding);
            return Ok(true);
        }
        if node.kind == SyntaxKind::CallExpression
            && let [callee, arguments] = node.children.as_slice()
            && let Some((_receiver, ty, operation)) =
                super::collections::collection_member_call(unit, callee, &unit.typed_bindings)?
            && matches!(
                (&ty, operation.as_str()),
                (ValueType::List(_), "append" | "set")
                    | (ValueType::Map(_, _) | ValueType::UnorderedMap(_, _), "set")
            )
            && (super::collection_uses_unique_storage(package, &ty)
                || operation == "append"
                    && matches!(&ty, ValueType::List(item)
                        if matches!(item.value_type_ref(), ValueType::InvocationScopedNative { .. })))
        {
            // Move checking runs before full collection-call validation.
            super::collections::validate_collection_argument_names(
                unit, &ty, &operation, arguments,
            )?;
            let transferred =
                super::collections::collection_mutator_value_argument(&operation, arguments)
                    .and_then(|argument| argument.children.last())
                    .map(ungrouped_expression)
                    .filter(|value| value.kind == SyntaxKind::Name)
                    .and_then(|value| {
                        binding_at(unit, node_text(&unit.source, value), value.span.start)
                    })
                    .filter(|binding| noncopyable_binding(package, unit, *binding));
            for child in &node.children {
                visit(
                    package,
                    unit,
                    child,
                    moved,
                    false,
                    resource_objects,
                    loop_exits,
                )?;
            }
            if let Some(binding) = transferred {
                moved.insert(binding);
            }
            return Ok(true);
        }
        if node.kind == SyntaxKind::CallExpression
            && let [callee, arguments] = node.children.as_slice()
            && let Some(contract) = function_contract_for_call(package, unit, callee)
        {
            let parameters = &contract.parameters;
            for (index, argument) in arguments.children.iter().enumerate() {
                let Some(parameter) = parameters
                    .get(index)
                    .or_else(|| parameters.last().filter(|parameter| parameter.variadic))
                else {
                    continue;
                };
                let Some(expected) = parameter.element_value_type() else {
                    continue;
                };
                let Some(value) = argument.children.last() else {
                    continue;
                };
                let expects_named_resource = match &expected {
                    ValueType::PlatformStreamHandle
                    | ValueType::PlatformResourceHandle
                    | ValueType::PlatformTemporaryPath => true,
                    ValueType::Object(name) => resolved_object_span(package, name)
                        .is_some_and(|span| resource_objects.contains(&span_key(span))),
                    ValueType::Function(_, _, effects)
                    | ValueType::AsyncFunction(_, _, _, effects) => {
                        effects.modes.written == InvocationMode::Consuming
                    }
                    _ => false,
                };
                if expects_named_resource
                    && matches!(
                        value.kind,
                        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression
                    )
                    && !value.children.first().is_some_and(|receiver| {
                        receiver.kind == SyntaxKind::Name
                            && node_text(&unit.source, receiver) == "this"
                    })
                {
                    return Err(failure(
                        &unit.source,
                        "T0101",
                        "resource transfer requires a named binding",
                        value.span,
                    ));
                }
            }
            let projected = super::bindings::projected_function_for_call(
                package,
                unit,
                callee,
                crate::syntax::call_is_unsafe(node),
            );
            let receiver_transferred = contract
                .owner
                .as_ref()
                .and_then(|_| typed_member_call(unit, callee))
                .filter(|(receiver, ty, member)| {
                    super::diagnostics::member_invocation_mode_at(
                        package, unit, receiver, ty, member,
                    ) == InvocationMode::Consuming
                })
                .map(|(receiver, _, _)| ungrouped_expression(receiver))
                .filter(|receiver| receiver.kind == SyntaxKind::Name)
                .and_then(|receiver| {
                    binding_at(unit, node_text(&unit.source, receiver), receiver.span.start)
                })
                .filter(|binding| {
                    let ty = &unit.typed_bindings[*binding].value_type;
                    let native_clone_conversion = matches!(ty, ValueType::MutableReference(item)
                        if matches!(item.value_type_ref(), ValueType::Object(identity)
                            if package.projection.item(&identity.namespace, &identity.name).is_some()
                                && value_type_is_cloneable(package, unit, item.value_type_ref())));
                    !native_clone_conversion && (noncopyable_binding(package, unit, *binding)
                        || matches!(ty, ValueType::Object(identity)
                            if package.projection.item(&identity.namespace, &identity.name).is_none()))
                });
            visit(
                package,
                unit,
                callee,
                moved,
                false,
                resource_objects,
                loop_exits,
            )?;
            moved.extend(receiver_transferred);
            let mut positional = 0;
            let mut named_seen = false;
            for argument in &arguments.children {
                visit(
                    package,
                    unit,
                    argument,
                    moved,
                    false,
                    resource_objects,
                    loop_exits,
                )?;
                let name = argument
                    .children
                    .first()
                    .filter(|child| argument.children.len() > 1 && child.kind == SyntaxKind::Name);
                let Ok((index, parameter)) = super::calls::resolve_call_parameter(
                    unit,
                    argument,
                    name,
                    contract,
                    &mut positional,
                    &mut named_seen,
                ) else {
                    continue;
                };
                if native_loan(unit, node.span, projected, index).is_some() {
                    continue;
                }
                let Some(expected) = parameter.element_value_type() else {
                    continue;
                };
                if matches!(
                    expected,
                    ValueType::Reference(_)
                        | ValueType::MutableReference(_)
                        | ValueType::SharedReference(_)
                ) {
                    continue;
                }
                if let Some(value) = argument.children.last().map(ungrouped_expression)
                    && value.kind == SyntaxKind::Name
                    && let Some(binding) =
                        binding_at(unit, node_text(&unit.source, value), value.span.start)
                    && (matches!(
                        expected,
                        ValueType::PlatformStreamHandle
                            | ValueType::PlatformResourceHandle
                            | ValueType::PlatformTemporaryPath
                            | ValueType::Object(_)
                            | ValueType::Function(_, _, _)
                            | ValueType::AsyncFunction(_, _, _, _)
                            | ValueType::InvocationScopedNative { .. }
                    ) || super::collection_uses_unique_storage(package, &expected)
                        || super::collection_uses_unique_storage(
                            package,
                            &unit.typed_bindings[binding].value_type,
                        ))
                    && noncopyable_binding(package, unit, binding)
                {
                    moved.insert(binding);
                }
            }
            return Ok(true);
        }
        Ok(false)
    }

    #[inline(never)]
    fn visit_binding(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        write_place: bool,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<bool, SemanticFailure> {
        if node.kind == SyntaxKind::Name && !write_place {
            let name = node_text(&unit.source, node);
            if let Some(binding) = binding_at(unit, name, node.span.start)
                && moved.contains(&binding)
            {
                return Err(moved_binding_failure(unit, binding, node.span, false));
            }
            return Ok(true);
        }
        if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment) {
            let transferred = node
                .children
                .last()
                .map(ungrouped_expression)
                .filter(|initializer| initializer.kind == SyntaxKind::Name)
                .and_then(|initializer| {
                    binding_at(
                        unit,
                        node_text(&unit.source, initializer),
                        initializer.span.start,
                    )
                })
                .filter(|binding| noncopyable_binding(package, unit, *binding));
            let assignment_target = node.assignment_target();
            for (index, child) in node.children.iter().enumerate() {
                if assignment_target
                    .is_some_and(|target| target.span == ungrouped_expression(child).span)
                    && ungrouped_expression(child).kind == SyntaxKind::Name
                {
                    // Write-through assignment uses the reference handle, not a new binding.
                    if node.kind != SyntaxKind::Assignment
                        || !matches!(
                            unit.inferred_value_type(child),
                            Some(ValueType::MutableReference(_))
                        )
                    {
                        continue;
                    }
                }
                visit(
                    package,
                    unit,
                    child,
                    moved,
                    index == 0
                        && ungrouped_expression(child).kind == SyntaxKind::StaticMemberExpression,
                    resource_objects,
                    loop_exits,
                )?;
            }
            if let Some(binding) = transferred {
                moved.insert(binding);
            }
            let assignment_target =
                assignment_target.filter(|child| child.kind == SyntaxKind::Name);
            let target_binding = assignment_target.and_then(|target| {
                let identity = unit
                    .flow_binding_ids
                    .get(&(target.span.file, target.span.start, target.span.end))
                    .copied();
                identity
                    .and_then(|span| unit.binding_index_at(span))
                    .or_else(|| unit.binding_index_at(node.span))
                    .or_else(|| {
                        binding_at(unit, node_text(&unit.source, target), target.span.start)
                    })
            });
            if let Some(binding) = target_binding {
                let identity = unit
                    .flow_binding_ids
                    .get(&(node.span.file, node.span.start, node.span.end))
                    .copied();
                let binding = identity
                    .and_then(|span| unit.binding_index_at(span))
                    .unwrap_or(binding);
                moved.remove(&binding);
            }
            return Ok(true);
        }
        Ok(false)
    }

    #[inline(never)]
    fn visit_try(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<bool, SemanticFailure> {
        if node.kind == SyntaxKind::TryStatement {
            let entry = moved.clone();
            let try_block = node
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::Block);
            let mut try_state = entry.clone();
            let mut completions = LoopMoveExits::default();
            if let Some(block) = try_block {
                visit(
                    package,
                    unit,
                    block,
                    &mut try_state,
                    false,
                    resource_objects,
                    &mut completions,
                )?;
            }
            let mut branches = Vec::new();
            if try_block.is_some_and(super::scope_validation::block_may_fall_through) {
                branches.push(try_state.clone());
            }
            for clause in node
                .children
                .iter()
                .filter(|child| child.kind == SyntaxKind::CatchClause)
            {
                if let Some(block) = clause
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::Block)
                {
                    let mut branch = try_state.clone();
                    visit(
                        package,
                        unit,
                        block,
                        &mut branch,
                        false,
                        resource_objects,
                        &mut completions,
                    )?;
                    if super::scope_validation::block_may_fall_through(block) {
                        branches.push(branch);
                    }
                }
            }
            if let Some(finally) = node
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::FinallyClause)
                .and_then(|clause| clause.children.first())
            {
                let mut finally_exits = LoopMoveExits::default();
                let mut transferred = BTreeMap::new();
                let mut apply_finally =
                    |state: &mut BTreeSet<usize>| -> Result<(), SemanticFailure> {
                        use std::collections::btree_map::Entry;
                        match transferred.entry(state.clone()) {
                            Entry::Occupied(entry) => state.clone_from(entry.get()),
                            Entry::Vacant(entry) => {
                                let mut outgoing = LoopMoveExits::default();
                                visit(
                                    package,
                                    unit,
                                    finally,
                                    state,
                                    false,
                                    resource_objects,
                                    &mut outgoing,
                                )?;
                                // An equal input has the same abrupt outcomes;
                                // merge the full outcome once (the join is a union).
                                finally_exits.merge(outgoing);
                                entry.insert(state.clone());
                            }
                        }
                        Ok(())
                    };
                let falls_through = super::scope_validation::block_may_fall_through(finally);
                for branch in &mut branches {
                    apply_finally(branch)?;
                }
                // Equal move sets share the finalizer transfer, but the
                // surviving states still resume their original continuations.
                for completion in [
                    &mut completions.breaks,
                    &mut completions.continues,
                    &mut completions.returns,
                    &mut completions.throws,
                ] {
                    if let Some(state) = completion {
                        apply_finally(state)?;
                        if !falls_through {
                            *completion = None;
                        }
                    }
                }
                completions.merge(finally_exits);
                if !falls_through {
                    branches.clear();
                }
            }
            loop_exits.merge(completions);
            moved.clear();
            moved.extend(branches.into_iter().flatten());
            return Ok(true);
        }
        Ok(false)
    }

    #[inline(never)]
    fn visit_match(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<bool, SemanticFailure> {
        if node.kind == SyntaxKind::MatchStatement {
            let Some(scrutinee) = node.children.first() else {
                return Ok(true);
            };
            let mut entry = moved.clone();
            visit(
                package,
                unit,
                scrutinee,
                &mut entry,
                false,
                resource_objects,
                loop_exits,
            )?;
            let explicit_move = scrutinee.kind == SyntaxKind::UnaryExpression
                && unary_operator_text(unit, scrutinee).as_deref() == Some("move");
            let explicit_borrow = scrutinee.kind == SyntaxKind::UnaryExpression
                && matches!(
                    unary_operator_text(unit, scrutinee).as_deref(),
                    Some("ref" | "mutable ref")
                );
            let operand = if explicit_move || explicit_borrow {
                scrutinee.children.last().unwrap_or(scrutinee)
            } else {
                scrutinee
            };
            let typed_borrow =
                infer_value_type(unit, operand, &unit.typed_bindings)?.is_some_and(|value_type| {
                    matches!(
                        value_type,
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_)
                    )
                });
            if !explicit_borrow
                && !typed_borrow
                && operand.kind == SyntaxKind::Name
                && let Some(binding) =
                    binding_at(unit, node_text(&unit.source, operand), operand.span.start)
                && (explicit_move || noncopyable_binding(package, unit, binding))
            {
                entry.insert(binding);
            }
            let mut branches = Vec::new();
            for case in node.children.iter().skip(1) {
                let mut branch = entry.clone();
                if let Some(body) = case
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::Block)
                {
                    visit(
                        package,
                        unit,
                        body,
                        &mut branch,
                        false,
                        resource_objects,
                        loop_exits,
                    )?;
                    if super::scope_validation::block_may_fall_through(body) {
                        branches.push(branch);
                    }
                }
            }
            moved.clear();
            moved.extend(branches.into_iter().flatten());
            return Ok(true);
        }
        Ok(false)
    }

    #[inline(never)]
    fn visit_switch(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<bool, SemanticFailure> {
        if node.kind == SyntaxKind::SwitchStatement {
            let mut entry = moved.clone();
            if let Some(selector) = node.switch_selector() {
                visit(
                    package,
                    unit,
                    selector,
                    &mut entry,
                    false,
                    resource_objects,
                    loop_exits,
                )?;
            }
            let mut branches = Vec::new();
            for case in node.switch_cases() {
                if let Some(header) = case
                    .children
                    .first()
                    .filter(|header| header.kind == SyntaxKind::ArgumentList)
                {
                    for expression in &header.children {
                        visit(
                            package,
                            unit,
                            expression,
                            &mut entry,
                            false,
                            resource_objects,
                            loop_exits,
                        )?;
                    }
                } else if let Some(header) = case
                    .children
                    .first()
                    .filter(|header| header.kind != SyntaxKind::MatchCatchAll)
                {
                    visit(
                        package,
                        unit,
                        header,
                        &mut entry,
                        false,
                        resource_objects,
                        loop_exits,
                    )?;
                }
                let mut branch = entry.clone();
                if let Some(body) = case.children.last() {
                    visit(
                        package,
                        unit,
                        body,
                        &mut branch,
                        false,
                        resource_objects,
                        loop_exits,
                    )?;
                    if super::scope_validation::block_may_fall_through(body) {
                        branches.push(branch);
                    }
                }
            }
            if !node.switch_has_default() {
                branches.push(entry);
            }
            moved.clear();
            moved.extend(branches.into_iter().flatten());
            return Ok(true);
        }
        Ok(false)
    }

    #[inline(never)]
    fn visit_select(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<bool, SemanticFailure> {
        if node.kind == SyntaxKind::SelectStatement {
            let mut entry = moved.clone();
            for case in &node.children {
                if let Some(header) = case.children.first() {
                    visit(
                        package,
                        unit,
                        header,
                        &mut entry,
                        false,
                        resource_objects,
                        loop_exits,
                    )?;
                }
            }
            let mut branches = Vec::with_capacity(node.children.len());
            for case in &node.children {
                let mut branch = entry.clone();
                if let Some(body) = case.children.last() {
                    visit(
                        package,
                        unit,
                        body,
                        &mut branch,
                        false,
                        resource_objects,
                        loop_exits,
                    )?;
                }
                branches.push(branch);
            }
            moved.clear();
            moved.extend(branches.into_iter().flatten());
            return Ok(true);
        }
        Ok(false)
    }

    #[inline(never)]
    fn visit_if(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<bool, SemanticFailure> {
        if node.kind == SyntaxKind::IfStatement {
            let mut entry = moved.clone();
            for child in &node.children {
                if !matches!(child.kind, SyntaxKind::Block | SyntaxKind::ElseClause) {
                    visit(
                        package,
                        unit,
                        child,
                        &mut entry,
                        false,
                        resource_objects,
                        loop_exits,
                    )?;
                }
            }
            let mut branches = Vec::new();
            let mut has_else = false;
            for child in &node.children {
                if matches!(child.kind, SyntaxKind::Block | SyntaxKind::ElseClause) {
                    has_else |= child.kind == SyntaxKind::ElseClause;
                    let mut branch = entry.clone();
                    visit(
                        package,
                        unit,
                        child,
                        &mut branch,
                        false,
                        resource_objects,
                        loop_exits,
                    )?;
                    if super::scope_validation::block_may_fall_through(child) {
                        branches.push(branch);
                    }
                }
            }
            if !has_else {
                branches.push(entry);
            }
            moved.clear();
            moved.extend(branches.into_iter().flatten());
            return Ok(true);
        }
        Ok(false)
    }

    #[inline(never)]
    #[expect(
        clippy::too_many_lines,
        reason = "loop move joins preserve all completion paths"
    )]
    fn visit_loop(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        moved: &mut BTreeSet<usize>,
        resource_objects: &BTreeSet<(u32, usize, usize)>,
        loop_exits: &mut LoopMoveExits,
    ) -> Result<bool, SemanticFailure> {
        if matches!(
            node.kind,
            SyntaxKind::WhileStatement | SyntaxKind::ForStatement
        ) {
            let mut entry = moved.clone();
            let body = node
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::Block);
            let collection = match node.children.as_slice() {
                [target, collection, _] if target.kind == SyntaxKind::ForTarget => Some(collection),
                _ => None,
            };
            let collection_type = collection
                .map(|value| infer_value_type(unit, value, &unit.typed_bindings))
                .transpose()?
                .flatten();
            let implicit_borrow = collection_type
                .as_ref()
                .is_some_and(|ty| super::collections::implicitly_borrows_iteration(package, ty));
            if let Some(collection) = collection.filter(|_| !implicit_borrow) {
                let cloneable = match collection_type {
                    Some(
                        ValueType::List(item)
                        | ValueType::Set(item)
                        | ValueType::UnorderedSet(item)
                        | ValueType::Tuple(item, _),
                    ) => super::objects::value_type_is_cloneable(
                        package,
                        unit,
                        item.value_type_ref(),
                    ),
                    Some(ValueType::Map(key, value) | ValueType::UnorderedMap(key, value)) => {
                        super::objects::value_type_is_cloneable(package, unit, key.value_type_ref())
                            && super::objects::value_type_is_cloneable(
                                package,
                                unit,
                                value.value_type_ref(),
                            )
                    }
                    _ => true,
                };
                if !cloneable {
                    return Err(failure(
                        &unit.source,
                        "T0135",
                        "value iteration requires Clone items; iterate through `ref` to borrow non-Clone or unconstrained items",
                        collection.span,
                    ));
                }
            }
            let loop_bindings = node
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::ForTarget)
                .into_iter()
                .flat_map(|target| {
                    target.children.iter().filter_map(|name| {
                        let span = unit
                            .flow_binding_ids
                            .get(&(name.span.file, name.span.start, name.span.end))
                            .copied()
                            .unwrap_or(name.span);
                        unit.binding_index_at(span)
                    })
                })
                .collect::<BTreeSet<_>>();
            for child in &node.children {
                if Some(child) != body {
                    visit(
                        package,
                        unit,
                        child,
                        &mut entry,
                        false,
                        resource_objects,
                        loop_exits,
                    )?;
                }
            }
            if let Some(collection) = collection.filter(|_| !implicit_borrow)
                && collection.kind == SyntaxKind::Name
                && let Some(binding) = binding_at(
                    unit,
                    node_text(&unit.source, collection),
                    collection.span.start,
                )
                && noncopyable_binding(package, unit, binding)
            {
                entry.insert(binding);
            }
            if let Some(body) = body {
                let mut after_iteration = entry.clone();
                let mut body_exits = LoopMoveExits::default();
                visit(
                    package,
                    unit,
                    body,
                    &mut after_iteration,
                    false,
                    resource_objects,
                    &mut body_exits,
                )?;
                let falls_through = super::scope_validation::block_may_fall_through(body);
                let has_back_edge = falls_through || body_exits.continues.is_some();
                let mut back_edge = body_exits.continues.take().unwrap_or_default();
                if falls_through {
                    back_edge.extend(after_iteration);
                }
                if has_back_edge {
                    let mut next_iteration = back_edge.clone();
                    for binding in loop_bindings {
                        next_iteration.remove(&binding);
                    }
                    if node.kind == SyntaxKind::WhileStatement {
                        for child in &node.children {
                            if child != body {
                                visit(
                                    package,
                                    unit,
                                    child,
                                    &mut next_iteration,
                                    false,
                                    resource_objects,
                                    &mut body_exits,
                                )?;
                            }
                        }
                    }
                    visit(
                        package,
                        unit,
                        body,
                        &mut next_iteration,
                        false,
                        resource_objects,
                        &mut body_exits,
                    )?;
                }
                entry.extend(back_edge);
                entry.extend(body_exits.breaks.take().into_iter().flatten());
                loop_exits.merge(body_exits);
            }
            *moved = entry;
            return Ok(true);
        }
        Ok(false)
    }

    super::field_moves::validate(package)?;
    let resource_objects = package
        .units
        .iter()
        .flat_map(|unit| unit.descriptors.iter())
        .filter(|object| object.resource_owning)
        .map(|object| span_key(object.span))
        .collect();
    let work = super::parallel::source_work(&package.units);
    super::parallel::try_for_each_unit(package.units.iter(), work, |unit| {
        visit(
            package,
            unit,
            &unit.tree.root,
            &mut BTreeSet::new(),
            false,
            &resource_objects,
            &mut LoopMoveExits::default(),
        )
    })
}

/// Authority of an earlier call operation borrowing this owned argument's place.
/// This includes enclosing calls: nested argument evaluation remains inside the
/// lifetime of the outer call's earlier argument loans.
pub(super) fn call_argument_borrow_authority(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    argument: &SyntaxNode,
) -> Option<ReferenceAuthority> {
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        call: &SyntaxNode,
        argument: &SyntaxNode,
        result: &mut Option<ReferenceAuthority>,
    ) {
        if node.kind == SyntaxKind::CallExpression
            && node.span.start <= argument.span.start
            && argument.span.end <= node.span.end
            && let Some(authority) =
                direct_call_argument_borrow_authority(package, unit, node, argument)
        {
            *result = Some(
                if result.is_some_and(|current| current == ReferenceAuthority::Exclusive)
                    || authority == ReferenceAuthority::Exclusive
                {
                    ReferenceAuthority::Exclusive
                } else {
                    ReferenceAuthority::ReadOnly
                },
            );
        }
        if node.kind == SyntaxKind::CallExpression && node.span == call.span {
            return;
        }
        for child in &node.children {
            if child.span.start <= argument.span.start && argument.span.end <= child.span.end {
                visit(package, unit, child, call, argument, result);
                break;
            }
        }
    }
    if call_argument_is_borrowed(package, unit, call, argument) {
        return None;
    }
    let mut result = None;
    visit(package, unit, &unit.tree.root, call, argument, &mut result);
    result
}

fn call_argument_is_borrowed(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    argument: &SyntaxNode,
) -> bool {
    let [callee, arguments] = call.children.as_slice() else {
        return false;
    };
    let contract = function_contract_for_call(package, unit, callee)
        .or_else(|| super::bindings::callback_contract(package, unit, callee));
    let projected =
        projected_function_for_call(package, unit, callee, crate::syntax::call_is_unsafe(call));
    let Some(index) = arguments
        .children
        .iter()
        .position(|actual| actual.children.last().unwrap_or(actual).span == argument.span)
    else {
        return false;
    };
    if let Some(contract) = contract {
        return contract
            .parameters
            .iter()
            .enumerate()
            .any(|(parameter_index, parameter)| {
                argument_for_parameter(unit, arguments, contract, parameter_index).is_some_and(
                    |actual| {
                        actual.span == argument.span
                            && (parameter.element_value_type().is_some_and(|ty| {
                                matches!(
                                    ty,
                                    ValueType::Reference(_) | ValueType::MutableReference(_)
                                )
                            }) || native_loan(unit, call.span, projected, parameter_index)
                                .is_some())
                    },
                )
            });
    }
    infer_value_type(unit, callee, &unit.typed_bindings)
        .ok()
        .flatten()
        .and_then(|callable| match callable {
            ValueType::Function(parameters, _, _)
            | ValueType::AsyncFunction(parameters, _, _, _) => Some(parameters),
            _ => None,
        })
        .as_ref()
        .and_then(|parameters| {
            parameters.get(index).or_else(|| {
                parameters
                    .last()
                    .filter(|parameter| parameter.is_variadic())
            })
        })
        .is_some_and(|parameter| {
            matches!(
                parameter.value_type_ref(),
                ValueType::Reference(_) | ValueType::MutableReference(_)
            )
        })
}

fn direct_call_argument_borrow_authority(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    argument: &SyntaxNode,
) -> Option<ReferenceAuthority> {
    let [callee, arguments] = call.children.as_slice() else {
        return None;
    };
    let contract = function_contract_for_call(package, unit, callee)
        .or_else(|| super::bindings::callback_contract(package, unit, callee));
    let callable = contract
        .is_none()
        .then(|| {
            infer_value_type(unit, callee, &unit.typed_bindings)
                .ok()
                .flatten()
        })
        .flatten();
    let callable_parameters = match &callable {
        Some(
            ValueType::Function(parameters, _, _) | ValueType::AsyncFunction(parameters, _, _, _),
        ) => Some(parameters),
        _ => None,
    };
    if contract.is_none() && callable_parameters.is_none() {
        return None;
    }
    let projected =
        projected_function_for_call(package, unit, callee, crate::syntax::call_is_unsafe(call));
    let authority = |ty: &ValueType| match ty {
        ValueType::Reference(_) => Some(ReferenceAuthority::ReadOnly),
        ValueType::MutableReference(_) => Some(ReferenceAuthority::Exclusive),
        _ => None,
    };
    let borrowed = |index: usize, value: &SyntaxNode| {
        if let Some(contract) = contract {
            contract
                .parameters
                .iter()
                .enumerate()
                .find_map(|(parameter_index, parameter)| {
                    argument_for_parameter(unit, arguments, contract, parameter_index)
                        .filter(|actual| actual.span == value.span)?;
                    parameter
                        .element_value_type()
                        .as_ref()
                        .and_then(authority)
                        .or_else(|| native_loan(unit, call.span, projected, parameter_index))
                })
        } else {
            callable_parameters
                .and_then(|parameters| {
                    parameters
                        .get(index)
                        .or_else(|| parameters.last().filter(|p| p.is_variadic()))
                })
                .and_then(|parameter| authority(parameter.value_type_ref()))
        }
    };
    let target_index = containing_call_argument_index(arguments, argument.span)?;
    let target = argument;
    if borrowed(target_index, target).is_some() {
        return None;
    }
    let (target_owner, target_path) = call_argument_owner_path(package, unit, target)?;
    arguments
        .children
        .iter()
        .enumerate()
        .take(target_index)
        .filter_map(|(index, actual)| {
            let place = actual.children.last().unwrap_or(actual);
            let authority = borrowed(index, place)?;
            owner_place_path(
                package,
                unit,
                place,
                target_owner,
                &unit.reference_provenance,
            )
            .filter(|path| owner_paths_overlap(&target_path, path))
            .map(|_| authority)
        })
        .chain(call_receiver_borrow_authority(
            package,
            unit,
            callee,
            target_owner,
            &target_path,
        ))
        .max_by_key(|authority| matches!(authority, ReferenceAuthority::Exclusive))
}

fn containing_call_argument_index(arguments: &SyntaxNode, value: Span) -> Option<usize> {
    arguments
        .children
        .iter()
        .position(|actual| actual.children.last().unwrap_or(actual).span == value)
        .or_else(|| {
            arguments
                .children
                .iter()
                .enumerate()
                .filter_map(|(index, actual)| {
                    let actual = actual.children.last().unwrap_or(actual);
                    (actual.span.start <= value.start && value.end <= actual.span.end)
                        .then_some((index, actual.span.end - actual.span.start))
                })
                .min_by_key(|(_, width)| *width)
                .map(|(index, _)| index)
        })
}

fn call_receiver_borrow_authority(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    callee: &SyntaxNode,
    owner: Span,
    target_path: &[ReferenceProjection],
) -> Option<ReferenceAuthority> {
    let (receiver, ty, member) = typed_member_call(unit, callee)?;
    let mode = super::diagnostics::member_invocation_mode_at(package, unit, receiver, &ty, &member);
    if mode == InvocationMode::Consuming {
        return None;
    }
    let path = owner_place_path(package, unit, receiver, owner, &unit.reference_provenance)?;
    if !owner_paths_overlap(target_path, &path)
        || package.reference_owner_uses_shared_storage(unit, owner)
    {
        return None;
    }
    Some(if mode == InvocationMode::Mutable {
        ReferenceAuthority::Exclusive
    } else {
        ReferenceAuthority::ReadOnly
    })
}

fn call_argument_owner_path(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    place: &SyntaxNode,
) -> Option<(Span, Vec<ReferenceProjection>)> {
    let place = ungrouped_expression(place);
    let place = if place.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, place).as_deref() == Some("move")
    {
        place.children.last().unwrap_or(place)
    } else {
        if matches!(
            place.kind,
            SyntaxKind::MemberExpression | SyntaxKind::IndexExpression
        ) {
            // Ordinary field/element reads produce independent owned snapshots.
            return None;
        }
        place
    };
    unit.typed_bindings.iter().find_map(|binding| {
        owner_place_path(
            package,
            unit,
            place,
            binding.span,
            &unit.reference_provenance,
        )
        .map(|path| (binding.span, path))
    })
}

fn validate_preserved_return_value(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    let value = ungrouped_expression(value);
    if let Some(binding) = binding_at(unit, value)
        && let value_type = unit
            .flow_binding_types
            .get(&binding.span)
            .unwrap_or(&binding.value_type)
        && !matches!(
            value_type,
            ValueType::Reference(_)
                | ValueType::MutableReference(_)
                | ValueType::SharedReference(_)
                | ValueType::InvocationScopedNative { .. }
        )
        && !value_type_is_cloneable(package, unit, value_type)
        && super::bindings::binding_return_requires_preservation(package, binding.span, value.span)
    {
        return Err(failure(
            &unit.source,
            "T0135",
            "return cannot preserve a non-Clone or unconstrained value for another read; transfer it only after its final observation",
            value.span,
        ));
    }
    Ok(())
}

pub(super) fn validate_return_preservation(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        mut returning: bool,
    ) -> Result<(), SemanticFailure> {
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            returning = false;
        }
        if node.kind == SyntaxKind::ReturnStatement {
            returning = true;
            if let Some(value) = node.children.first() {
                validate_preserved_return_value(package, unit, value)?;
            }
        }
        if returning
            && node.kind == SyntaxKind::CallExpression
            && let [callee, arguments] = node.children.as_slice()
            && let Some(contract) = super::calls::selected_callable_contract(
                package,
                unit,
                node,
                crate::syntax::call_is_unsafe(node),
            )
        {
            let projected = super::bindings::projected_function_for_call(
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
                    && let Some(value) = argument_for_parameter(unit, arguments, &contract, index)
                {
                    validate_preserved_return_value(package, unit, value)?;
                }
            }
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(arguments) = node.children.get(1)
        {
            for argument in &arguments.children {
                let value = argument.children.last().unwrap_or(argument);
                validate_call_argument_preservation(package, unit, node, value)?;
            }
        }
        for child in &node.children {
            visit(package, unit, child, returning)?;
        }
        Ok(())
    }
    for unit in &package.units {
        visit(package, unit, &unit.tree.root, false)?;
    }
    Ok(())
}

fn validate_call_argument_preservation(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    value: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    if let Some(authority) = call_argument_borrow_authority(package, unit, node, value) {
        if authority == ReferenceAuthority::Exclusive {
            return Err(failure(
                &unit.source,
                "T0149",
                "cannot access a value while an earlier call argument borrows it exclusively",
                value.span,
            ));
        }
        let moved = ungrouped_expression(value);
        if moved.kind == SyntaxKind::UnaryExpression
            && unary_operator_text(unit, moved).as_deref() == Some("move")
        {
            return Err(failure(
                &unit.source,
                "T0058",
                "cannot move a value while an earlier call argument borrows it",
                value.span,
            ));
        }
        if let Some(value_type) = infer_value_type(unit, value, &unit.typed_bindings)?
            && !value_type_is_cloneable(package, unit, &value_type)
        {
            return Err(failure(
                &unit.source,
                "T0135",
                "call cannot preserve a non-Clone or unconstrained value borrowed by an earlier argument",
                value.span,
            ));
        }
    }
    Ok(())
}

fn binding_at<'a>(unit: &'a SemanticUnit, node: &SyntaxNode) -> Option<&'a TypedBinding> {
    (node.kind == SyntaxKind::Name).then_some(())?;
    let identity = unit
        .flow_binding_ids
        .get(&(node.span.file, node.span.start, node.span.end))
        .copied();
    identity
        .and_then(|span| unit.binding_by_span(span))
        .or_else(|| {
            unit.bindings_named(node_text(&unit.source, node))
                .rev()
                .find(|binding| binding.is_visible_at(unit.source.id(), node.span.start))
        })
}

fn span_is_parameter(node: &SyntaxNode, span: Span) -> bool {
    if node.span.file != span.file || node.span.start > span.start || node.span.end < span.end {
        return false;
    }
    if node.kind == SyntaxKind::Parameter {
        return true;
    }
    if node.kind == SyntaxKind::Block {
        let index = node
            .children
            .partition_point(|child| child.span.end < span.end);
        return node
            .children
            .get(index)
            .is_some_and(|child| span_is_parameter(child, span));
    }
    node.children
        .iter()
        .any(|child| span_is_parameter(child, span))
}

type FunctionKey = (u32, usize, usize);

fn contract_key(contract: &FunctionContract) -> FunctionKey {
    (contract.span.file, contract.span.start, contract.span.end)
}

fn package_function_contract<'a>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    call: &SyntaxNode,
) -> Option<&'a FunctionContract> {
    let callee = call.children.first()?;
    let declaration = match callee.kind {
        SyntaxKind::Name => package
            .resolve_name_at(unit, callee.span.start, node_text(&unit.source, callee))
            .and_then(|symbol| symbol.declaration_span),
        _ => None,
    };
    if let Some(declaration) = declaration {
        return package.units.iter().find_map(|candidate| {
            candidate
                .functions
                .iter()
                .find(|contract| contract.span == declaration)
        });
    }
    if callee.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = callee.children.as_slice()
        && let Ok(Some(ValueType::Object(identity))) =
            infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
    {
        return object_method_contract(unit, &identity, node_text(&unit.source, member), false);
    }
    None
}

pub(crate) fn argument_for_parameter<'a>(
    unit: &SemanticUnit,
    arguments: &'a SyntaxNode,
    contract: &FunctionContract,
    parameter_index: usize,
) -> Option<&'a SyntaxNode> {
    let parameter = contract.parameters.get(parameter_index)?;
    argument_for_parameter_name(unit, arguments, &parameter.name, parameter_index)
}

pub(super) fn argument_for_parameter_name<'a>(
    unit: &SemanticUnit,
    arguments: &'a SyntaxNode,
    parameter_name: &str,
    parameter_index: usize,
) -> Option<&'a SyntaxNode> {
    if let Some(named) = arguments.children.iter().find(|argument| {
        argument.children.len() > 1
            && argument
                .children
                .first()
                .is_some_and(|name| node_text(&unit.source, name) == parameter_name)
    }) {
        return named.children.last();
    }
    arguments
        .children
        .iter()
        .filter(|argument| argument.children.len() <= 1)
        .nth(parameter_index)
        .and_then(|argument| argument.children.last().or(Some(argument)))
}

fn binding_source_initializer<'a>(
    unit: &'a SemanticUnit,
    binding: &TypedBinding,
) -> Option<&'a SyntaxNode> {
    fn find(node: &SyntaxNode, span: Span) -> Option<&SyntaxNode> {
        if node.kind == SyntaxKind::Binding
            && node.span.start <= span.start
            && node.span.end >= span.end
        {
            return node
                .children
                .last()
                .filter(|child| child.kind != SyntaxKind::TypeExpression);
        }
        node.children.iter().find_map(|child| find(child, span))
    }
    find(&unit.tree.root, binding.span)
}

fn symbolic_lender_parameter(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    contract: &FunctionContract,
    known: &BTreeMap<FunctionKey, usize>,
    visited_bindings: &mut BTreeSet<FunctionKey>,
) -> Option<usize> {
    match node.kind {
        SyntaxKind::GroupExpression
        | SyntaxKind::MemberExpression
        | SyntaxKind::IndexExpression => {
            return node.children.first().and_then(|child| {
                symbolic_lender_parameter(package, unit, child, contract, known, visited_bindings)
            });
        }
        SyntaxKind::UnaryExpression
            if matches!(
                unary_operator_text(unit, node).as_deref(),
                Some("ref" | "mutable ref")
            ) =>
        {
            return node.children.last().and_then(|child| {
                symbolic_lender_parameter(package, unit, child, contract, known, visited_bindings)
            });
        }
        SyntaxKind::CallExpression => {
            if let Some(specialization) = unit
                .projected_call_specializations
                .get(&span_key(node.span))
                && let Some(receiver_lifetime) = &specialization.projected_receiver_lifetime
                && let crate::rust_interop::projection::ProjectedType::InvocationScoped {
                    lifetimes,
                    ..
                } = &specialization.projected_result
                && lifetimes.iter().any(|lifetime| lifetime != "'static")
                && lifetimes
                    .iter()
                    .all(|lifetime| lifetime == "'static" || lifetime == receiver_lifetime)
                && let Some(receiver) = node
                    .children
                    .first()
                    .and_then(|callee| callee.children.first())
            {
                return symbolic_lender_parameter(
                    package,
                    unit,
                    receiver,
                    contract,
                    known,
                    visited_bindings,
                );
            }
            let callee = package_function_contract(package, unit, node)?;
            let lender = *known.get(&contract_key(callee))?;
            let argument = argument_for_parameter(unit, node.children.get(1)?, callee, lender)?;
            return symbolic_lender_parameter(
                package,
                unit,
                argument,
                contract,
                known,
                visited_bindings,
            );
        }
        SyntaxKind::Name => {}
        _ => return None,
    }
    symbolic_name_lender_parameter(package, unit, node, contract, known, visited_bindings)
}

fn symbolic_name_lender_parameter(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    contract: &FunctionContract,
    known: &BTreeMap<FunctionKey, usize>,
    visited_bindings: &mut BTreeSet<FunctionKey>,
) -> Option<usize> {
    if let Some(origins) =
        unit.flow_read_bindings
            .get(&(node.span.file, node.span.start, node.span.end))
    {
        let mut lender = None;
        for origin in origins {
            let parameter_lender = unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == *origin)
                .and_then(|binding| {
                    contract.parameters.iter().position(|parameter| {
                        parameter.name == binding.name
                            && parameter.span.start <= binding.span.start
                            && binding.span.end <= parameter.span.end
                    })
                });
            let reaching = if let Some(parameter_lender) = parameter_lender {
                Some(parameter_lender)
            } else {
                fn write_value(node: &SyntaxNode, origin: Span) -> Option<&SyntaxNode> {
                    if node.span == origin
                        && matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
                    {
                        return match node.kind {
                            SyntaxKind::Assignment => node.children.get(1),
                            SyntaxKind::Binding => node
                                .children
                                .last()
                                .filter(|child| child.kind != SyntaxKind::TypeExpression),
                            _ => None,
                        };
                    }
                    node.children
                        .iter()
                        .find_map(|child| write_value(child, origin))
                }
                write_value(&unit.tree.root, *origin).and_then(|value| {
                    symbolic_lender_parameter(
                        package,
                        unit,
                        value,
                        contract,
                        known,
                        visited_bindings,
                    )
                })
            };
            let reaching = reaching?;
            if lender.is_some_and(|existing| existing != reaching) {
                return None;
            }
            lender = Some(reaching);
        }
        if lender.is_some() {
            return lender;
        }
    }
    let binding = binding_at(unit, node)?;
    if let Some(index) = contract.parameters.iter().position(|parameter| {
        parameter.name == binding.name
            && parameter.value_type.as_ref().is_some_and(|ty| {
                matches!(
                    ty,
                    ValueType::Reference(_)
                        | ValueType::MutableReference(_)
                        | ValueType::SharedReference(_)
                ) || super::scoped_regions::field_has_native_loan(package, ty)
            })
    }) {
        return Some(index);
    }
    if !visited_bindings.insert((binding.span.file, binding.span.start, binding.span.end)) {
        return None;
    }
    binding_source_initializer(unit, binding).and_then(|initializer| {
        symbolic_lender_parameter(
            package,
            unit,
            initializer,
            contract,
            known,
            visited_bindings,
        )
    })
}

fn function_return_values<'a>(
    node: &'a SyntaxNode,
    function: Span,
    values: &mut Vec<&'a SyntaxNode>,
) {
    if node.span.file != function.file {
        return;
    }
    let inside = function.start <= node.span.start && node.span.end <= function.end;
    let enclosing = node.span.start <= function.start && function.end <= node.span.end;
    if (!inside && !enclosing)
        || (node.span != function
            && matches!(
                node.kind,
                SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
            )
            && !enclosing)
    {
        return;
    }
    if inside
        && node.kind == SyntaxKind::ReturnStatement
        && let Some(value) = node.children.first()
    {
        values.push(value);
    }
    for child in &node.children {
        function_return_values(child, function, values);
    }
}

fn infer_reference_return_lenders(package: &SemanticPackage) -> BTreeMap<FunctionKey, usize> {
    let mut known = BTreeMap::new();
    loop {
        let mut changed = false;
        for unit in &package.units {
            for contract in unit.local_functions() {
                let lends_result = contract.return_type.as_ref().is_some_and(|ty| {
                    matches!(ty, ValueType::Reference(_) | ValueType::MutableReference(_))
                        || (matches!(
                            ty,
                            ValueType::Object(_) | ValueType::InvocationScopedNative { .. }
                        ) && super::scoped_regions::field_has_native_loan(package, ty))
                });
                if !lends_result || known.contains_key(&contract_key(contract)) {
                    continue;
                }
                let mut returns = Vec::new();
                function_return_values(&unit.tree.root, contract.span, &mut returns);
                let lenders = returns
                    .iter()
                    .map(|value| {
                        symbolic_lender_parameter(
                            package,
                            unit,
                            value,
                            contract,
                            &known,
                            &mut BTreeSet::new(),
                        )
                    })
                    .collect::<Vec<_>>();
                let Some(Some(lender)) = lenders.first() else {
                    continue;
                };
                if lenders.iter().all(|candidate| *candidate == Some(*lender)) {
                    known.insert(contract_key(contract), *lender);
                    changed = true;
                }
            }
        }
        if !changed {
            return known;
        }
    }
}

fn owner_is_external_lender(unit: &SemanticUnit, position: usize, owner: Span) -> bool {
    unit.containing_function(Span::new(unit.source.id(), position, position))
        .is_some_and(|contract| owner.start < contract.span.start || owner.end > contract.span.end)
}

pub(super) fn expression_provenance(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    proven: &BTreeMap<(usize, usize), ReferenceProvenance>,
    return_lenders: &BTreeMap<FunctionKey, usize>,
) -> Option<ReferenceProvenance> {
    if node.kind == SyntaxKind::Name
        && let Some(origins) =
            unit.flow_read_bindings
                .get(&(node.span.file, node.span.start, node.span.end))
    {
        for origin in origins {
            if let Some(version) = unit
                .reference_assignment_provenance
                .iter()
                .find(|version| version.assignment == *origin)
            {
                let mut provenance = version.provenance.clone();
                provenance.external_lender |=
                    owner_is_external_lender(unit, node.span.start, provenance.owner);
                return Some(provenance);
            }
        }
    }
    if let Some(binding) = binding_at(unit, node)
        && let Some(mut provenance) = proven.get(&(binding.span.start, binding.span.end)).cloned()
    {
        provenance.external_lender |=
            owner_is_external_lender(unit, node.span.start, provenance.owner);
        return Some(provenance);
    }
    if node.kind == SyntaxKind::UnaryExpression
        && let Some(operator) = unary_operator_text(unit, node)
        && matches!(operator.as_str(), "ref" | "mutable ref" | "shared ref")
    {
        let mut provenance = node
            .children
            .last()
            .and_then(|operand| borrow_origin(package, unit, operand, proven, return_lenders))?;
        provenance.authority = if operator == "mutable ref" {
            ReferenceAuthority::Exclusive
        } else {
            ReferenceAuthority::ReadOnly
        };
        return Some(provenance);
    }
    if node.kind == SyntaxKind::GroupExpression {
        return node
            .children
            .first()
            .and_then(|child| expression_provenance(package, unit, child, proven, return_lenders));
    }
    if node.kind == SyntaxKind::CallExpression {
        let contract = package_function_contract(package, unit, node)?;
        let lender = *return_lenders.get(&contract_key(contract))?;
        let argument = argument_for_parameter(unit, node.children.get(1)?, contract, lender)?;
        let mut provenance = borrow_origin(package, unit, argument, proven, return_lenders)?;
        provenance.path.push(ReferenceProjection::CallResult);
        return Some(provenance);
    }
    None
}

fn borrow_origin(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    proven: &BTreeMap<(usize, usize), ReferenceProvenance>,
    return_lenders: &BTreeMap<FunctionKey, usize>,
) -> Option<ReferenceProvenance> {
    if let Some(mut existing) = expression_provenance(package, unit, node, proven, return_lenders) {
        if let Some(binding) = binding_at(unit, node)
            && matches!(
                binding.value_type,
                ValueType::Reference(_)
                    | ValueType::MutableReference(_)
                    | ValueType::SharedReference(_)
            )
        {
            existing.parent_observer = Some(binding.span);
        }
        return Some(existing);
    }
    if let Some(binding) = binding_at(unit, node) {
        return Some(ReferenceProvenance {
            owner: binding.span,
            authority: if matches!(binding.value_type, ValueType::MutableReference(_)) {
                ReferenceAuthority::Exclusive
            } else {
                ReferenceAuthority::ReadOnly
            },
            external_lender: owner_is_external_lender(unit, node.span.start, binding.span),
            lender_parameter: (matches!(
                binding.value_type,
                ValueType::Reference(_)
                    | ValueType::MutableReference(_)
                    | ValueType::SharedReference(_)
            ) && span_is_parameter(&unit.tree.root, binding.span))
            .then_some(binding.span),
            parent_observer: None,
            path: Vec::new(),
            lifetime_end: None,
        });
    }
    match node.kind {
        SyntaxKind::MemberExpression => {
            let [receiver, member] = node.children.as_slice() else {
                return None;
            };
            let mut provenance = borrow_origin(package, unit, receiver, proven, return_lenders)?;
            provenance.path.push(ReferenceProjection::Field(
                node_text(&unit.source, member).to_owned(),
            ));
            Some(provenance)
        }
        SyntaxKind::IndexExpression => {
            let receiver = node.children.first()?;
            if !matches!(
                infer_receiver_value_type(unit, receiver, &unit.typed_bindings),
                Ok(Some(
                    ValueType::List(_)
                        | ValueType::Tuple(_, _)
                        | ValueType::Map(_, _)
                        | ValueType::UnorderedMap(_, _)
                ))
            ) {
                return None;
            }
            let mut provenance = borrow_origin(package, unit, receiver, proven, return_lenders)?;
            provenance.path.push(ReferenceProjection::Element);
            Some(provenance)
        }
        SyntaxKind::GroupExpression => node
            .children
            .first()
            .and_then(|child| borrow_origin(package, unit, child, proven, return_lenders)),
        _ => None,
    }
}

pub(super) fn observation_needs_guard(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
) -> bool {
    let mut root = ungrouped_expression(value);
    while matches!(
        root.kind,
        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression
    ) && let Some(receiver) = root.children.first()
    {
        root = ungrouped_expression(receiver);
    }
    if root.kind == SyntaxKind::StaticMemberExpression {
        return true;
    }
    if root.kind == SyntaxKind::Name {
        let name = node_text(&unit.source, root);
        if unit.functions_containing(root.span).any(|function| {
            function.is_anonymous
                && function.is_async
                && function.written_invocation_mode == InvocationMode::Mutable
                && function.captures.iter().any(|capture| capture == name)
        }) {
            return true;
        }
        if name == "this"
            && unit
                .functions_containing(root.span)
                .filter(|function| function.owner.is_some())
                .min_by_key(|function| function.span.end - function.span.start)
                .is_some_and(|function| {
                    function.is_async
                        && !function.is_static
                        && function.written_invocation_mode != InvocationMode::Consuming
                })
        {
            return true;
        }
    }
    matches!(
        infer_value_type(unit, value, &unit.typed_bindings),
        Ok(Some(ValueType::SharedReference(_)))
    ) || borrow_origin(
        package,
        unit,
        value,
        &unit.reference_provenance,
        &unit.reference_return_lenders,
    )
    .is_some_and(|origin| package.reference_owner_uses_shared_storage(unit, origin.owner))
}

pub(super) fn is_computed_value(value: &SyntaxNode) -> bool {
    !matches!(
        ungrouped_expression(value).kind,
        SyntaxKind::Name
            | SyntaxKind::MemberExpression
            | SyntaxKind::StaticMemberExpression
            | SyntaxKind::IndexExpression
    )
}

pub(super) fn validate_implicit_reference_argument(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    observes: impl FnOnce() -> bool,
) -> Result<Option<Span>, SemanticFailure> {
    validate_async_field_borrow(package, unit, value)?;
    if let Some(ValueType::Object(identity)) = infer_value_type(unit, value, &unit.typed_bindings)?
        && package
            .projection
            .item(&identity.namespace, &identity.name)
            .is_none()
    {
        validate_async_receiver_field_borrow(unit, value)?;
    }
    if borrow_origin(
        package,
        unit,
        value,
        &unit.reference_provenance,
        &unit.reference_return_lenders,
    )
    .is_some()
    {
        return Ok(None);
    }
    // A computed value can be its own lender for a read. Never turn a
    // rejected place (in particular an unsupported index) into a snapshot.
    if is_computed_value(value) && observes() {
        return Ok(Some(ungrouped_expression(value).span));
    }
    Err(stable_owner_required(unit, value.span))
}

pub(super) fn stable_owner_required(unit: &SemanticUnit, span: Span) -> SemanticFailure {
    failure(
        &unit.source,
        "T0064",
        "this borrow requires a stable owner; bind the value before borrowing it",
        span,
    )
}

pub(super) fn validate_reference_expression_sites(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    fn visit(unit: &SemanticUnit, node: &SyntaxNode) -> Result<(), SemanticFailure> {
        if node.kind == SyntaxKind::ReturnStatement
            && let Some(value) = node.children.first()
        {
            let mut expression = value;
            while expression.kind == SyntaxKind::GroupExpression {
                let Some(inner) = expression.children.first() else {
                    break;
                };
                expression = inner;
            }
            if expression.kind == SyntaxKind::UnaryExpression
                && matches!(
                    unary_operator_text(unit, expression).as_deref(),
                    Some("ref" | "mutable ref")
                )
            {
                return Err(SemanticFailure {
                    source: unit.source.clone(),
                    diagnostics: vec![
                        Diagnostic::error(
                            "T0146",
                            "explicit `ref` is not allowed in a return expression",
                            value.span,
                        )
                        .with_help(
                            "borrowing is determined by the function declaration; remove `ref`",
                        ),
                    ],
                });
            }
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(arguments) = node.children.get(1)
        {
            for argument in &arguments.children {
                let mut value = argument.children.last().unwrap_or(argument);
                while value.kind == SyntaxKind::GroupExpression {
                    let Some(inner) = value.children.first() else {
                        break;
                    };
                    value = inner;
                }
                if value.kind == SyntaxKind::UnaryExpression
                    && matches!(
                        unary_operator_text(unit, value).as_deref(),
                        Some("ref" | "mutable ref")
                    )
                {
                    return Err(SemanticFailure {
                        source: unit.source.clone(),
                        diagnostics: vec![Diagnostic::error(
                            "T0146",
                            "explicit reference construction is not allowed at a call argument",
                            argument.span,
                        )
                        .with_help(
                            "borrowing is determined by the selected function declaration; remove the reference operator",
                        )],
                    });
                }
            }
        }
        for child in &node.children {
            visit(unit, child)?;
        }
        Ok(())
    }
    for unit in &package.units {
        visit(unit, &unit.tree.root)?;
    }
    Ok(())
}

fn validate_generic_reference_return_type(
    unit: &SemanticUnit,
    contract: Option<&FunctionContract>,
    value: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    if let Some(expected @ ValueType::TypeParameter(_)) =
        contract.and_then(|contract| contract.return_type.as_ref())
        && let Some(ValueType::Reference(inner) | ValueType::MutableReference(inner)) =
            infer_value_type(unit, value, &unit.typed_bindings)?
        && inner.value_type_ref() == expected
    {
        return Err(SemanticFailure {
            source: unit.source.clone(),
            diagnostics: vec![Diagnostic::error(
                "T0015",
                format!("the declared return type `{expected}` is owned, but the returned value is `ref {expected}`"),
                value.span,
            ).with_help(format!(
                "declare the return type as `ref {expected}` to return a borrow, or explicitly create an owned copy before returning"
            ))],
        });
    }
    Ok(())
}

fn value_type_contains_borrowed_callable(value_type: &ValueType) -> bool {
    match value_type {
        ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects) => {
            effects.borrowed_environment
        }
        ValueType::Optional(inner) => value_type_contains_borrowed_callable(inner),
        ValueType::Iterator(inner)
        | ValueType::IterationStep(inner)
        | ValueType::AsyncIterationStep(inner)
        | ValueType::ChannelPair(inner)
        | ValueType::ChannelSender(inner)
        | ValueType::ChannelReceiver(inner)
        | ValueType::ChannelSendOutcome(inner)
        | ValueType::ChannelReceiveOutcome(inner)
        | ValueType::DocumentDecodeOutcome(inner)
        | ValueType::List(inner)
        | ValueType::Set(inner)
        | ValueType::UnorderedSet(inner)
        | ValueType::Tuple(inner, _)
        | ValueType::Task(inner, _)
        | ValueType::ScopedTask(inner, _)
        | ValueType::TaskOutcome(inner)
        | ValueType::TaskGroup(inner)
        | ValueType::Reference(inner)
        | ValueType::MutableReference(inner)
        | ValueType::SharedReference(inner) => {
            value_type_contains_borrowed_callable(inner.value_type_ref())
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            value_type_contains_borrowed_callable(key.value_type_ref())
                || value_type_contains_borrowed_callable(value.value_type_ref())
        }
        ValueType::Union(arms) => arms.iter().any(value_type_contains_borrowed_callable),
        _ => false,
    }
}

fn reject_borrowed_callable_escape(
    unit: &SemanticUnit,
    value: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    if !infer_value_type(unit, value, &unit.typed_bindings)?
        .as_ref()
        .is_some_and(value_type_contains_borrowed_callable)
    {
        return Ok(());
    }
    Err(SemanticFailure {
        source: unit.source.clone(),
        diagnostics: vec![Diagnostic::error(
            "T0151",
            "a callable that captures borrowed references cannot escape its lexical scope",
            value.span,
        ).with_help(
            "invoke the callable before the borrowed owner leaves scope, or pass an explicit reference parameter",
        )],
    })
}
fn validate_borrowed_callable_storage(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    let (target, value) = match node.kind {
        SyntaxKind::Binding | SyntaxKind::Assignment => {
            (node.children.first(), node.children.last())
        }
        _ => return Ok(()),
    };
    let Some(value) = value else {
        return Ok(());
    };
    if !infer_value_type(unit, value, &unit.typed_bindings)?
        .as_ref()
        .is_some_and(value_type_contains_borrowed_callable)
    {
        return Ok(());
    }
    let escapes = match node.kind {
        SyntaxKind::Binding => unit.containing_function(node.span).is_none(),
        SyntaxKind::Assignment => {
            let Some(target) = target else {
                return Ok(());
            };
            match target.kind {
                SyntaxKind::Name => {
                    unit.containing_function(node.span).is_none()
                        || !package
                            .resolve_name_at(
                                unit,
                                target.span.start,
                                node_text(&unit.source, target),
                            )
                            .and_then(|symbol| symbol.declaration_span)
                            .is_some_and(|declaration| {
                                unit.typed_bindings
                                    .iter()
                                    .any(|binding| binding.span == declaration)
                            })
                }
                _ => true,
            }
        }
        _ => false,
    };
    if escapes {
        reject_borrowed_callable_escape(unit, value)?;
    }
    Ok(())
}

fn reference_is_captured_closure_lender(
    contract: Option<&FunctionContract>,
    provenance: Option<&ReferenceProvenance>,
) -> bool {
    contract.is_some_and(|contract| {
        contract.is_anonymous
            && provenance.is_some_and(|provenance| {
                provenance.external_lender
                    && !provenance.lender_parameter.is_some_and(|lender| {
                        contract.parameters.iter().any(|parameter| {
                            parameter.span.file == lender.file
                                && parameter.span.start <= lender.start
                                && lender.end <= parameter.span.end
                        })
                    })
            })
    })
}

fn validate_reference_return(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    proven: &BTreeMap<(usize, usize), ReferenceProvenance>,
    return_lenders: &BTreeMap<FunctionKey, usize>,
    versions: &[ReferenceAssignmentProvenance],
) -> Result<(), SemanticFailure> {
    if node.kind != SyntaxKind::ReturnStatement {
        return Ok(());
    }
    let Some(value) = node.children.first() else {
        return Ok(());
    };
    let contract = unit.containing_function(value.span);
    reject_borrowed_callable_escape(unit, value)?;
    validate_generic_reference_return_type(unit, contract, value)?;
    if contract.is_some_and(|contract| {
        matches!(contract.return_type, Some(ValueType::MutableReference(_)))
    }) && !super::reference_validation::mutable_reference_creation_is_valid(package, unit, value)
    {
        return Err(failure(
            &unit.source,
            "T0148",
            "a mutable reference result requires an exclusive lender, not a read-only or shared reference",
            value.span,
        ));
    }
    let reference_return = contract.is_some_and(|contract| {
        matches!(
            contract.return_type,
            Some(ValueType::Reference(_) | ValueType::MutableReference(_))
        )
    });
    if !reference_return
        && !matches!(
            infer_value_type(unit, value, &unit.typed_bindings)?,
            Some(ValueType::Reference(_) | ValueType::MutableReference(_))
        )
    {
        return Ok(());
    }
    if let Some(expected @ ValueType::Scalar(_)) =
        contract.and_then(|contract| contract.return_type.as_ref())
        && let Some(
            ValueType::Reference(inner)
            | ValueType::MutableReference(inner)
            | ValueType::SharedReference(inner),
        ) = infer_value_type(unit, value, &unit.typed_bindings)?
        && matches!(inner.value_type_ref(), ValueType::Scalar(_))
        && value_types_compatible(&unit.descriptors, expected, inner.value_type_ref())
    {
        return Ok(());
    }
    let expected_lender = contract
        .and_then(|contract| {
            return_lenders
                .get(&contract_key(contract))
                .and_then(|index| contract.parameters.get(*index))
        })
        .and_then(|parameter| {
            unit.typed_bindings.iter().find(|binding| {
                binding.name == parameter.name
                    && binding.span.start >= parameter.span.start
                    && binding.span.end <= parameter.span.end
            })
        })
        .map(|binding| binding.span);
    let mut provenances =
        reaching_reference_provenances(package, unit, value, proven, versions, return_lenders);
    if provenances.is_empty()
        && reference_return
        && let Some(provenance) = borrow_origin(package, unit, value, proven, return_lenders)
    {
        provenances.push(provenance);
    }
    let provenance = provenances.first();
    let requires_exclusive = contract.is_some_and(|contract| {
        matches!(contract.return_type, Some(ValueType::MutableReference(_)))
    });
    let parameter_lender = expected_lender.is_some()
        && !provenances.is_empty()
        && provenances.iter().all(|provenance| {
            provenance.lender_parameter == expected_lender
                && (!requires_exclusive || provenance.authority == ReferenceAuthority::Exclusive)
        });
    if parameter_lender {
        return Ok(());
    }
    reference_return_lender_failure(
        unit,
        value.span,
        reference_is_captured_closure_lender(contract, provenance),
    )
}

fn reference_return_lender_failure(
    unit: &SemanticUnit,
    span: Span,
    captured_environment: bool,
) -> Result<(), SemanticFailure> {
    if captured_environment {
        return Err(SemanticFailure {
            source: unit.source.clone(),
            diagnostics: vec![
                Diagnostic::error(
                    "T0145",
                    "returning a reference borrowed from a callable's captured environment is not supported",
                    span,
                )
                .with_help(
                    "pass the owner as an explicit reference parameter, or return an owned value",
                ),
            ],
        });
    }
    Err(failure(
        &unit.source,
        "T0068",
        "returned reference is not proven to originate from one declared reference-parameter lender",
        span,
    ))
}

pub(super) fn reaching_reference_provenances(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    proven: &BTreeMap<(usize, usize), ReferenceProvenance>,
    versions: &[ReferenceAssignmentProvenance],
    return_lenders: &BTreeMap<FunctionKey, usize>,
) -> Vec<ReferenceProvenance> {
    let value = ungrouped_expression(value);
    let origins = unit
        .flow_read_bindings
        .get(&(value.span.file, value.span.start, value.span.end));
    if let Some(origins) = origins {
        let mut reaching = Vec::new();
        for origin in origins {
            let mut found_version = false;
            for version in versions
                .iter()
                .filter(|version| version.assignment == *origin)
            {
                found_version = true;
                if !reaching.contains(&version.provenance) {
                    reaching.push(version.provenance.clone());
                }
            }
            if !found_version
                && let Some(provenance) = proven.get(&(origin.start, origin.end))
                && !reaching.contains(provenance)
            {
                reaching.push(provenance.clone());
            }
        }
        if !reaching.is_empty() {
            for provenance in &mut reaching {
                provenance.external_lender |=
                    owner_is_external_lender(unit, value.span.start, provenance.owner);
            }
            return reaching;
        }
    }
    expression_provenance(package, unit, value, proven, return_lenders)
        .into_iter()
        .collect()
}

fn record_reference_assignment(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    proven: &mut BTreeMap<(usize, usize), ReferenceProvenance>,
    return_lenders: &BTreeMap<FunctionKey, usize>,
    versions: &mut Vec<ReferenceAssignmentProvenance>,
) -> Result<(), SemanticFailure> {
    if node.kind == SyntaxKind::Assignment
        && let [target, initializer] = node.children.as_slice()
        && target.kind == SyntaxKind::Name
        && let Some(binding) = binding_at(unit, target)
        && matches!(
            binding.value_type,
            ValueType::Reference(_)
                | ValueType::MutableReference(_)
                | ValueType::SharedReference(_)
        )
    {
        let mut provenances = reaching_reference_provenances(
            package,
            unit,
            initializer,
            proven,
            versions,
            return_lenders,
        );
        if !provenances.is_empty() {
            let key = (binding.span.start, binding.span.end);
            for provenance in &mut provenances {
                if let Some(source) = binding_at(unit, initializer)
                    && source.span != binding.span
                    && proven.contains_key(&(source.span.start, source.span.end))
                {
                    provenance.parent_observer = Some(source.span);
                }
                if let Some(initial) = proven.get(&key)
                    && package.reference_owner_uses_shared_storage(unit, initial.owner)
                        != package.reference_owner_uses_shared_storage(unit, provenance.owner)
                {
                    return Err(failure(
                        &unit.source,
                        "T0142",
                        "an ordinary observer cannot be reassigned between plain and shared-backed storage; use a separate observer binding",
                        initializer.span,
                    ));
                }
                versions.push(ReferenceAssignmentProvenance {
                    assignment: node.span,
                    provenance: provenance.clone(),
                });
            }
            proven.entry(key).or_insert_with(|| provenances.remove(0));
        }
    }
    Ok(())
}

fn record_unary_reference_provenance(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    proven: &mut BTreeMap<(usize, usize), ReferenceProvenance>,
    return_lenders: &BTreeMap<FunctionKey, usize>,
) -> Result<(), SemanticFailure> {
    if node.kind == SyntaxKind::UnaryExpression
        && let Some(operand) = node.children.last()
        && let Some(operator) = unary_operator_text(unit, node)
        && matches!(operator.as_str(), "ref" | "mutable ref" | "shared ref")
    {
        validate_async_field_borrow(package, unit, operand)?;
        if let Some(ValueType::Object(identity)) =
            infer_value_type(unit, operand, &unit.typed_bindings)?
            && package
                .projection
                .item(&identity.namespace, &identity.name)
                .is_none()
        {
            validate_async_receiver_field_borrow(unit, operand)?;
        }
        let mut provenance = if let Some(provenance) =
            borrow_origin(package, unit, operand, proven, return_lenders)
        {
            provenance
        } else if operator == "shared ref"
            && ungrouped_expression(operand).kind == SyntaxKind::CallExpression
            && infer_value_type(unit, operand, &unit.typed_bindings)?.is_some_and(|ty| {
                !matches!(
                    ty,
                    ValueType::Reference(_)
                        | ValueType::MutableReference(_)
                        | ValueType::SharedReference(_)
                )
            })
        {
            ReferenceProvenance {
                owner: operand.span,
                authority: ReferenceAuthority::ReadOnly,
                external_lender: false,
                lender_parameter: None,
                parent_observer: None,
                path: Vec::new(),
                lifetime_end: None,
            }
        } else {
            return Err(failure(
                &unit.source,
                "T0064",
                format!(
                    "`{operator}` requires a supported owner-proven name, field, or collection element"
                ),
                operand.span,
            ));
        };
        provenance.authority = if operator == "mutable ref" {
            ReferenceAuthority::Exclusive
        } else {
            ReferenceAuthority::ReadOnly
        };
        proven.insert((node.span.start, node.span.end), provenance);
    }
    Ok(())
}

fn record_reference_provenance(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    proven: &mut BTreeMap<(usize, usize), ReferenceProvenance>,
    return_lenders: &BTreeMap<FunctionKey, usize>,
    versions: &mut Vec<ReferenceAssignmentProvenance>,
) -> Result<(), SemanticFailure> {
    record_unary_reference_provenance(package, unit, node, proven, return_lenders)?;
    if node.kind == SyntaxKind::Binding
        && let Some(binding) = unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == node.span)
        && matches!(
            binding.value_type,
            ValueType::Reference(_)
                | ValueType::MutableReference(_)
                | ValueType::SharedReference(_)
        )
        && let Some(initializer) = node
            .children
            .last()
            .filter(|child| child.kind != SyntaxKind::TypeExpression)
    {
        let mut provenances = reaching_reference_provenances(
            package,
            unit,
            initializer,
            proven,
            versions,
            return_lenders,
        );
        if provenances.is_empty()
            && initializer.kind == SyntaxKind::UnaryExpression
            && matches!(
                unary_operator_text(unit, initializer).as_deref(),
                Some("ref" | "mutable ref" | "shared ref")
            )
            && let Some(operand) = initializer.children.last()
            && let Some(provenance) = borrow_origin(package, unit, operand, proven, return_lenders)
        {
            provenances.push(provenance);
        }
        if let Some(mut provenance) = provenances.first().cloned() {
            if let Some(source) = binding_at(unit, initializer)
                && proven.contains_key(&(source.span.start, source.span.end))
            {
                provenance.parent_observer = Some(source.span);
                provenances[0].parent_observer = Some(source.span);
            }
            for provenance in &provenances {
                versions.push(ReferenceAssignmentProvenance {
                    assignment: binding.span,
                    provenance: provenance.clone(),
                });
            }
            proven.insert((binding.span.start, binding.span.end), provenance);
        }
    }
    record_reference_assignment(package, unit, node, proven, return_lenders, versions)?;
    validate_parameter_reference_storage(package, unit, node, proven, return_lenders)?;
    validate_borrowed_callable_storage(package, unit, node)?;
    validate_reference_return(package, unit, node, proven, return_lenders, versions)?;
    if node.kind == SyntaxKind::ForStatement
        && let [target, collection, _] = node.children.as_slice()
        && target.kind == SyntaxKind::ForTarget
    {
        let implicit = infer_value_type(unit, collection, &unit.typed_bindings)?
            .is_some_and(|ty| super::collections::implicitly_borrows_iteration(package, &ty));
        let provenance = if implicit {
            borrow_origin(package, unit, collection, proven, return_lenders).map(
                |mut provenance| {
                    provenance.authority = ReferenceAuthority::ReadOnly;
                    provenance
                },
            )
        } else if collection.kind == SyntaxKind::UnaryExpression
            && matches!(
                unary_operator_text(unit, collection).as_deref(),
                Some("ref" | "mutable ref")
            )
        {
            expression_provenance(package, unit, collection, proven, return_lenders)
        } else {
            None
        };
        if let Some(mut provenance) = provenance {
            provenance.path.push(ReferenceProjection::Element);
            for name in &target.children {
                if unit
                    .binding_by_span(name.span)
                    .is_some_and(|binding| matches!(binding.value_type, ValueType::Reference(_)))
                {
                    proven.insert((name.span.start, name.span.end), provenance.clone());
                }
            }
        }
    }
    for child in &node.children {
        record_reference_provenance(package, unit, child, proven, return_lenders, versions)?;
    }
    Ok(())
}
fn record_implicit_reference_owners(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    proven: &BTreeMap<(usize, usize), ReferenceProvenance>,
    return_lenders: &BTreeMap<FunctionKey, usize>,
    owners: &mut BTreeSet<(usize, usize)>,
) {
    if node.kind == SyntaxKind::CallExpression
        && !node.children.first().is_some_and(|callee| {
            super::namespaces::function_contract_for_call_with_safety(
                package,
                unit,
                callee,
                crate::syntax::call_is_unsafe(node),
            )
            .is_some_and(|contract| contract.projected_provided)
        })
        && let [_, arguments] = node.children.as_slice()
        && let Some(contract) = super::calls::selected_callable_contract(
            package,
            unit,
            node,
            crate::syntax::call_is_unsafe(node),
        )
        && !contract.projected_provided
    {
        let mut named_seen = false;
        let mut positional = 0usize;
        for argument in &arguments.children {
            let named = argument
                .children
                .first()
                .filter(|child| child.kind == SyntaxKind::Name && argument.children.len() > 1);
            // The ordinary call validator reports invalid argument layouts.
            let parameter = resolve_call_parameter(
                unit,
                argument,
                named,
                &contract,
                &mut positional,
                &mut named_seen,
            )
            .ok();
            if parameter.is_some_and(|(_, parameter)| {
                matches!(
                    parameter.value_type,
                    Some(ValueType::Reference(_) | ValueType::MutableReference(_))
                )
            }) {
                let value = argument.children.last().unwrap_or(argument);
                if let Some(origin) = borrow_origin(package, unit, value, proven, return_lenders) {
                    owners.insert((origin.owner.start, origin.owner.end));
                }
            }
        }
    } else if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
        && function_contract_for_call_with_safety(
            package,
            unit,
            callee,
            crate::syntax::call_is_unsafe(node),
        )
        .is_none()
        && let Ok(Some(
            ValueType::Function(parameters, _, _) | ValueType::AsyncFunction(parameters, _, _, _),
        )) = infer_value_type(unit, callee, &unit.typed_bindings)
    {
        for (index, argument) in arguments.children.iter().enumerate() {
            let parameter = parameters.get(index).or_else(|| {
                parameters
                    .last()
                    .filter(|parameter| parameter.is_variadic())
            });
            let value = argument.children.last().unwrap_or(argument);
            if parameter.is_some_and(|parameter| {
                matches!(
                    parameter.value_type_ref(),
                    ValueType::Reference(_) | ValueType::MutableReference(_)
                )
            }) && let Some(origin) = borrow_origin(package, unit, value, proven, return_lenders)
            {
                owners.insert((origin.owner.start, origin.owner.end));
            }
        }
    }
    for child in &node.children {
        record_implicit_reference_owners(package, unit, child, proven, return_lenders, owners);
    }
}

fn parameter_region(node: &SyntaxNode, owner: Span) -> Option<Span> {
    if node.span.file != owner.file || node.span.start > owner.start || node.span.end < owner.end {
        return None;
    }
    node.children
        .iter()
        .find_map(|child| parameter_region(child, owner))
        .or_else(|| {
            matches!(
                node.kind,
                SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
            )
            .then_some(node.span)
        })
}

fn validate_parameter_reference_storage(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    proven: &BTreeMap<(usize, usize), ReferenceProvenance>,
    return_lenders: &BTreeMap<FunctionKey, usize>,
) -> Result<(), SemanticFailure> {
    if node.kind != SyntaxKind::Assignment {
        return Ok(());
    }
    let [target, value] = node.children.as_slice() else {
        return Ok(());
    };
    // Assigning an owned snapshot of a borrowed input is not a loan escape.
    // Use declared storage for names: flow narrowing may currently see only none.
    let inferred;
    let target_type = if let Some(binding) = binding_at(unit, target) {
        &binding.value_type
    } else {
        inferred = infer_value_type(unit, target, &unit.typed_bindings)?;
        let Some(value_type) = inferred.as_ref() else {
            return Ok(());
        };
        value_type
    };
    // Mutable-reference assignment writes the payload; it does not retarget
    // the reference handle or save a borrowed source merely by reading it.
    let target_type = match target_type {
        ValueType::MutableReference(payload) => payload.value_type_ref(),
        value_type => value_type,
    };
    if super::bindings::value_type_is_owned_static(target_type) {
        return Ok(());
    }
    let Some(provenance) = expression_provenance(package, unit, value, proven, return_lenders)
        .filter(|provenance| span_is_parameter(&unit.tree.root, provenance.owner))
    else {
        return Ok(());
    };
    let Some(region) = parameter_region(&unit.tree.root, provenance.owner) else {
        return Ok(());
    };
    let mut root = target;
    while matches!(
        root.kind,
        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression
    ) {
        let Some(receiver) = root.children.first() else {
            break;
        };
        root = receiver;
    }
    if !binding_at(unit, root).is_some_and(|binding| {
        binding.span.start >= region.start
            && binding.span.end <= region.end
            && (target.kind == SyntaxKind::Name
                || !span_is_parameter(&unit.tree.root, binding.span))
    }) {
        return Err(failure(
            &unit.source,
            "T0059",
            "a borrowed parameter cannot be stored outside its invocation",
            value.span,
        ));
    }
    Ok(())
}

fn shared_reference_declarations(unit: &SemanticUnit) -> BTreeSet<Span> {
    unit.typed_bindings
        .iter()
        .filter_map(|binding| {
            matches!(binding.value_type, ValueType::SharedReference(_)).then_some(binding.span)
        })
        .collect()
}

pub(super) fn analyze_reference_provenance(
    package: &mut SemanticPackage,
) -> Result<(), SemanticFailure> {
    let return_lenders = infer_reference_return_lenders(package);
    for unit in &mut package.units {
        unit.reference_return_lenders = return_lenders.clone();
    }
    for index in 0..package.units.len() {
        let (proven, owners, versions) = {
            let unit = &package.units[index];
            let mut versions = Vec::new();
            let mut proven = unit
                .typed_bindings
                .iter()
                .filter(|binding| {
                    matches!(
                        binding.value_type,
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_)
                    )
                })
                .filter(|binding| span_is_parameter(&unit.tree.root, binding.span))
                .map(|binding| {
                    (
                        (binding.span.start, binding.span.end),
                        ReferenceProvenance {
                            authority: if matches!(
                                binding.value_type,
                                ValueType::MutableReference(_)
                            ) {
                                ReferenceAuthority::Exclusive
                            } else {
                                ReferenceAuthority::ReadOnly
                            },
                            owner: binding.span,
                            lender_parameter: Some(binding.span),
                            external_lender: true,
                            parent_observer: None,
                            lifetime_end: None,
                            path: Vec::new(),
                        },
                    )
                })
                .collect();
            record_reference_provenance(
                package,
                unit,
                &unit.tree.root,
                &mut proven,
                &return_lenders,
                &mut versions,
            )?;
            let sites = LifetimeEnds::new(package, unit, &proven);
            let shared = shared_reference_declarations(unit);
            let lifetime_ends = proven
                .iter()
                .map(|(&key, provenance)| {
                    (
                        key,
                        (!shared.contains(&Span {
                            file: unit.source.id(),
                            start: key.0,
                            end: key.1,
                        }))
                        .then(|| {
                            sites.first(
                                provenance.owner,
                                key.0,
                                unit.tree.root.span,
                                !has_exclusive_lineage(provenance, &proven),
                            )
                        })
                        .flatten(),
                    )
                })
                .collect::<Vec<_>>();
            for (key, lifetime_end) in lifetime_ends {
                if let Some(provenance) = proven.get_mut(&key) {
                    provenance.lifetime_end = lifetime_end;
                }
            }
            let mut owners = BTreeSet::new();
            record_implicit_reference_owners(
                package,
                unit,
                &unit.tree.root,
                &proven,
                &return_lenders,
                &mut owners,
            );
            (proven, owners, versions)
        };
        package.units[index].reference_provenance = proven;
        package.units[index].reference_owner_spans = owners;
        package.units[index].reference_assignment_provenance = versions;
        package.units[index].callable_drops_after.clear();
    }
    Ok(())
}

fn owns_repeatable_borrowed_callable(value_type: &ValueType) -> bool {
    match value_type {
        ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects) => {
            effects.borrowed_environment && effects.modes.written != InvocationMode::Consuming
        }
        ValueType::List(item) | ValueType::Tuple(item, _) => {
            owns_repeatable_borrowed_callable(item.value_type_ref())
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            owns_repeatable_borrowed_callable(key.value_type_ref())
                || owns_repeatable_borrowed_callable(value.value_type_ref())
        }
        ValueType::Optional(inner) => owns_repeatable_borrowed_callable(inner),
        ValueType::Union(arms) => arms.iter().any(owns_repeatable_borrowed_callable),
        _ => false,
    }
}

fn callable_drop_facts(
    package: &SemanticPackage,
    unit: &SemanticUnit,
) -> BTreeMap<(u32, usize, usize), Vec<Span>> {
    let mut drops: BTreeMap<(u32, usize, usize), Vec<Span>> = BTreeMap::new();
    let carriers: BTreeSet<_> = unit
        .typed_bindings
        .iter()
        .filter(|binding| {
            binding.name != "_" && owns_repeatable_borrowed_callable(&binding.value_type)
        })
        .map(|binding| binding.span)
        .collect();
    let loan_uses = super::scoped_regions::callable_loan_uses(package, unit, &carriers);
    // Later declarations can borrow earlier callable carriers. Destroy the
    // dependent first when their cleanup falls on the same statement.
    for carrier in unit
        .typed_bindings
        .iter()
        .rev()
        .map(|binding| binding.span)
        .filter(|span| carriers.contains(span))
    {
        let (mut last_use, final_carrier) =
            last_callable_carrier_use(package, unit, carrier).unwrap_or((carrier, Some(carrier)));
        let Some(final_carrier) = final_carrier else {
            continue;
        };
        if final_carrier == carrier
            && let Some(&loan_use) = loan_uses.last.get(&carrier)
        {
            last_use = last_use.max(loan_use);
        }
        let Some(boundary) = callable_cleanup_boundary(unit, last_use, final_carrier) else {
            continue;
        };
        if !super::scope_validation::statement_may_fall_through(boundary) {
            continue;
        }
        let boundary = boundary.span;
        let carriers = drops
            .entry((boundary.file, boundary.start, boundary.end))
            .or_default();
        if !carriers.contains(&final_carrier) {
            carriers.push(final_carrier);
        }
    }
    // Mutating an existing collection can give an older storage a loan of a
    // newer carrier. Respect actual dependencies before the declaration-order
    // tie-breaker when several values are destroyed at the same boundary.
    for carriers in drops.values_mut().filter(|carriers| carriers.len() > 1) {
        for index in 0..carriers.len() - 1 {
            let Some(next) = (index..carriers.len()).find(|&candidate| {
                loan_uses
                    .dependents
                    .get(&carriers[candidate])
                    .is_none_or(|dependents| {
                        !carriers[index..]
                            .iter()
                            .any(|carrier| dependents.contains(carrier))
                    })
            }) else {
                break;
            };
            carriers[index..=next].rotate_right(1);
        }
    }
    drops
}

pub(super) fn record_callable_drop_facts(package: &mut SemanticPackage) {
    for index in 0..package.units.len() {
        let drops = {
            let unit = &package.units[index];
            callable_drop_facts(package, unit)
        };
        package.units[index].callable_drops_after = drops;
    }
}

fn callable_cleanup_boundary(
    unit: &SemanticUnit,
    use_span: Span,
    carrier: Span,
) -> Option<&SyntaxNode> {
    fn enclosing_controls<'a>(
        node: &'a SyntaxNode,
        use_span: Span,
        controls: &mut Vec<&'a SyntaxNode>,
    ) {
        if node.span.start > use_span.start || node.span.end < use_span.end {
            return;
        }
        if matches!(
            node.kind,
            SyntaxKind::IfStatement
                | SyntaxKind::WhileStatement
                | SyntaxKind::ForStatement
                | SyntaxKind::TryStatement
                | SyntaxKind::SelectStatement
                | SyntaxKind::SwitchStatement
                | SyntaxKind::MatchStatement
        ) {
            controls.push(node);
        }
        for child in &node.children {
            enclosing_controls(child, use_span, controls);
        }
    }
    fn containing_statement(
        node: &SyntaxNode,
        use_span: Span,
        carrier: Span,
    ) -> Option<&SyntaxNode> {
        let child = node
            .children
            .iter()
            .find(|child| child.span.start <= use_span.start && child.span.end >= use_span.end)?;
        if child.kind == SyntaxKind::AnonymousFunction && carrier.start < child.span.start {
            return (node.kind == SyntaxKind::Block).then_some(child);
        }
        containing_statement(child, use_span, carrier)
            .or_else(|| (node.kind == SyntaxKind::Block).then_some(child))
    }

    let mut controls = Vec::new();
    enclosing_controls(&unit.tree.root, use_span, &mut controls);
    controls
        .into_iter()
        .filter(|node| {
            carrier.start < node.span.start
                && unit
                    .containing_function(node.span)
                    .map(|contract| contract.span)
                    == unit
                        .containing_function(carrier)
                        .map(|contract| contract.span)
        })
        .max_by_key(|node| node.span.end - node.span.start)
        .map_or_else(
            || containing_statement(&unit.tree.root, use_span, carrier),
            Some,
        )
}

fn reference_read_reaches(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    declaration: Span,
) -> bool {
    fn is_retarget(node: &SyntaxNode, target: Span) -> bool {
        if node.kind == SyntaxKind::Assignment
            && node
                .children
                .first()
                .is_some_and(|child| child.span == target)
        {
            return true;
        }
        node.children.iter().any(|child| is_retarget(child, target))
    }
    let key = (node.span.file, node.span.start, node.span.end);
    let binding = if let Some(origins) = unit.flow_read_bindings.get(&key) {
        if !origins.contains(&declaration) {
            return false;
        }
        binding_at(unit, node)
    } else {
        let binding = binding_at(unit, node);
        let origin = lexical_reference_declaration(package, unit, node, binding);
        if origin != Some(declaration) {
            return false;
        }
        binding
    };
    // Only check retargeting for a name that reaches this version.
    !(retargetable_reference(binding) && is_retarget(&unit.tree.root, node.span))
}

fn retargetable_reference(binding: Option<&TypedBinding>) -> bool {
    binding.is_some_and(|binding| {
        matches!(
            binding.value_type,
            ValueType::Reference(_) | ValueType::SharedReference(_)
        )
    })
}

fn lexical_reference_declaration(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    binding: Option<&TypedBinding>,
) -> Option<Span> {
    binding.map(|binding| binding.span).or_else(|| {
        package
            .resolve_name_at(unit, node.span.start, node_text(&unit.source, node))
            .and_then(|symbol| symbol.declaration_span)
    })
}

// A use later in source order need not follow this lifetime end. In
// particular an `else` may use a loan moved only in the `if` body.
fn conflicting_lifetime_end(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    declaration: Span,
    provenance: &ReferenceProvenance,
    mutation: Span,
    ends: &std::cell::OnceCell<LifetimeEnds>,
) -> Option<Span> {
    if node.span.end <= mutation.end || node.kind == SyntaxKind::ForTarget {
        return None;
    }
    if node.kind == SyntaxKind::Name
        && node.span.start >= mutation.end
        && reference_read_reaches(package, unit, node, declaration)
    {
        return Some(mutation);
    }
    let mut sibling = false;
    for child in &node.children {
        let end = if sibling {
            // The original mutation cannot reach this clause. Check for
            // an independent mutation here rather than exempting its reads.
            let Some(end) = ends
                .get_or_init(|| LifetimeEnds::new(package, unit, &unit.reference_provenance))
                .first(
                    provenance.owner,
                    child.span.start,
                    child.span,
                    !has_exclusive_lineage(provenance, &unit.reference_provenance),
                )
            else {
                continue;
            };
            end
        } else {
            mutation
        };
        if let Some(conflict) =
            conflicting_lifetime_end(package, unit, child, declaration, provenance, end, ends)
        {
            return Some(conflict);
        }
        if node.kind == SyntaxKind::IfStatement {
            let body = if child.kind == SyntaxKind::Block {
                Some(child)
            } else if child.kind == SyntaxKind::ElseClause {
                child
                    .children
                    .iter()
                    .find(|node| node.kind == SyntaxKind::Block)
            } else {
                None
            };
            sibling |= body.is_some_and(|body| {
                body.span.start <= mutation.start && mutation.end <= body.span.end
            });
        }
    }
    None
}

fn callable_storage_at(unit: &SemanticUnit, name: &SyntaxNode) -> Option<Span> {
    (name.kind == SyntaxKind::Name).then_some(())?;
    unit.flow_binding_ids
        .get(&(name.span.file, name.span.start, name.span.end))
        .copied()
        .or_else(|| binding_at(unit, name).map(|binding| binding.span))
}

fn callable_operand_transfers(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    carrier: &TypedBinding,
    bare_name_transfers: bool,
) -> bool {
    let node = ungrouped_expression(node);
    if node.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, node).as_deref() == Some("move")
    {
        return node.children.last().is_some_and(|operand| {
            callable_storage_at(unit, ungrouped_expression(operand)) == Some(carrier.span)
        });
    }
    if bare_name_transfers && callable_storage_at(unit, node) == Some(carrier.span) {
        return true;
    }
    if node.kind == SyntaxKind::CallExpression
        && let [_, arguments] = node.children.as_slice()
        && super::collections::collection_constructor_identity(unit, node, &unit.typed_bindings)
            .is_some()
    {
        // A by-value constructor operand transfers a named noncopying
        // callable, unlike an invocation of a callable in that operand.
        let bare_name_transfers = matches!(
            &carrier.value_type,
            ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects)
                if effects.borrowed_environment
        );
        return arguments.children.iter().any(|argument| {
            argument.children.last().is_some_and(|value| {
                callable_operand_transfers(unit, value, carrier, bare_name_transfers)
            })
        });
    }
    false
}

/// A reference keeps the carrier live without taking ownership of its drop.
/// Consult reaching versions so that retargeting an observer ends the old loan.
fn reads_callable_carrier(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    name: &SyntaxNode,
    carrier: Span,
    origin: Option<Span>,
) -> bool {
    let Some(binding) = callable_storage_at(unit, name) else {
        return false;
    };
    let key = (name.span.file, name.span.start, name.span.end);
    if binding == carrier {
        return origin.is_none_or(|origin| reference_read_reaches(package, unit, name, origin));
    }
    let Some(initial) = unit.reference_provenance.get(&(binding.start, binding.end)) else {
        return false;
    };
    if let Some(origins) = unit.flow_read_bindings.get(&key) {
        return unit.reference_assignment_provenance.iter().any(|version| {
            version.provenance.owner == carrier && origins.contains(&version.assignment)
        });
    }
    initial.owner == carrier
}

/// Recognize values that retain the carrier's loan, not operations that merely
/// observe it (such as a call producing a count). A closure captures the
/// reaching observer at construction; later retargeting does not change it.
fn callable_operand_borrows(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    carrier: &TypedBinding,
    origin: Option<Span>,
) -> bool {
    fn contains_read(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        carrier: Span,
        origin: Option<Span>,
    ) -> bool {
        reads_callable_carrier(package, unit, node, carrier, origin)
            || node
                .children
                .iter()
                .any(|child| contains_read(package, unit, child, carrier, origin))
    }

    let value = ungrouped_expression(value);
    let borrows = |value| callable_operand_borrows(package, unit, value, carrier, origin);
    match value.kind {
        SyntaxKind::Name => reads_callable_carrier(package, unit, value, carrier.span, origin),
        SyntaxKind::AnonymousFunction => {
            (origin.is_none() && closure_captures_binding(package, unit, value, carrier))
                || contains_read(package, unit, value, carrier.span, origin)
        }
        SyntaxKind::UnaryExpression
            if matches!(
                unary_operator_text(unit, value).as_deref(),
                Some("ref" | "mutable ref" | "move")
            ) =>
        {
            value.children.last().is_some_and(borrows)
        }
        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression => {
            value.children.first().is_some_and(borrows)
                && infer_value_type(unit, value, &unit.typed_bindings)
                    .ok()
                    .flatten()
                    .as_ref()
                    .is_some_and(value_type_contains_borrowed_callable)
        }
        SyntaxKind::CallExpression
            if super::collections::collection_constructor_identity(
                unit,
                value,
                &unit.typed_bindings,
            )
            .is_some() =>
        {
            value.children.get(1).is_some_and(|arguments| {
                arguments
                    .children
                    .iter()
                    .any(|argument| argument.children.last().is_some_and(borrows))
            })
        }
        _ => false,
    }
}

/// Returns the last use and the storage that still owns the carrier after it.
/// A nested closure lends the carrier, whereas a by-value operand transfers it.
fn last_callable_carrier_use(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    carrier: Span,
) -> Option<(Span, Option<Span>)> {
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        carrier: &TypedBinding,
        origin: Option<Span>,
        visited: &mut BTreeSet<Span>,
    ) -> Option<(Span, Option<Span>)> {
        if node.span.end <= carrier.span.start {
            return None;
        }
        if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
            && let Some(source) = node.children.last()
            && let Some(target) = node.assignment_target()
            && let Some(target_span) = super::bindings::declared_bindings_at_node(unit, node)
                .map(|binding| binding.span)
                .next()
                .or_else(|| callable_storage_at(unit, target))
            && target_span != carrier.span
            && let Some(target) = unit.typed_bindings.iter().find(|binding| {
                binding.span == target_span
                    && value_type_contains_borrowed_callable(&binding.value_type)
            })
        {
            let transfer = callable_operand_transfers(unit, source, carrier, true)
                && origin.is_none_or(|origin| {
                    callable_operand_borrows(package, unit, source, carrier, Some(origin))
                });
            if transfer || callable_operand_borrows(package, unit, source, carrier, origin) {
                let downstream = if visited.insert(target_span) {
                    let downstream = visit(
                        package,
                        unit,
                        &unit.tree.root,
                        target,
                        (!transfer || origin.is_some()).then_some(node.span),
                        visited,
                    );
                    visited.remove(&target_span);
                    downstream
                } else {
                    None
                };
                let (last_use, storage) = downstream
                    .filter(|(last_use, _)| last_use.start >= node.span.start)
                    .unwrap_or((node.span, Some(target_span)));
                return Some((
                    last_use,
                    if transfer {
                        storage
                    } else {
                        Some(carrier.span)
                    },
                ));
            }
        }
        if matches!(
            node.kind,
            SyntaxKind::UnaryExpression | SyntaxKind::CallExpression
        ) && callable_operand_transfers(unit, node, carrier, false)
            && origin.is_none_or(|origin| {
                callable_operand_borrows(package, unit, node, carrier, Some(origin))
            })
        {
            return Some((node.span, None));
        }
        if node.span.start >= carrier.span.end
            && reads_callable_carrier(package, unit, node, carrier.span, origin)
        {
            return Some((node.span, Some(carrier.span)));
        }
        node.children
            .iter()
            .filter_map(|child| visit(package, unit, child, carrier, origin, visited))
            .max_by_key(|(span, _)| span.start)
    }

    let binding = unit
        .typed_bindings
        .iter()
        .find(|binding| binding.span == carrier)?;
    visit(
        package,
        unit,
        &unit.tree.root,
        binding,
        None,
        &mut BTreeSet::from([carrier]),
    )
}

fn closure_captures_binding(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    observer: &TypedBinding,
) -> bool {
    if node.kind == SyntaxKind::AnonymousFunction
        && let Some(contract) = super::bindings::callback_contract(package, unit, node)
        && contract.captures.iter().any(|capture| {
            package
                .resolve_name_at(unit, node.span.start, capture)
                .and_then(|symbol| symbol.declaration_span)
                == Some(observer.span)
        })
    {
        return true;
    }
    node.children
        .iter()
        .any(|child| closure_captures_binding(package, unit, child, observer))
}

fn last_closure_carrier_use(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    observer: &TypedBinding,
) -> Option<Span> {
    if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
        && closure_captures_binding(package, unit, node, observer)
        && let Some(carrier) = unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == node.span)
    {
        return last_callable_carrier_use(package, unit, carrier.span)
            .map(|(span, _)| span)
            .or(Some(node.span));
    }
    node.children
        .iter()
        .filter_map(|child| last_closure_carrier_use(package, unit, child, observer))
        .max_by_key(|span| span.start)
}

fn later_span(left: Option<Span>, right: Option<Span>) -> Option<Span> {
    match (left, right) {
        (Some(left), Some(right)) => Some(if left.start >= right.start {
            left
        } else {
            right
        }),
        (Some(span), None) | (None, Some(span)) => Some(span),
        (None, None) => None,
    }
}

fn last_reference_dependent_use(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    observer: &TypedBinding,
    uses: &ReferenceUses<'_>,
    visited: &mut BTreeSet<(usize, usize)>,
) -> Option<Span> {
    let key = (observer.span.start, observer.span.end);
    if !visited.insert(key) {
        return None;
    }
    let mut last = uses.last_direct_use(observer.span);
    for child in uses.dependents(observer.span) {
        last = later_span(
            last,
            last_reference_dependent_use(package, unit, child, uses, visited),
        );
    }
    let callable_use = uses
        .is_captured(observer.span)
        .then(|| last_closure_carrier_use(package, unit, &unit.tree.root, observer))
        .flatten();
    let last_use = later_span(last, callable_use)?;
    if callable_use == Some(last_use)
        && let Some(&(file, _, end)) = unit
            .callable_drops_after
            .keys()
            .filter(|&&(file, start, end)| {
                file == last_use.file && start <= last_use.start && last_use.end <= end
            })
            .max_by_key(|&&(_, start, end)| end - start)
    {
        return Some(Span {
            file,
            start: last_use.start,
            end,
        });
    }
    Some(last_use)
}

fn live_readonly_observer_conflict(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    observer: &TypedBinding,
    provenance: &ReferenceProvenance,
    exclusive_observers: &BTreeMap<Span, Vec<(&TypedBinding, &ReferenceProvenance)>>,
    uses: &ReferenceUses<'_>,
) -> Option<SemanticFailure> {
    if provenance.authority != ReferenceAuthority::ReadOnly
        || matches!(observer.value_type, ValueType::SharedReference(_))
    {
        return None;
    }
    let candidates = exclusive_observers.get(&provenance.owner)?;
    // Only compute a live range if an exclusive observer can conflict. In
    // particular, a function with ordinary loans alone never needs this walk.
    let last_use = std::cell::OnceCell::new();
    let (exclusive, _) = candidates.iter().find(|(candidate, loan)| {
        candidate.span.start >= observer.span.end
            && owner_paths_overlap(&loan.path, &provenance.path)
            && !reference_descends_from(candidate.span, observer.span, &unit.reference_provenance)
            && last_use
                .get_or_init(|| {
                    last_reference_dependent_use(
                        package,
                        unit,
                        observer,
                        uses,
                        &mut BTreeSet::new(),
                    )
                })
                .is_some_and(|last_use| candidate.span.start <= last_use.end)
            && last_reference_dependent_use(package, unit, candidate, uses, &mut BTreeSet::new())
                .is_some()
    })?;
    let owner_name = unit
        .typed_bindings
        .iter()
        .find(|binding| binding.span == provenance.owner)
        .map_or("<unknown>", |binding| binding.name.as_str());
    Some(failure(
        &unit.source,
        "T0149",
        format!("cannot access owner `{owner_name}` while an exclusive mutable reference is live"),
        exclusive.span,
    ))
}

fn expired_reference_use_failure(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    observer: &TypedBinding,
    provenance: &ReferenceProvenance,
    ends: &std::cell::OnceCell<LifetimeEnds>,
    uses: &ReferenceUses<'_>,
) -> Option<SemanticFailure> {
    let mutation = provenance.lifetime_end?;
    uses.has_read_at_or_after(observer.span, mutation.end)
        .then_some(())?;
    let lifetime_end = conflicting_lifetime_end(
        package,
        unit,
        &unit.tree.root,
        observer.span,
        provenance,
        mutation,
        ends,
    )?;
    let owner_name = unit
        .typed_bindings
        .iter()
        .find(|binding| binding.span == provenance.owner)
        .map_or("<unknown>", |binding| binding.name.as_str());
    let path = provenance
        .path
        .iter()
        .fold(String::new(), |mut path, projection| {
            match projection {
                ReferenceProjection::Field(member) => {
                    path.push('.');
                    path.push_str(member);
                }
                ReferenceProjection::Element => path.push_str("[element]"),
                ReferenceProjection::CallResult => path.push_str(" through call result"),
            }
            path
        });
    Some(failure(
        &unit.source,
        "T0059",
        format!(
            "reference to owner `{owner_name}{path}` remains in use after this mutation, move, or replacement"
        ),
        lifetime_end,
    ))
}
fn validate_reassigned_reference_versions(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    ends: &std::cell::OnceCell<LifetimeEnds>,
    uses: &ReferenceUses<'_>,
) -> Result<(), SemanticFailure> {
    if unit.reference_assignment_provenance.is_empty() {
        return Ok(());
    }
    let shared = shared_reference_declarations(unit);
    for version in &unit.reference_assignment_provenance {
        if shared.contains(&version.assignment) {
            continue;
        }
        let Some(mutation) = ends
            .get_or_init(|| LifetimeEnds::new(package, unit, &unit.reference_provenance))
            .first(
                version.provenance.owner,
                version.assignment.end,
                unit.tree.root.span,
                !has_exclusive_lineage(&version.provenance, &unit.reference_provenance),
            )
        else {
            continue;
        };
        if !uses.has_read_at_or_after(version.assignment, mutation.end) {
            continue;
        }
        let Some(mutation) = conflicting_lifetime_end(
            package,
            unit,
            &unit.tree.root,
            version.assignment,
            &version.provenance,
            mutation,
            ends,
        ) else {
            continue;
        };
        let owner_name = unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == version.provenance.owner)
            .map_or("<unknown>", |binding| binding.name.as_str());
        return Err(failure(
            &unit.source,
            "T0059",
            format!(
                "reference to owner `{owner_name}` remains in use after this mutation, move, or replacement"
            ),
            mutation,
        ));
    }
    Ok(())
}

fn exclusive_observers_by_owner(
    unit: &SemanticUnit,
) -> BTreeMap<Span, Vec<(&TypedBinding, &ReferenceProvenance)>> {
    let mut exclusive_observers = BTreeMap::<_, Vec<_>>::new();
    if unit
        .reference_provenance
        .values()
        .any(|loan| loan.authority == ReferenceAuthority::Exclusive)
    {
        // Keep typed-binding order for diagnostics when several loans
        // would conflict with the same observer.
        for binding in &unit.typed_bindings {
            if let Some(loan) = unit
                .reference_provenance
                .get(&(binding.span.start, binding.span.end))
                .filter(|loan| loan.authority == ReferenceAuthority::Exclusive)
            {
                exclusive_observers
                    .entry(loan.owner)
                    .or_default()
                    .push((binding, loan));
            }
        }
    }
    exclusive_observers
}

pub(super) fn validate_referenced_replacements(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    let return_lenders = std::cell::OnceCell::new();
    for unit in &package.units {
        let lifetime_ends = std::cell::OnceCell::new();
        callable_captures::validate(package, unit, &unit.tree.root, &return_lenders)?;
        exclusive_loans::validate_shared_iteration_access(
            package,
            unit,
            &unit.tree.root,
            &std::cell::OnceCell::new(),
        )?;
        let reference_uses = ReferenceUses::new(package, unit);
        let exclusive_observers = exclusive_observers_by_owner(unit);
        for (&observer_key, provenance) in &unit.reference_provenance {
            let Some(observer) = reference_uses.binding(Span {
                file: unit.source.id(),
                start: observer_key.0,
                end: observer_key.1,
            }) else {
                continue;
            };
            if let Some(conflict) = live_readonly_observer_conflict(
                package,
                unit,
                observer,
                provenance,
                &exclusive_observers,
                &reference_uses,
            ) {
                return Err(conflict);
            }
            if !matches!(observer.value_type, ValueType::SharedReference(_))
                && has_exclusive_lineage(provenance, &unit.reference_provenance)
                && provenance.owner != observer.span
                && let Some(loan_end) =
                    exclusive_loans::iteration_loan_end(&unit.tree.root, observer.span).or_else(
                        || {
                            last_reference_dependent_use(
                                package,
                                unit,
                                observer,
                                &reference_uses,
                                &mut BTreeSet::new(),
                            )
                            .map(|last_use| last_use.end)
                        },
                    )
                && let Some(conflict) = first_owner_access_between(
                    package,
                    unit,
                    &unit.tree.root,
                    OwnerAccessWindow {
                        owner: provenance.owner,
                        borrowed_path: &provenance.path,
                        observer: observer.span,
                        provenances: &unit.reference_provenance,
                        writes_only: provenance.authority == ReferenceAuthority::ReadOnly,
                        transfers: None,
                        start: observer.span.end,
                        end: loan_end,
                    },
                )
            {
                let owner_name = unit
                    .typed_bindings
                    .iter()
                    .find(|binding| binding.span == provenance.owner)
                    .map_or("<unknown>", |binding| binding.name.as_str());
                return Err(failure(
                    &unit.source,
                    "T0149",
                    format!(
                        "cannot access owner `{owner_name}` while an exclusive mutable reference is live"
                    ),
                    conflict,
                ));
            }
            if let Some(failure) = expired_reference_use_failure(
                package,
                unit,
                observer,
                provenance,
                &lifetime_ends,
                &reference_uses,
            ) {
                return Err(failure);
            }
        }
        validate_reassigned_reference_versions(package, unit, &lifetime_ends, &reference_uses)?;
    }
    Ok(())
}

fn shared_object_targets(
    value_type: &ValueType,
    inside_shared: bool,
    targets: &mut BTreeSet<ObjectIdentity>,
) {
    match value_type {
        ValueType::SharedReference(item) => {
            shared_object_targets(&item.value_type(), true, targets);
        }
        ValueType::Object(identity) if inside_shared => {
            targets.insert(identity.clone());
        }
        ValueType::Optional(item) => shared_object_targets(item, inside_shared, targets),
        ValueType::Iterator(item)
        | ValueType::IterationStep(item)
        | ValueType::AsyncIterationStep(item)
        | ValueType::ChannelPair(item)
        | ValueType::ChannelSender(item)
        | ValueType::ChannelReceiver(item)
        | ValueType::ChannelSendOutcome(item)
        | ValueType::ChannelReceiveOutcome(item)
        | ValueType::DocumentDecodeOutcome(item)
        | ValueType::List(item)
        | ValueType::Set(item)
        | ValueType::Tuple(item, _)
        | ValueType::UnorderedSet(item)
        | ValueType::Task(item, _)
        | ValueType::ScopedTask(item, _)
        | ValueType::TaskOutcome(item)
        | ValueType::TaskGroup(item)
        | ValueType::Reference(item) => {
            shared_object_targets(&item.value_type(), inside_shared, targets);
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            shared_object_targets(&key.value_type(), inside_shared, targets);
            shared_object_targets(&value.value_type(), inside_shared, targets);
        }
        ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) => {
            for parameter in parameters {
                shared_object_targets(&parameter.value_type(), inside_shared, targets);
            }
            shared_object_targets(&result.value_type(), inside_shared, targets);
        }
        _ => {}
    }
}

fn shared_cycle_span(
    current: &ObjectIdentity,
    edges: &BTreeMap<ObjectIdentity, Vec<(ObjectIdentity, Span)>>,
    visiting: &mut BTreeSet<ObjectIdentity>,
    visited: &mut BTreeSet<ObjectIdentity>,
) -> Option<Span> {
    if !visiting.insert(current.clone()) {
        return None;
    }
    for (target, span) in edges.get(current).into_iter().flatten() {
        if visiting.contains(target) {
            return Some(*span);
        }
        if !visited.contains(target)
            && let Some(span) = shared_cycle_span(target, edges, visiting, visited)
        {
            return Some(span);
        }
    }
    visiting.remove(current);
    visited.insert(current.clone());
    None
}

pub(super) fn validate_shared_ownership_cycles(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    let mut edges = BTreeMap::<ObjectIdentity, Vec<(ObjectIdentity, Span)>>::new();
    for unit in &package.units {
        for descriptor in &unit.descriptors {
            if descriptor.kind != ObjectKind::Class {
                continue;
            }
            for field in &descriptor.fields {
                if field.is_static {
                    continue;
                }
                let mut targets = BTreeSet::new();
                shared_object_targets(&field.value_type, false, &mut targets);
                edges
                    .entry(descriptor.identity.clone())
                    .or_default()
                    .extend(targets.into_iter().map(|target| (target, field.span)));
            }
        }
    }
    let mut visited = BTreeSet::new();
    for identity in edges.keys() {
        if !visited.contains(identity)
            && let Some(span) =
                shared_cycle_span(identity, &edges, &mut BTreeSet::new(), &mut visited)
        {
            let source = package
                .units
                .iter()
                .find(|unit| unit.source.id() == span.file)
                .expect("shared ownership field belongs to a semantic unit");
            return Err(failure(
                &source.source,
                "T0069",
                "native target rejects descriptor fields whose `shared ref` ownership graph can form a strong cycle; use ordinary `ref` for a non-owning back-edge",
                span,
            ));
        }
    }
    Ok(())
}

fn validate_named_function_capture(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    function: Option<Span>,
    symbol: Option<&Symbol>,
) -> Result<(), SemanticFailure> {
    if let (Some(function), Some(symbol)) = (function, symbol) {
        validate_named_function_capture_symbol(unit, node, function, symbol)?;
    }
    Ok(())
}

fn validate_named_function_capture_symbol(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    function: Span,
    symbol: &Symbol,
) -> Result<(), SemanticFailure> {
    if symbol.kind != SymbolKind::Binding || symbol.global {
        return Ok(());
    }
    let Some(origin) = symbol.declaration_span else {
        return Ok(());
    };
    if origin.file != function.file
        || (function.start <= origin.start && origin.end <= function.end)
        || !unit
            .scopes
            .iter()
            .any(|scope| scope.span.start <= origin.start && origin.end <= scope.span.end)
    {
        return Ok(());
    }
    Err(failure(
        &unit.source,
        "S2062",
        format!(
            "named local function cannot capture enclosing binding `{}`; use an anonymous closure",
            symbol.name
        ),
        node.span,
    ))
}

fn validate_named_function_rust_capture(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    function: Span,
) -> Result<(), SemanticFailure> {
    let identifiers = crate::rust_ir::rust_free_value_identifiers(node_text(&unit.source, node));
    for (_, binding) in identifiers.iter().filter_map(|identifier| {
        crate::lowering::rust_value_binding_at(unit, node.span.start, identifier)
    }) {
        if let Some(symbol) = unit
            .scopes
            .iter()
            .flat_map(|scope| scope.symbols.values().flatten())
            .find(|symbol| {
                symbol.kind == SymbolKind::Binding && symbol.declaration_span == Some(binding.span)
            })
        {
            validate_named_function_capture_symbol(unit, node, function, symbol)?;
        }
    }
    Ok(())
}

#[expect(
    clippy::too_many_lines,
    reason = "reference validation keeps ownership forms in one ordered syntax traversal"
)]
pub(super) fn validate_references(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        named_function: Option<Span>,
    ) -> Result<(), SemanticFailure> {
        let named_function = if node.kind == SyntaxKind::FunctionDeclaration {
            unit.scopes
                .iter()
                .find(|scope| scope.span == node.span && scope.parent.is_some())
                .map(|_| node.span)
        } else {
            named_function
        };
        match node.kind {
            SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock => {
                if let Some(function) = named_function {
                    validate_named_function_rust_capture(unit, node, function)?;
                }
            }
            SyntaxKind::Name => {
                let name = node_text(&unit.source, node);
                let resolved = package.resolve_name_at(unit, node.span.start, name);
                validate_named_function_capture(unit, node, named_function, resolved)?;
                let unsafe_name = format!("unsafe::{name}");
                let unsafe_resolved = package.resolve_name_at(unit, node.span.start, &unsafe_name);
                let implicit_receiver = is_implicit_object_receiver(unit, node.span.start, name);
                if resolved.is_none()
                    && unsafe_resolved.is_none()
                    && !package.descriptor_constructs.contains_key(name)
                    && !implicit_receiver
                {
                    if namespace_chain(&unit.namespace)
                        .filter_map(|path| package.namespaces.get(&path))
                        .filter_map(|namespace| namespace.symbols.get(name))
                        .chain(package.globals.get(name))
                        .any(|symbol| {
                            symbol.kind == SymbolKind::Binding
                                && !symbol.available_in_function_body()
                        })
                    {
                        return Err(namespace_variable_reference_failure(
                            &unit.source,
                            name,
                            node.span,
                        ));
                    }
                    return Err(failure(
                        &unit.source,
                        "S2013",
                        format!("unresolved name `{name}`"),
                        node.span,
                    ));
                }
            }
            SyntaxKind::NamespaceDeclaration
            | SyntaxKind::ImportDeclaration
            | SyntaxKind::ParameterList
            | SyntaxKind::Parameter
            | SyntaxKind::TypeParameterList
            | SyntaxKind::TypeParameter
            | SyntaxKind::AssociatedTypeDeclaration
            | SyntaxKind::ForTarget
            | SyntaxKind::TypeExpression
            | SyntaxKind::UnionType
            | SyntaxKind::PrefixType
            | SyntaxKind::AppliedType
            | SyntaxKind::FunctionType => {}
            SyntaxKind::Binding
            | SyntaxKind::Assignment
            | SyntaxKind::AnonymousFunction
            | SyntaxKind::FunctionDeclaration
            | SyntaxKind::ClassDeclaration
            | SyntaxKind::InterfaceDeclaration
            | SyntaxKind::TraitDeclaration
            | SyntaxKind::EnumDeclaration
            | SyntaxKind::EnumVariant => {
                let mut declaration_name_skipped = false;
                for child in &node.children {
                    if !declaration_name_skipped && child.kind == SyntaxKind::Name {
                        declaration_name_skipped = true;
                        if node.kind == SyntaxKind::Assignment
                            && !node
                                .children
                                .iter()
                                .any(|part| part.kind == SyntaxKind::TypeExpression)
                        {
                            validate_named_function_capture(
                                unit,
                                child,
                                named_function,
                                package.resolve_name_at(
                                    unit,
                                    child.span.start,
                                    node_text(&unit.source, child),
                                ),
                            )?;
                        }
                        continue;
                    }
                    visit(package, unit, child, named_function)?;
                }
            }
            SyntaxKind::CatchClause => {
                for descriptor in node
                    .children
                    .iter()
                    .take_while(|child| child.kind == SyntaxKind::Name)
                {
                    visit(package, unit, descriptor, named_function)?;
                }
                if let Some(block) = node.children.last()
                    && block.kind == SyntaxKind::Block
                {
                    visit(package, unit, block, named_function)?;
                }
            }
            SyntaxKind::Argument => {
                for (index, child) in node.children.iter().enumerate() {
                    if index == 0 && node.children.len() > 1 && child.kind == SyntaxKind::Name {
                        continue;
                    }
                    visit(package, unit, child, named_function)?;
                }
            }
            SyntaxKind::MemberExpression
            | SyntaxKind::StaticMemberExpression
            | SyntaxKind::ConstructionExpression => {
                if let Some(receiver) = node.children.first()
                    && !(node.kind == SyntaxKind::StaticMemberExpression
                        && node_text(&unit.source, receiver) == "self")
                {
                    visit(package, unit, receiver, named_function)?;
                }
            }
            _ => {
                for child in &node.children {
                    visit(package, unit, child, named_function)?;
                }
            }
        }
        Ok(())
    }

    for unit in &package.units {
        for node in &unit.tree.root.children {
            visit(package, unit, node, None)?;
        }
    }
    Ok(())
}
fn capture_is_mutably_lent(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    closure: &SyntaxNode,
    capture_span: Span,
) -> bool {
    binding_span_is_mutated_in(
        package,
        unit,
        closure,
        capture_span,
        true,
        ClosureWrites::Include,
    )
}

fn captured_native_value_move(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    closure: &SyntaxNode,
    binding: &TypedBinding,
) -> Option<Span> {
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        closure: Span,
        binding: &TypedBinding,
    ) -> Option<Span> {
        if is_function_node(node) && node.span != closure {
            return None;
        }
        if node.kind == SyntaxKind::CallExpression
            && let [callee, arguments] = node.children.as_slice()
            && let Some(projected) = super::bindings::projected_function_for_call(
                package,
                unit,
                callee,
                crate::syntax::call_is_unsafe(node),
            )
            && let Some(contract) = function_contract_for_call_with_safety(
                package,
                unit,
                callee,
                crate::syntax::call_is_unsafe(node),
            )
        {
            let selected = unit.projected_call_specializations.get(&(
                node.span.file,
                node.span.start,
                node.span.end,
            ));
            for (index, parameter) in contract.parameters.iter().enumerate() {
                let native_parameter = selected
                    .and_then(|selected| selected.projected_parameters.get(index))
                    .or_else(|| projected.parameters.get(index));
                if native_parameter.is_some_and(|parameter| {
                    parameter.borrows_argument()
                        && !retains_sequence(unit, node.span, projected.is_async(), parameter)
                }) || parameter.element_value_type().is_some_and(|ty| {
                    matches!(
                        ty,
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_)
                    )
                }) {
                    continue;
                }
                let Some(mut value) = argument_for_parameter(unit, arguments, contract, index)
                else {
                    continue;
                };
                while matches!(
                    value.kind,
                    SyntaxKind::GroupExpression | SyntaxKind::UnaryExpression
                ) {
                    value = value.children.last()?;
                }
                if value.kind == SyntaxKind::Name
                    && package
                        .resolve_name_at(unit, value.span.start, node_text(&unit.source, value))
                        .is_some_and(|symbol| symbol.declaration_span == Some(binding.span))
                {
                    return Some(value.span);
                }
            }
        }
        node.children
            .iter()
            .find_map(|child| visit(package, unit, child, closure, binding))
    }
    visit(package, unit, closure, closure.span, binding)
}

pub(super) fn validate_native_captures(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    for unit in &package.units {
        for contract in &unit.functions {
            if contract.captures.is_empty()
                || contract.written_invocation_mode == InvocationMode::Consuming
            {
                continue;
            }
            let Some(closure) = find_node_by_span(&unit.tree.root, contract.span) else {
                continue;
            };
            for capture in &contract.captures {
                let Some(binding) = unit.typed_bindings.iter().rev().find(|binding| {
                    binding.name == *capture
                        && binding.is_visible_at(unit.source.id(), contract.span.start)
                }) else {
                    continue;
                };
                let mutably_lent = capture_is_mutably_lent(package, unit, closure, binding.span);
                if matches!(binding.value_type, ValueType::MutableReference(_))
                    && mutably_lent
                    && contract.written_invocation_mode == InvocationMode::Shared
                {
                    return Err(failure(
                        &unit.source,
                        "T0144",
                        format!(
                            "callable `{}` mutates captured exclusive reference `{capture}` and must be declared mutable",
                            contract.name
                        ),
                        closure.span,
                    ));
                }
                if super::objects::application_is_resource_owning(package, &binding.value_type)
                    && let Some(span) = captured_native_value_move(package, unit, closure, binding)
                {
                    return Err(SemanticFailure {
                        source: unit.source.clone(),
                        diagnostics: vec![Diagnostic::error(
                            "T0144",
                            format!("repeatable callable `{}` cannot move captured owner `{capture}` into a native by-value parameter", contract.name),
                            span,
                        ).with_help(
                            "bind `observer = ref value` outside the callable and pass `observer` when borrowing is intended; otherwise use an explicit consuming callable when ownership permits",
                        )],
                    });
                }
                if !value_type_contains_nonclone_foreign(unit, &binding.value_type) {
                    continue;
                }
                let mutable_environment =
                    contract.written_invocation_mode == InvocationMode::Mutable;
                if !mutably_lent && !contract.is_async && !mutable_environment {
                    continue;
                }
                let operation = if mutably_lent {
                    "mutably lend captured native binding"
                } else if contract.is_async {
                    "snapshot non-Clone native binding for repeatable async invocation"
                } else {
                    "separate a mutable environment containing non-Clone native binding"
                };
                return Err(failure(
                    &unit.source,
                    "T0144",
                    format!(
                        "callable `{}` cannot {operation} `{capture}`; pass it as a reference parameter or use an explicit consuming callable when ownership permits",
                        contract.name
                    ),
                    contract.span,
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn namespace_variable_reference_failure(
    source: &SourceFile,
    name: &str,
    span: Span,
) -> SemanticFailure {
    SemanticFailure {
        source: source.clone(),
        diagnostics: vec![
            Diagnostic::error(
                "S2026",
                format!("namespace variable `{name}` cannot cross a function boundary"),
                span,
            )
            .with_help(format!(
                "pass `{name}` as a parameter or return it from a function"
            )),
        ],
    }
}

pub(super) fn namespace_variable_import_failure(
    source: &SourceFile,
    name: &str,
    span: Span,
) -> SemanticFailure {
    SemanticFailure {
        source: source.clone(),
        diagnostics: vec![
            Diagnostic::error(
                "S2026",
                format!("namespace variable `{name}` cannot be imported outside its namespace"),
                span,
            )
            .with_help(format!(
                "import a function that reads `{name}` and returns its value instead"
            )),
        ],
    }
}

pub(super) fn binding_initializer(node: &SyntaxNode) -> Option<&SyntaxNode> {
    if node.kind == SyntaxKind::Assignment {
        return node.children.get(1);
    }
    let name_index = node
        .children
        .iter()
        .position(|child| child.kind == SyntaxKind::Name)?;
    node.children
        .iter()
        .enumerate()
        .rev()
        .find(|(index, child)| {
            *index != name_index
                && !matches!(
                    child.kind,
                    SyntaxKind::TypeExpression
                        | SyntaxKind::Visibility
                        | SyntaxKind::DeclarationQualifier
                        | SyntaxKind::FieldMetadata
                )
        })
        .map(|(_, child)| child)
}

#[expect(
    clippy::too_many_lines,
    reason = "the dependency graph construction and its diagnostics are one ordered validation pass"
)]
pub(super) fn validate_initializer_dependencies(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    type Key = (u32, usize, usize);

    fn key(span: Span) -> Key {
        (span.file, span.start, span.end)
    }

    fn collect_reads(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        reads: &mut Vec<(Key, Span)>,
        functions: &mut BTreeSet<Key>,
    ) {
        if node.kind == SyntaxKind::Argument && node.children.len() > 1 {
            if let Some(value) = node.children.last() {
                collect_reads(package, unit, value, reads, functions);
            }
            return;
        }
        if node.kind == SyntaxKind::Name {
            if let Some(symbol) =
                package.resolve_name_at(unit, node.span.start, node_text(&unit.source, node))
                && let Some(span) = symbol.declaration_span
            {
                if symbol.kind == SymbolKind::Binding {
                    reads.push((key(span), node.span));
                } else if symbol.kind == SymbolKind::Function && functions.insert(key(span)) {
                    for owner in &package.units {
                        if let Some(function) = find_node_by_span(&owner.tree.root, span) {
                            collect_reads(package, owner, function, reads, functions);
                            break;
                        }
                    }
                }
            }
            return;
        }
        if matches!(
            node.kind,
            SyntaxKind::NamespaceDeclaration
                | SyntaxKind::ImportDeclaration
                | SyntaxKind::Parameter
                | SyntaxKind::ForTarget
                | SyntaxKind::TypeExpression
                | SyntaxKind::UnionType
                | SyntaxKind::PrefixType
                | SyntaxKind::AppliedType
                | SyntaxKind::FunctionType
        ) {
            return;
        }
        if matches!(
            node.kind,
            SyntaxKind::MemberExpression | SyntaxKind::StaticMemberExpression
        ) {
            if let Some(receiver) = node.children.first() {
                collect_reads(package, unit, receiver, reads, functions);
            }
            return;
        }
        for child in &node.children {
            collect_reads(package, unit, child, reads, functions);
        }
    }
    fn unresolved_name_span(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        name: &str,
    ) -> Option<Span> {
        if node.kind == SyntaxKind::Argument && node.children.len() > 1 {
            return node
                .children
                .last()
                .and_then(|value| unresolved_name_span(package, unit, value, name));
        }
        if matches!(
            node.kind,
            SyntaxKind::MemberExpression | SyntaxKind::StaticMemberExpression
        ) {
            return node
                .children
                .first()
                .and_then(|receiver| unresolved_name_span(package, unit, receiver, name));
        }
        if node.kind == SyntaxKind::Name
            && node_text(&unit.source, node) == name
            && package
                .resolve_name_at(unit, node.span.start, name)
                .is_none()
        {
            return Some(node.span);
        }
        node.children
            .iter()
            .find_map(|child| unresolved_name_span(package, unit, child, name))
    }
    fn validate_self_references(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
    ) -> Result<(), SemanticFailure> {
        // A `global name = value` write is represented as a binding without a type annotation.
        // Its self-read is a normal update, not an initializer dependency; untyped declaration
        // self-references are still rejected by the top-level dependency graph below.
        if node.kind == SyntaxKind::Binding
            && let Some(initializer) = binding_initializer(node)
            && let Some(declaration) = declaration_from_syntax(unit, node)
            && (!declaration.global
                || node
                    .children
                    .iter()
                    .any(|child| child.kind == SyntaxKind::TypeExpression))
        {
            let mut reads = Vec::new();
            collect_reads(package, unit, initializer, &mut reads, &mut BTreeSet::new());
            let direct_unresolved_self =
                unresolved_name_span(package, unit, initializer, &declaration.name);
            if let Some(span) = reads
                .iter()
                .find(|(dependency, _)| *dependency == key(node.span))
                .map(|(_, span)| *span)
                .or(direct_unresolved_self)
            {
                return Err(failure(
                    &unit.source,
                    "S2023",
                    format!(
                        "binding `{}` cannot reference itself in its initializer",
                        declaration.name
                    ),
                    span,
                ));
            }
        }
        for child in &node.children {
            validate_self_references(package, unit, child)?;
        }
        Ok(())
    }

    fn find_cycle(
        current: Key,
        edges: &BTreeMap<Key, Vec<(Key, Span)>>,
        path: &mut BTreeSet<Key>,
    ) -> Option<Span> {
        if !path.insert(current) {
            return None;
        }
        for &(dependency, span) in edges.get(&current).into_iter().flatten() {
            if path.contains(&dependency) {
                return Some(span);
            }
            if let Some(span) = find_cycle(dependency, edges, path) {
                return Some(span);
            }
        }
        path.remove(&current);
        None
    }
    for unit in &package.units {
        validate_self_references(package, unit, &unit.tree.root)?;
    }

    let mut edges = BTreeMap::<Key, Vec<(Key, Span)>>::new();
    for unit in &package.units {
        for node in &unit.tree.root.children {
            if node.kind != SyntaxKind::Binding {
                continue;
            }
            let Some(declaration) = declaration_from_syntax(unit, node) else {
                continue;
            };
            let Some(initializer) = binding_initializer(node) else {
                continue;
            };
            let mut reads = Vec::new();
            collect_reads(package, unit, initializer, &mut reads, &mut BTreeSet::new());
            if reads
                .iter()
                .any(|(dependency, _)| *dependency == key(node.span))
            {
                let span = reads
                    .iter()
                    .find(|(dependency, _)| *dependency == key(node.span))
                    .expect("checked self-reference")
                    .1;
                return Err(failure(
                    &unit.source,
                    "S2023",
                    format!(
                        "binding `{}` cannot reference itself in its initializer",
                        declaration.name
                    ),
                    span,
                ));
            }
            edges.entry(key(node.span)).or_default().extend(reads);
        }
    }
    for unit in &package.units {
        for node in &unit.tree.root.children {
            if node.kind != SyntaxKind::Assignment {
                continue;
            }
            let Some(declaration) = declaration_from_syntax(unit, node) else {
                continue;
            };
            let name = node
                .assignment_target()
                .filter(|child| child.kind == SyntaxKind::Name)
                .expect("ordinary assignment has a name");
            if package
                .globals
                .get(&declaration.name)
                .is_some_and(|global| global.namespace == unit.namespace)
                && !declaration.global
            {
                return Err(SemanticFailure {
                    source: unit.source.clone(),
                    diagnostics: vec![
                        Diagnostic::error(
                            "S2021",
                            format!(
                                "plain namespace assignment cannot replace program-global binding `{}`",
                                declaration.name
                            ),
                            name.span,
                        )
                        .with_help(
                            "pass changing values through parameters and returns instead",
                        ),
                    ],
                });
            }
            let Some(target) = package.resolve_name_at(unit, name.span.start, &declaration.name)
            else {
                continue;
            };
            let Some(initializer) = binding_initializer(node) else {
                continue;
            };
            let Some(owner) = target.declaration_span else {
                continue;
            };
            let mut reads = Vec::new();
            collect_reads(package, unit, initializer, &mut reads, &mut BTreeSet::new());
            reads.retain(|(dependency, _)| *dependency != key(owner));
            edges.entry(key(owner)).or_default().extend(reads);
        }
    }
    for &start in edges.keys() {
        if let Some(span) = find_cycle(start, &edges, &mut BTreeSet::new()) {
            let source = package
                .units
                .iter()
                .find(|unit| unit.source.id() == span.file)
                .expect("dependency span belongs to a semantic unit");
            return Err(failure(
                &source.source,
                "S2024",
                "namespace binding initialization has a dependency cycle",
                span,
            ));
        }
    }
    Ok(())
}

pub(super) fn find_node_by_span(node: &SyntaxNode, span: Span) -> Option<&SyntaxNode> {
    (node.span == span).then_some(node).or_else(|| {
        node.span_candidates(span)
            .iter()
            .find_map(|child| find_node_by_span(child, span))
    })
}

pub(super) fn collect_evaluation_steps(
    source: &SourceFile,
    root: &SyntaxNode,
) -> Vec<EvaluationStep> {
    fn visit(
        source: &SourceFile,
        node: &SyntaxNode,
        conditional: bool,
        steps: &mut Vec<EvaluationStep>,
    ) {
        if node.kind == SyntaxKind::BinaryExpression
            && let [left, right] = node.children.as_slice()
        {
            visit(source, left, conditional, steps);
            let operator = source.text()[left.span.end..right.span.start].trim();
            let short_circuit = matches!(operator, "and" | "or");
            if short_circuit {
                steps.push(EvaluationStep {
                    kind: EvaluationKind::ShortCircuitRhs,
                    span: right.span,
                    conditional: true,
                });
            }
            visit(source, right, conditional || short_circuit, steps);
        } else {
            for child in &node.children {
                visit(source, child, conditional, steps);
            }
        }
        let kind = match node.kind {
            SyntaxKind::CallExpression => Some(EvaluationKind::Call),
            SyntaxKind::PostfixExpression => Some(EvaluationKind::PostfixUpdate),
            SyntaxKind::ConstructionExpression | SyntaxKind::InitializationExpression => {
                Some(EvaluationKind::Call)
            }
            SyntaxKind::Assignment | SyntaxKind::Binding => Some(EvaluationKind::Write),
            SyntaxKind::ReturnStatement | SyntaxKind::ThrowStatement => {
                Some(EvaluationKind::Transfer)
            }
            SyntaxKind::AnonymousFunction => Some(EvaluationKind::Capture),
            SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock => Some(EvaluationKind::Native),
            SyntaxKind::MemberExpression
            | SyntaxKind::StaticMemberExpression
            | SyntaxKind::IndexExpression => Some(EvaluationKind::Access),
            SyntaxKind::UnaryExpression => match node.unary_operator_text(source.text()) {
                Some("move") => Some(EvaluationKind::Transfer),
                Some("await") => Some(EvaluationKind::Suspension),
                _ => None,
            },
            _ => None,
        };
        if let Some(kind) = kind {
            steps.push(EvaluationStep {
                kind,
                span: node.span,
                conditional,
            });
        }
    }

    let mut steps = Vec::new();
    visit(source, root, false, &mut steps);
    steps
}
