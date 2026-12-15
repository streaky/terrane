use super::objects::collection_uses_unique_storage;
use super::prelude::*;

pub(super) fn retain_appended_native_origins(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    visible: &mut [TypedBinding],
    bindings: &mut [TypedBinding],
) -> Result<(), SemanticFailure> {
    if node.kind != SyntaxKind::CallExpression {
        return Ok(());
    }
    let [callee, arguments] = node.children.as_slice() else {
        return Ok(());
    };
    if callee.kind != SyntaxKind::MemberExpression {
        return Ok(());
    }
    let member_name = callee
        .children
        .last()
        .map(|member| node_text(&unit.source, member));
    if !matches!(member_name, Some("append" | "set")) {
        return Ok(());
    }
    let Some((receiver, receiver_type, operation)) = collection_member_call(unit, callee, visible)?
    else {
        return Ok(());
    };
    if operation != member_name.unwrap_or_default() || receiver.kind != SyntaxKind::Name {
        return Ok(());
    }
    let value_position = usize::from(operation != "append");
    let Some(argument) = arguments.children.get(value_position) else {
        return Ok(());
    };
    let (ValueType::List(_) | ValueType::Map(_, _)) = receiver_type else {
        return Ok(());
    };
    let value = argument.children.last().unwrap_or(argument);
    let Some(actual) = infer_value_type(unit, value, visible)? else {
        return Ok(());
    };
    let name = node_text(&unit.source, receiver);
    let Some(binding) = visible.iter_mut().rev().find(|binding| {
        binding.name == name && binding.is_visible_at(unit.source.id(), receiver.span.start)
    }) else {
        return Ok(());
    };
    let item = match &mut binding.value_type {
        ValueType::List(item) if operation == "append" => item.value_type_mut(),
        ValueType::Map(_, value) if operation == "set" => value.value_type_mut(),
        _ => return Ok(()),
    };
    if value_types_compatible(&unit.descriptors, item, &actual) {
        super::types::retain_native_origins(item, &actual);
        if let Some(stored) = bindings
            .iter_mut()
            .find(|stored| stored.span == binding.span)
        {
            stored.value_type.clone_from(&binding.value_type);
        }
    }
    Ok(())
}

pub(super) fn collection_mutator_value_argument<'a>(
    operation: &str,
    arguments: &'a SyntaxNode,
) -> Option<&'a SyntaxNode> {
    arguments.children.get(usize::from(operation == "set"))
}

pub(super) fn validate_collection_argument_names(
    unit: &SemanticUnit,
    receiver_type: &ValueType,
    member: &str,
    arguments: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    let slots: &[&[&str]] = match (receiver_type, member) {
        (ValueType::List(_), "append")
        | (ValueType::Set(_) | ValueType::UnorderedSet(_), "add" | "remove") => {
            &[&["value", "item"]]
        }
        (ValueType::List(_), "set") => &[&["index"], &["value"]],
        (ValueType::Map(_, _) | ValueType::UnorderedMap(_, _), "set") => &[&["key"], &["value"]],
        (ValueType::List(_) | ValueType::Tuple(_, _), "get" | "get.checked")
        | (ValueType::List(_), "remove") => &[&["index"]],
        (
            ValueType::Map(_, _) | ValueType::UnorderedMap(_, _),
            "get" | "get.checked" | "remove" | "remove.checked",
        ) => &[&["key"]],
        _ => return Ok(()),
    };
    for (position, argument) in arguments.children.iter().enumerate() {
        let [name, _] = argument.children.as_slice() else {
            continue;
        };
        if name.kind != SyntaxKind::Name {
            continue;
        }
        let name_text = node_text(&unit.source, name);
        if !slots
            .get(position)
            .is_some_and(|names| names.contains(&name_text))
        {
            return Err(failure(
                &unit.source,
                "T0012",
                format!(
                    "`.{member}` does not accept `{name_text}` at argument position {}",
                    position + 1
                ),
                name.span,
            ));
        }
    }
    Ok(())
}

fn validate_collection_mutator_value(
    unit: &SemanticUnit,
    arguments: &SyntaxNode,
    operation: &str,
    expected: &ValueType,
    destination: &str,
    bindings: &[TypedBinding],
) -> Result<(), SemanticFailure> {
    if let Some(argument) = collection_mutator_value_argument(operation, arguments) {
        return validate_collection_constructor_value(
            unit,
            argument.children.last().unwrap_or(argument),
            expected,
            destination,
            bindings,
        );
    }
    Ok(())
}

fn validate_collection_mutator_storage(
    unit: &SemanticUnit,
    receiver_type: &ValueType,
    member: &str,
    arguments: &SyntaxNode,
    bindings: &[TypedBinding],
) -> Result<(), SemanticFailure> {
    match (receiver_type, member) {
        (ValueType::List(item), "append") => validate_collection_mutator_value(
            unit,
            arguments,
            "append",
            &item.value_type(),
            "list item",
            bindings,
        ),
        (ValueType::List(item), "set") => validate_collection_mutator_value(
            unit,
            arguments,
            "set",
            &item.value_type(),
            "list item",
            bindings,
        ),
        (ValueType::Map(_, value) | ValueType::UnorderedMap(_, value), "set") => {
            validate_collection_mutator_value(
                unit,
                arguments,
                "set",
                &value.value_type(),
                "map value",
                bindings,
            )
        }
        (ValueType::Set(item) | ValueType::UnorderedSet(item), "add") => {
            validate_collection_mutator_value(
                unit,
                arguments,
                "add",
                &item.value_type(),
                "set item",
                bindings,
            )
        }
        _ => Ok(()),
    }
}

pub(super) fn element_type(
    unit: &SemanticUnit,
    value: &SyntaxNode,
    bindings: &[TypedBinding],
) -> Result<ElementType, SemanticFailure> {
    infer_value_type(unit, value, bindings)?
        .map(ElementType::new)
        .ok_or_else(|| {
            failure(
                &unit.source,
                "T0042",
                "collection items require a statically known value type",
                value.span,
            )
        })
}

// The invocation lender set is representation metadata, not an element
// type distinction. Join it at each homogeneous collection boundary.
fn join_callable_element(existing: &mut ElementType, incoming: &ElementType) -> bool {
    let (
        ValueType::AsyncFunction(left_params, left_result, left_transfer, left_effects),
        ValueType::AsyncFunction(right_params, right_result, right_transfer, right_effects),
    ) = (existing.value_type_mut(), incoming.value_type_ref())
    else {
        return false;
    };
    if left_params != right_params
        || left_result != right_result
        || left_transfer != right_transfer
        || left_effects.modes != right_effects.modes
        || left_effects.upper_bound != right_effects.upper_bound
        || left_effects.escaping != right_effects.escaping
        || left_effects.async_writer_lenders != right_effects.async_writer_lenders
        || left_effects.modes.written != crate::InvocationMode::Shared
        || left_effects.borrowed_environment
        || right_effects.borrowed_environment
    {
        return false;
    }
    match (
        &mut left_effects.async_result_lenders,
        &right_effects.async_result_lenders,
    ) {
        (Some(left), Some(right)) => {
            if !right.iter().all(|index| left.contains(index)) {
                left.extend(right.iter().copied());
                left.sort_unstable();
                left.dedup();
            }
        }
        (left, None) => *left = None,
        (None, Some(_)) => {}
    }
    true
}

pub(super) fn homogeneous_element_type(
    unit: &SemanticUnit,
    arguments: &SyntaxNode,
    bindings: &[TypedBinding],
    collection: &str,
) -> Result<ElementType, SemanticFailure> {
    let mut item_type: Option<ElementType> = None;
    for argument in &arguments.children {
        let value = argument.children.last().unwrap_or(argument);
        if let Some(actual) = super::expressions::infer_boundary_value_type(unit, value, bindings)?
        {
            let mut contains_union = false;
            super::capabilities::walk_value_type(&actual, &mut |value_type| {
                contains_union |= matches!(value_type, ValueType::Union(_));
            });
            if contains_union {
                return Err(failure(
                    &unit.source,
                    "T0042",
                    format!("`{collection}` items cannot use a local union representation"),
                    value.span,
                ));
            }
        }
        let inferred = ElementType::new(erase_tuple_lengths(
            element_type(unit, value, bindings)?.value_type(),
        ));
        if let Some(existing) = &mut item_type
            && join_callable_element(existing, &inferred)
        {
            continue;
        }
        if let Some(existing) = &item_type
            && *existing != inferred
            && !matches!(
                (existing.value_type_ref(), inferred.value_type_ref()),
                (
                    ValueType::InvocationScopedNative {
                        rust_type: left_type,
                        region: left_region,
                        ..
                    },
                    ValueType::InvocationScopedNative {
                        rust_type: right_type,
                        region: right_region,
                        ..
                    }
                ) if left_type == "_"
                    || right_type == "_"
                    || left_region.is_some() && left_region == right_region
            )
        {
            return Err(failure(
                &unit.source,
                "T0042",
                format!("`{collection}` items must have one statically known type"),
                value.span,
            ));
        }
        item_type = Some(inferred);
    }
    item_type.ok_or_else(|| {
        failure(
            &unit.source,
            "T0043",
            format!("an empty `{collection}` requires an explicit item type"),
            arguments.span,
        )
    })
}

pub(super) fn collection_constructor_matches(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    expected: &ValueType,
    bindings: &[TypedBinding],
) -> bool {
    let Some(identity) = collection_constructor_identity(unit, node, bindings) else {
        return false;
    };
    let constructor = identity
        .strip_prefix("/core/collections::")
        .unwrap_or(identity);
    matches!(
        (constructor, expected),
        ("list", ValueType::List(_))
            | ("map", ValueType::Map(_, _))
            | ("unordered-map", ValueType::UnorderedMap(_, _))
            | ("set", ValueType::Set(_))
            | ("tuple", ValueType::Tuple(_, _))
            | ("unordered-set", ValueType::UnorderedSet(_))
            | ("entry", ValueType::Entry(_, _))
    )
}

pub(super) fn contextual_collection_constructor_matches(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    expected: &ValueType,
    bindings: &[TypedBinding],
) -> bool {
    if node.kind == SyntaxKind::GroupExpression
        && let [grouped] = node.children.as_slice()
    {
        return contextual_collection_constructor_matches(unit, grouped, expected, bindings);
    }
    let expected = match expected {
        ValueType::Optional(inner) => inner.as_ref(),
        expected => expected,
    };
    collection_constructor_matches(unit, node, expected, bindings)
}

pub(super) fn validate_collection_constructor_items(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    expected: &ValueType,
    destination: &str,
    bindings: &[TypedBinding],
) -> Result<(), SemanticFailure> {
    let [_, arguments] = node.children.as_slice() else {
        return Ok(());
    };
    if let ValueType::Tuple(item, Some(length)) = expected
        && *length != arguments.children.len()
    {
        let actual = ValueType::Tuple(item.clone(), Some(arguments.children.len()));
        return validate_value_destination(unit, destination, expected, &actual, node, "T0012");
    }
    match expected {
        ValueType::List(item)
        | ValueType::Tuple(item, _)
        | ValueType::Set(item)
        | ValueType::UnorderedSet(item) => {
            for (index, argument) in arguments.children.iter().enumerate() {
                let value = argument.children.last().unwrap_or(argument);
                validate_collection_constructor_value(
                    unit,
                    value,
                    &item.value_type(),
                    &format!("{destination} item {}", index + 1),
                    bindings,
                )?;
            }
        }
        ValueType::Map(key, value) | ValueType::UnorderedMap(key, value) => {
            let entry_type = ValueType::Entry(key.clone(), value.clone());
            for (index, argument) in arguments.children.iter().enumerate() {
                let label = format!("{destination} entry {}", index + 1);
                if argument.children.len() >= 2 {
                    validate_value_destination(
                        unit,
                        &format!("{label} key"),
                        &key.value_type(),
                        &ValueType::Scalar(ScalarType::String),
                        argument,
                        "T0002",
                    )?;
                    let entry_value = argument.children.last().unwrap_or(argument);
                    validate_collection_constructor_value(
                        unit,
                        entry_value,
                        &value.value_type(),
                        &format!("{label} value"),
                        bindings,
                    )?;
                } else {
                    let entry = argument.children.last().unwrap_or(argument);
                    validate_collection_constructor_value(
                        unit,
                        entry,
                        &entry_type,
                        &label,
                        bindings,
                    )?;
                }
            }
        }
        ValueType::Entry(key, value) => {
            let [key_argument, value_argument] = arguments.children.as_slice() else {
                return Err(failure(
                    &unit.source,
                    "T0045",
                    "`entry` requires exactly a key and value",
                    arguments.span,
                ));
            };
            let key_node = key_argument.children.last().unwrap_or(key_argument);
            let value_node = value_argument.children.last().unwrap_or(value_argument);
            validate_collection_constructor_value(
                unit,
                key_node,
                &key.value_type(),
                &format!("{destination} key"),
                bindings,
            )?;
            validate_collection_constructor_value(
                unit,
                value_node,
                &value.value_type(),
                &format!("{destination} value"),
                bindings,
            )?;
        }
        _ => {}
    }
    Ok(())
}

fn callable_argument_destination(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    callee: &SyntaxNode,
    argument: &SyntaxNode,
    index: usize,
    bindings: &[TypedBinding],
) -> Result<Option<ValueType>, SemanticFailure> {
    Ok({
        let constructor_identity = (callee.kind == SyntaxKind::ConstructionExpression)
            .then(|| callee.children.first())
            .flatten()
            .and_then(|class| class_designator_identity(unit, class));
        let contract = if let Some(identity) = constructor_identity.as_ref() {
            unit.functions.iter().find(|function| {
                function.name == "construct"
                    && function
                        .owner_identity
                        .as_ref()
                        .is_some_and(|owner| owner.base() == identity.base())
            })
        } else {
            super::expressions::call_base_contract(unit, node, bindings)?
        };
        contract.and_then(|contract| {
            let parameter = if argument.children.len() > 1 {
                let name = node_text(&unit.source, &argument.children[0]);
                contract
                    .parameters
                    .iter()
                    .find(|parameter| parameter.name == name)
            } else {
                contract.parameters.get(index).or_else(|| {
                    contract
                        .parameters
                        .last()
                        .filter(|parameter| parameter.variadic)
                })
            };
            let value = parameter.and_then(ParameterContract::element_value_type)?;
            let mut substitutions =
                super::generics::explicit_callable_arguments(unit, callee, contract)
                    .unwrap_or_default();
            if let Some(owner) = &contract.owner_identity
                && let Some(descriptor) = unit
                    .descriptors
                    .iter()
                    .find(|descriptor| descriptor.identity.base() == owner.base())
            {
                let identity = constructor_identity
                    .clone()
                    .or_else(|| {
                        callee.children.first().and_then(|receiver| {
                            super::expressions::infer_value_type(unit, receiver, bindings)
                                .ok()
                                .flatten()
                                .and_then(|value| match value {
                                    ValueType::Object(identity) => Some(identity),
                                    _ => None,
                                })
                        })
                    })
                    .unwrap_or_else(|| owner.clone());
                substitutions.extend(
                    descriptor
                        .generic_parameters
                        .iter()
                        .zip(&identity.type_arguments)
                        .map(|(parameter, value)| (parameter.name.clone(), value.clone())),
                );
            }
            let mut unresolved = false;
            super::capabilities::walk_value_type(&value, &mut |value| {
                unresolved |= match value {
                    ValueType::TypeParameter(name) => !substitutions.contains_key(name),
                    ValueType::ProjectedGeneric(_) => true,
                    _ => false,
                };
            });
            if unresolved {
                return None;
            }
            Some(super::generics::substitute_value_type(
                &value,
                &substitutions,
            ))
        })
    })
}

// Only a fresh, empty child list can take its element type from later
// appends. A reassignment must keep using the destination place.
fn scoped_list_initializer(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    target: &SyntaxNode,
    bindings: &[TypedBinding],
) -> Option<ValueType> {
    if !matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
        || node.children.last()?.span != target.span
    {
        return None;
    }
    let ty = &unit.binding_by_span(node.span)?.value_type;
    if let ValueType::List(item) = ty
        && matches!(
            item.value_type_ref(),
            ValueType::InvocationScopedNative { .. }
        )
        && empty_collection_identity(unit, target, bindings).is_some()
    {
        return Some(ty.clone());
    }
    None
}

fn binding_destination(
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Result<Option<ValueType>, SemanticFailure> {
    let Some(ty) = node
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::TypeExpression)
    else {
        return Ok(None);
    };
    let aliases = visible_descriptor_aliases(&unit.descriptor_aliases, ty.span.file, ty.span.start);
    declared_value_type(unit, ty, &aliases).map(Some)
}

fn descend(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    target: &SyntaxNode,
    bindings: &[TypedBinding],
    mut expected: Option<ValueType>,
) -> Result<Option<ValueType>, SemanticFailure> {
    if node.span.start > target.span.start || node.span.end < target.span.end {
        return Ok(None);
    }
    if let Some(field) = unit
        .descriptors
        .iter()
        .flat_map(|owner| &owner.fields)
        .find(|field| field.initializer_span == Some(node.span))
    {
        expected = Some(field.value_type.clone());
    }
    if node.kind == target.kind && node.span == target.span {
        return Ok(expected);
    }
    if let Some(destination) = scoped_list_initializer(unit, node, target, bindings) {
        return Ok(Some(destination));
    }
    if node.kind == SyntaxKind::Binding {
        expected = binding_destination(unit, node)?;
    } else if node.kind == SyntaxKind::ReturnStatement {
        expected = unit
            .containing_function(node.span)
            .and_then(|function| function.return_type.clone());
    } else if node.kind == SyntaxKind::Assignment
        && let [place, .., value] = node.children.as_slice()
        && value.span.start <= target.span.start
        && target.span.end <= value.span.end
    {
        expected = infer_value_type(unit, place, bindings)?;
    }
    if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
        && let Some((index, argument)) =
            arguments.children.iter().enumerate().find(|(_, arg)| {
                arg.span.start <= target.span.start && target.span.end <= arg.span.end
            })
    {
        let payload = match expected.as_ref() {
            Some(ValueType::Optional(inner)) => Some(inner.as_ref()),
            other => other,
        };
        let item = payload
            .filter(|ty| collection_constructor_matches(unit, node, ty, bindings))
            .and_then(|ty| match ty {
                ValueType::List(item)
                | ValueType::Tuple(item, _)
                | ValueType::Set(item)
                | ValueType::UnorderedSet(item) => Some(item.value_type()),
                ValueType::Map(key, value) | ValueType::UnorderedMap(key, value) => {
                    Some(if argument.children.len() > 1 {
                        value.value_type()
                    } else {
                        ValueType::Entry(key.clone(), value.clone())
                    })
                }
                ValueType::Entry(key, value) => Some(if index == 0 {
                    key.value_type()
                } else {
                    value.value_type()
                }),
                _ => None,
            });
        let argument_type = if item.is_some() {
            item
        } else {
            callable_argument_destination(unit, node, callee, argument, index, bindings)?
        };
        let value = argument.children.last().unwrap_or(argument);
        return descend(unit, value, target, bindings, argument_type);
    }
    for child in &node.children {
        if child.span.start <= target.span.start && target.span.end <= child.span.end {
            let carried = matches!(
                node.kind,
                SyntaxKind::GroupExpression
                    | SyntaxKind::Binding
                    | SyntaxKind::ReturnStatement
                    | SyntaxKind::Assignment
            )
            .then(|| expected.clone())
            .flatten();
            if let Some(result) = descend(unit, child, target, bindings, carried)? {
                return Ok(Some(result));
            }
        }
    }
    Ok(None)
}
/// Carry destinations down expression edges, never across an unrelated operand.
/// In particular a return's collection type is not the type of every call
/// argument nested inside that return.
pub(super) fn contextual_collection_destination(
    unit: &SemanticUnit,
    target: &SyntaxNode,
    bindings: &[TypedBinding],
) -> Result<Option<ValueType>, SemanticFailure> {
    let expected = descend(unit, &unit.tree.root, target, bindings, None)?;
    Ok(expected.filter(|expected| {
        contextual_collection_constructor_matches(unit, target, expected, bindings)
    }))
}

/// Select constructor storage from its destination without discarding native
/// regions carried by its supplied items. Empty constructors need no item inference.
pub(super) fn contextual_constructor_type(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    expected: ValueType,
    bindings: &[TypedBinding],
) -> Result<ValueType, SemanticFailure> {
    let mut selected = match expected {
        ValueType::Optional(inner) => *inner,
        expected => expected,
    };
    let mut node = node;
    while let [inner] = node.children.as_slice()
        && node.kind == SyntaxKind::GroupExpression
    {
        node = inner;
    }
    let [_, arguments] = node.children.as_slice() else {
        return Ok(selected);
    };
    if let ValueType::Tuple(_, length) = &mut selected {
        *length = Some(arguments.children.len());
    }
    for (index, argument) in arguments.children.iter().enumerate() {
        let value = argument.children.last().unwrap_or(argument);
        let Some(actual) = infer_value_type(unit, value, bindings)? else {
            continue;
        };
        match &mut selected {
            ValueType::List(item)
            | ValueType::Tuple(item, _)
            | ValueType::Set(item)
            | ValueType::UnorderedSet(item) => {
                super::types::retain_native_origins(item.value_type_mut(), &actual);
            }
            ValueType::Map(key, value) | ValueType::UnorderedMap(key, value) => {
                if argument.children.len() >= 2 {
                    super::types::retain_native_origins(value.value_type_mut(), &actual);
                } else if let ValueType::Entry(actual_key, actual_value) = actual {
                    super::types::retain_native_origins(
                        key.value_type_mut(),
                        actual_key.value_type_ref(),
                    );
                    super::types::retain_native_origins(
                        value.value_type_mut(),
                        actual_value.value_type_ref(),
                    );
                }
            }
            ValueType::Entry(key, value) => {
                let item = if index == 0 { key } else { value };
                super::types::retain_native_origins(item.value_type_mut(), &actual);
            }
            _ => {}
        }
    }
    Ok(selected)
}

pub(super) fn validate_collection_constructor_value(
    unit: &SemanticUnit,
    value: &SyntaxNode,
    expected: &ValueType,
    destination: &str,
    bindings: &[TypedBinding],
) -> Result<(), SemanticFailure> {
    if value.kind == SyntaxKind::GroupExpression
        && let [grouped] = value.children.as_slice()
    {
        return validate_collection_constructor_value(
            unit,
            grouped,
            expected,
            destination,
            bindings,
        );
    }
    let collection_expected = match expected {
        ValueType::Optional(inner) => inner.as_ref(),
        expected => expected,
    };
    if value.kind == SyntaxKind::Name
        && matches!(collection_expected, ValueType::Entry(_, _))
        && collection_constructor_identity(unit, value, bindings).is_some_and(|identity| {
            identity
                .strip_prefix("/core/collections::")
                .unwrap_or(identity)
                == "entry"
        })
    {
        return Err(failure(
            &unit.source,
            "T0045",
            "`entry` requires exactly a key and value",
            value.span,
        ));
    }
    if collection_constructor_matches(unit, value, collection_expected, bindings) {
        return validate_collection_constructor_items(
            unit,
            value,
            collection_expected,
            destination,
            bindings,
        );
    }
    if let Some(actual) = super::expressions::infer_boundary_value_type(unit, value, bindings)? {
        validate_value_destination(unit, destination, expected, &actual, value, "T0002")?;
    }
    Ok(())
}

pub(crate) fn empty_collection_identity<'a>(
    unit: &'a SemanticUnit,
    node: &'a SyntaxNode,
    bindings: &[TypedBinding],
) -> Option<&'a str> {
    let is_empty = if node.kind == SyntaxKind::Name {
        true
    } else {
        let [_, arguments] = node.children.as_slice() else {
            return None;
        };
        node.kind == SyntaxKind::CallExpression && arguments.children.is_empty()
    };
    is_empty.then(|| collection_constructor_identity(unit, node, bindings))?
}

pub(super) fn collection_constructor_identity<'a>(
    unit: &'a SemanticUnit,
    node: &'a SyntaxNode,
    bindings: &[TypedBinding],
) -> Option<&'a str> {
    let callee = if node.kind == SyntaxKind::Name {
        node
    } else {
        let [callee, _] = node.children.as_slice() else {
            return None;
        };
        (node.kind == SyntaxKind::CallExpression).then_some(callee)?
    };
    let identity = resolved_compiler_object_identity(unit, callee).or_else(|| {
        let name = node_text(&unit.source, callee);
        (!bindings.iter().rev().any(|binding| {
            binding.name == name && binding.is_visible_at(unit.source.id(), callee.span.start)
        }))
        .then_some(name)
    })?;
    matches!(
        identity
            .strip_prefix("/core/collections::")
            .unwrap_or(identity),
        "list" | "map" | "unordered-map" | "set" | "tuple" | "unordered-set" | "entry"
    )
    .then_some(identity)
}

pub(crate) fn collection_member_call<'a>(
    unit: &SemanticUnit,
    callee: &'a SyntaxNode,
    bindings: &[TypedBinding],
) -> Result<Option<(&'a SyntaxNode, ValueType, String)>, SemanticFailure> {
    let [receiver, member] = callee.children.as_slice() else {
        return Ok(None);
    };
    if callee.kind != SyntaxKind::MemberExpression {
        return Ok(None);
    }
    if receiver.kind == SyntaxKind::MemberExpression
        && let [base, family] = receiver.children.as_slice()
        && let Some(receiver_type) = infer_receiver_value_type(unit, base, bindings)?
        && descriptor_is_collection(unit, &receiver_type)
        && descriptor_has_method(unit, &receiver_type, node_text(&unit.source, family))
    {
        return Ok(Some((
            base,
            receiver_type,
            format!(
                "{}.{}",
                node_text(&unit.source, family),
                node_text(&unit.source, member)
            ),
        )));
    }
    Ok(infer_receiver_value_type(unit, receiver, bindings)?
        .filter(|receiver_type| descriptor_is_collection(unit, receiver_type))
        .map(|receiver_type| {
            (
                receiver,
                receiver_type,
                node_text(&unit.source, member).to_owned(),
            )
        }))
}

fn sortable_list_item(item: &ElementType) -> Option<ScalarType> {
    match item.value_type() {
        ValueType::Scalar(scalar)
            if scalar.is_integer()
                || matches!(
                    scalar,
                    ScalarType::Float32 | ScalarType::Float64 | ScalarType::String
                ) =>
        {
            Some(scalar)
        }
        _ => None,
    }
}

fn validate_list_sort(
    unit: &SemanticUnit,
    item: &ElementType,
    arguments: &SyntaxNode,
    callee_span: Span,
    method: &str,
) -> Result<(), SemanticFailure> {
    if !arguments.children.is_empty() {
        return Err(failure(
            &unit.source,
            "T0045",
            format!("`.{method}` accepts no arguments"),
            arguments.span,
        ));
    }
    sortable_list_item(item).map(|_| ()).ok_or_else(|| {
        failure(
            &unit.source,
            "T0013",
            format!("`.{method}` requires a list of non-optional integers, floats, or strings"),
            callee_span,
        )
    })
}

#[expect(
    clippy::too_many_lines,
    reason = "collection construction inference centralizes one compiler-owned object family"
)]
pub(super) fn infer_collection_call_type(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    bindings: &[TypedBinding],
) -> Result<Option<ValueType>, SemanticFailure> {
    let [callee, arguments] = node.children.as_slice() else {
        return Ok(None);
    };
    if let Some((_receiver, receiver_type, member)) =
        collection_member_call(unit, callee, bindings)?
        && (member.contains('.') || member == "get")
    {
        if !descriptor_has_member(unit, &receiver_type, &member) {
            return Err(failure(
                &unit.source,
                "T0031",
                format!("collection has no member `.{member}`"),
                callee.span,
            ));
        }
        if matches!(member.as_str(), "get" | "get.checked" | "remove.checked") {
            validate_collection_argument_names(unit, &receiver_type, &member, arguments)?;
            let [argument] = arguments.children.as_slice() else {
                return Err(failure(
                    &unit.source,
                    "T0045",
                    format!("`.{member}` requires exactly one argument"),
                    arguments.span,
                ));
            };
            let argument = argument.children.last().unwrap_or(argument);
            return match (receiver_type, member.as_str()) {
                (ValueType::List(item) | ValueType::Tuple(item, _), "get" | "get.checked") => {
                    validate_collection_constructor_value(
                        unit,
                        argument,
                        &ValueType::Scalar(ScalarType::Int),
                        "collection index",
                        bindings,
                    )?;
                    Ok(Some(if member == "get" {
                        item.value_type()
                    } else {
                        ValueType::Optional(Box::new(item.value_type()))
                    }))
                }
                (
                    ValueType::Map(key, value) | ValueType::UnorderedMap(key, value),
                    "get" | "get.checked" | "remove.checked",
                ) => {
                    validate_collection_constructor_value(
                        unit,
                        argument,
                        &key.value_type(),
                        "map key",
                        bindings,
                    )?;
                    Ok(Some(if member == "get" {
                        value.value_type()
                    } else {
                        ValueType::Optional(Box::new(value.value_type()))
                    }))
                }
                _ => Ok(None),
            };
        }
        if member == "sort.descending"
            && let ValueType::List(item) = receiver_type
        {
            validate_list_sort(unit, &item, arguments, callee.span, &member)?;
            return Ok(Some(ValueType::List(item)));
        }
    }
    if callee.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = callee.children.as_slice()
        && node_text(&unit.source, member) == "through"
        && (resolved_compiler_object_identity(unit, receiver) == Some("/core/collections::range")
            || (node_text(&unit.source, receiver) == "range"
                && !bindings.iter().rev().any(|binding| {
                    binding.name == "range"
                        && binding.is_visible_at(unit.source.id(), receiver.span.start)
                })))
    {
        return Ok(Some(ValueType::Range));
    }
    if callee.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = callee.children.as_slice()
        && node_text(&unit.source, member) == "end"
        && resolved_compiler_object_identity(unit, receiver)
            == Some("/core/collections::iteration-step")
    {
        if !arguments.children.is_empty() {
            return Err(failure(
                &unit.source,
                "T0045",
                "`iteration-step.end` accepts no arguments",
                arguments.span,
            ));
        }
        return Ok(Some(ValueType::IterationEnd));
    }
    if callee.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = callee.children.as_slice()
        && node_text(&unit.source, member) == "next"
        && let Some(ValueType::Iterator(item)) =
            infer_receiver_value_type(unit, receiver, bindings)?
    {
        if !arguments.children.is_empty() {
            return Err(failure(
                &unit.source,
                "T0045",
                "iterator `.next` accepts no arguments",
                arguments.span,
            ));
        }
        return Ok(Some(ValueType::IterationStep(item)));
    }
    if callee.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = callee.children.as_slice()
        && let Some(receiver_type) = infer_receiver_value_type(unit, receiver, bindings)?
        && descriptor_is_collection(unit, &receiver_type)
    {
        let member = node_text(&unit.source, member);
        let operation = descriptor_operation(unit, &receiver_type, member);
        if operation.is_none() {
            if matches!(receiver_type, ValueType::Tuple(_, _))
                && matches!(member, "append" | "set" | "clear" | "add" | "remove")
            {
                return Err(failure(
                    &unit.source,
                    "T0048",
                    "tuple items and length are fixed at construction",
                    callee.span,
                ));
            }
            return Ok(None);
        }
        validate_collection_argument_names(unit, &receiver_type, member, arguments)?;
        validate_collection_mutator_storage(unit, &receiver_type, member, arguments, bindings)?;
        if operation == Some("collection.remove")
            && matches!(
                receiver_type,
                ValueType::Map(_, _) | ValueType::UnorderedMap(_, _)
            )
        {
            let [argument] = arguments.children.as_slice() else {
                return Err(failure(
                    &unit.source,
                    "T0045",
                    "map `.remove` requires exactly one key",
                    arguments.span,
                ));
            };
            let (ValueType::Map(key, _) | ValueType::UnorderedMap(key, _)) = &receiver_type else {
                unreachable!("map removal receiver was validated");
            };
            validate_collection_constructor_value(
                unit,
                argument.children.last().unwrap_or(argument),
                &key.value_type(),
                "map removal key",
                bindings,
            )?;
        }
        if operation == Some("collection.sort")
            && let ValueType::List(item) = &receiver_type
        {
            validate_list_sort(unit, item, arguments, callee.span, "sort")?;
        }
        return Ok(
            match (receiver_type, operation.expect("validated operation")) {
                (
                    ValueType::List(item),
                    "collection.append" | "collection.set" | "collection.clear" | "collection.sort",
                ) => Some(ValueType::List(item)),
                (ValueType::List(item), "collection.remove") => Some(item.value_type()),
                (ValueType::Map(key, value), "collection.set") => Some(ValueType::Map(key, value)),
                (ValueType::UnorderedMap(key, value), "collection.set") => {
                    Some(ValueType::UnorderedMap(key, value))
                }
                (
                    ValueType::Map(_, value) | ValueType::UnorderedMap(_, value),
                    "collection.remove",
                ) => Some(value.value_type()),
                (ValueType::Set(item), "collection.add") => Some(ValueType::Set(item)),
                (ValueType::UnorderedSet(item), "collection.add") => {
                    Some(ValueType::UnorderedSet(item))
                }
                (
                    ValueType::Set(_) | ValueType::UnorderedSet(_),
                    "collection.contains" | "collection.remove",
                ) => Some(ValueType::Scalar(ScalarType::Bool)),
                (ValueType::Map(key, _) | ValueType::UnorderedMap(key, _), "collection.keys") => {
                    Some(ValueType::List(key))
                }
                (
                    ValueType::Map(_, value) | ValueType::UnorderedMap(_, value),
                    "collection.values",
                ) => Some(ValueType::List(value)),
                (
                    ValueType::Map(key, value) | ValueType::UnorderedMap(key, value),
                    "collection.entries",
                ) => Some(ValueType::List(ElementType::new(ValueType::Entry(
                    key, value,
                )))),
                _ => None,
            },
        );
    }
    let identity = resolved_compiler_object_identity(unit, callee);
    let source_name = node_text(&unit.source, callee);
    let name = identity
        .and_then(|identity| identity.strip_prefix("/core/collections::"))
        .unwrap_or(source_name);
    let shadowed = bindings.iter().rev().any(|binding| {
        binding.name == source_name && binding.is_visible_at(unit.source.id(), callee.span.start)
    });
    if shadowed {
        return Ok(None);
    }
    let result = match name {
        "list" => ValueType::List(homogeneous_element_type(unit, arguments, bindings, name)?),
        "tuple" => ValueType::Tuple(
            homogeneous_element_type(unit, arguments, bindings, name)?,
            Some(arguments.children.len()),
        ),
        "set" => {
            let Some(item) = homogeneous_element_type(unit, arguments, bindings, name)?.scalar()
            else {
                return Err(failure(
                    &unit.source,
                    "T0044",
                    "set keys must be immutable scalar values",
                    arguments.span,
                ));
            };
            ValueType::Set(ElementType::new(ValueType::Scalar(item)))
        }
        "unordered-set" => {
            let Some(item) = homogeneous_element_type(unit, arguments, bindings, name)?.scalar()
            else {
                return Err(failure(
                    &unit.source,
                    "T0044",
                    "unordered-set keys must be immutable scalar values",
                    arguments.span,
                ));
            };
            ValueType::UnorderedSet(ElementType::new(ValueType::Scalar(item)))
        }
        "entry" => {
            let [key, value] = arguments.children.as_slice() else {
                return Err(failure(
                    &unit.source,
                    "T0045",
                    "`entry` requires exactly a key and value",
                    arguments.span,
                ));
            };
            let Some(key) =
                element_type(unit, key.children.last().unwrap_or(key), bindings)?.scalar()
            else {
                return Err(failure(
                    &unit.source,
                    "T0044",
                    "entry keys must be immutable scalar values",
                    key.span,
                ));
            };
            let value = element_type(unit, value.children.last().unwrap_or(value), bindings)?;
            ValueType::Entry(ElementType::new(ValueType::Scalar(key)), value)
        }
        "map" | "unordered-map" => {
            let mut key_type = None;
            let mut value_type = None;
            for argument in &arguments.children {
                let value_node = argument.children.last().unwrap_or(argument);
                let inferred = element_type(unit, value_node, bindings)?;
                let (key, value) = match inferred.value_type() {
                    ValueType::Entry(key, value) if argument.children.len() < 2 => (key, value),
                    _ => (
                        ElementType::new(ValueType::Scalar(ScalarType::String)),
                        inferred,
                    ),
                };
                if key_type.as_ref().is_some_and(|existing| existing != &key) {
                    return Err(failure(
                        &unit.source,
                        "T0042",
                        "map keys must have one statically known type",
                        value_node.span,
                    ));
                }
                if let Some(existing) = &mut value_type {
                    if !join_callable_element(existing, &value) && existing != &value {
                        return Err(failure(
                            &unit.source,
                            "T0042",
                            "map values must have one statically known type",
                            value_node.span,
                        ));
                    }
                } else {
                    value_type = Some(value);
                }
                key_type = Some(key);
            }
            let key = key_type.ok_or_else(|| {
                failure(
                    &unit.source,
                    "T0043",
                    "an empty map requires explicit key and value types",
                    arguments.span,
                )
            })?;
            let value = value_type.expect("a map key and value are inferred together");
            if name == "map" {
                ValueType::Map(key, value)
            } else {
                ValueType::UnorderedMap(key, value)
            }
        }
        "iteration-step" => {
            let [argument] = arguments.children.as_slice() else {
                return Err(failure(
                    &unit.source,
                    "T0045",
                    "`iteration-step` requires exactly one item",
                    arguments.span,
                ));
            };
            ValueType::IterationStep(element_type(
                unit,
                argument.children.last().unwrap_or(argument),
                bindings,
            )?)
        }
        "range" => ValueType::Range,
        _ => return Ok(None),
    };
    Ok(Some(result))
}

pub(super) fn resolved_compiler_object_identity<'a>(
    unit: &'a SemanticUnit,
    node: &SyntaxNode,
) -> Option<&'a str> {
    let name = (node.kind == SyntaxKind::Name).then(|| node_text(&unit.source, node))?;
    lexical_scope_chain(unit, node.span.start).find_map(|scope| {
        scope.symbols.get(name)?.iter().rev().find_map(|symbol| {
            symbol
                .declaration_span
                .is_none_or(|span| span.end <= node.span.start)
                .then_some(symbol.identity.as_str())
        })
    })
}

pub(super) fn infer_iterator_call_type(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    bindings: &[TypedBinding],
) -> Result<Option<ValueType>, SemanticFailure> {
    let [callee, arguments] = node.children.as_slice() else {
        return Ok(None);
    };
    let shadowed = bindings.iter().rev().any(|binding| {
        binding.name == node_text(&unit.source, callee)
            && binding.is_visible_at(unit.source.id(), callee.span.start)
    });
    if resolved_compiler_object_identity(unit, callee) != Some("/core/collections::iterator")
        && (node_text(&unit.source, callee) != "iterator" || shadowed)
    {
        return Ok(None);
    }
    let mut item_type = None;
    for argument in &arguments.children {
        let value = argument.children.last().unwrap_or(argument);
        let inferred = infer_value_type(unit, value, bindings)?.ok_or_else(|| {
            failure(
                &unit.source,
                "T0041",
                "iterator items require a statically known value type",
                value.span,
            )
        })?;
        let element = match inferred {
            ValueType::Scalar(ty) => ElementType::new(ValueType::Scalar(ty)),
            ValueType::TextRange => ElementType::new(ValueType::TextRange),
            other => {
                return Err(failure(
                    &unit.source,
                    "T0041",
                    format!("`iterator` cannot contain `{other}` values"),
                    value.span,
                ));
            }
        };
        if item_type.is_some_and(|existing| existing != element) {
            return Err(failure(
                &unit.source,
                "T0041",
                "iterator items must have one statically known type",
                value.span,
            ));
        }
        item_type = Some(element);
    }
    item_type.map(ValueType::Iterator).map(Some).ok_or_else(|| {
        failure(
            &unit.source,
            "T0041",
            "an empty iterator requires an explicit item type",
            node.span,
        )
    })
}

/// Copyable lists retain value iteration (including its mutation-isolating snapshot).
pub(crate) fn implicitly_borrows_iteration(package: &SemanticPackage, ty: &ValueType) -> bool {
    matches!(ty, ValueType::List(_)) && collection_uses_unique_storage(package, ty)
}

/// Follow field receivers through grouping, stopping at the first lookup or
/// value producer. An index in a selector or call argument is not on this path.
pub(crate) fn field_base(place: &SyntaxNode) -> &SyntaxNode {
    let mut base = ungrouped_expression(place);
    while base.kind == SyntaxKind::MemberExpression
        && let Some(receiver) = base.children.first()
    {
        base = ungrouped_expression(receiver);
    }
    base
}

/// An indexed resource is a place, never an owned intermediate. Follow only
/// projection edges: calls and selectors establish their own value boundaries.
pub(super) fn resource_indexed_place(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    place: &SyntaxNode,
) -> bool {
    let mut index = field_base(place);
    while index.kind == SyntaxKind::IndexExpression
        && let Some(receiver) = index.children.first()
    {
        if infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
            .is_ok_and(|ty| ty.is_some_and(|ty| collection_uses_unique_storage(package, &ty)))
        {
            return true;
        }
        index = field_base(receiver);
    }
    false
}

pub(crate) fn simple_read(operand: &SyntaxNode) -> bool {
    matches!(
        operand.kind,
        SyntaxKind::Name
            | SyntaxKind::Literal
            | SyntaxKind::GroupExpression
            | SyntaxKind::MemberExpression
            | SyntaxKind::IndexExpression
    ) && operand.children.iter().all(simple_read)
}

fn contains_guarded_read(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> bool {
    super::ownership::observation_needs_guard(package, unit, node)
        || node
            .children
            .iter()
            .any(|child| contains_guarded_read(package, unit, child))
}

// A method or field observation still has to check guarded selectors on
// every projection of its receiver. It is not an explicit reference path.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PlaceRead {
    Value,
    Borrow,
    Observe,
}

#[derive(Default)]
struct CollectionReads {
    borrowed_places: BTreeSet<Span>,
    observed: BTreeSet<Span>,
    implicit_targets: BTreeMap<Span, Span>,
    explicit_item_borrows: BTreeSet<Span>,
}

impl CollectionReads {
    fn candidate(&self, unit: &SemanticUnit, value: &SyntaxNode) -> bool {
        matches!(
            value.kind,
            SyntaxKind::IndexExpression | SyntaxKind::MemberExpression
        ) || value.kind == SyntaxKind::Name
            && !self.implicit_targets.is_empty()
            && implicit_item_body(unit, value, self).is_some()
    }

    fn observes(&self, unit: &SemanticUnit, span: Span) -> bool {
        self.observed.contains(&span)
            || unit
                .checked_calls
                .get()
                .is_some_and(|calls| calls.indirect_observations.contains(&span))
    }

    fn collect_call(
        &mut self,
        package: &SemanticPackage,
        unit: &SemanticUnit,
        call: &SyntaxNode,
    ) -> Result<(), SemanticFailure> {
        let [callee, arguments] = call.children.as_slice() else {
            return Ok(());
        };
        let Some(contract) = unit.checked_contract_at(package, call.span) else {
            return Ok(());
        };
        let head = callee.type_designator_head().unwrap_or(callee);
        let receiver = head
            .children
            .first()
            .filter(|_| head.kind == SyntaxKind::MemberExpression)
            .map(ungrouped_expression)
            .filter(|receiver| self.candidate(unit, field_base(receiver)));
        if let Some(receiver) = receiver
            && !contract.is_static
            && contract.written_invocation_mode == InvocationMode::Shared
            && package.observes_reference_receiver(unit, callee, contract)
        {
            self.observed.insert(receiver.span);
        }
        let slots = unit.checked_argument_slots(call.span);
        let variadic = contract
            .parameters
            .last()
            .filter(|parameter| parameter.variadic);
        for (position, argument) in arguments.children.iter().enumerate() {
            let Some(value) = argument.children.last().map(ungrouped_expression) else {
                continue;
            };
            let slot = slots.get(position).copied().unwrap_or(position);
            let index = if variadic.is_some() {
                slot.min(contract.parameters.len() - 1)
            } else {
                slot
            };
            if unit.borrows_temporary(value.span) {
                if !package.observes_reference_argument(unit, callee, contract, index) {
                    return Err(super::ownership::stable_owner_required(unit, value.span));
                }
                continue;
            }
            if let Some(parameter) = contract.parameters.get(index)
                && matches!(
                    parameter.value_type,
                    Some(ValueType::Reference(_) | ValueType::MutableReference(_))
                )
                && self.candidate(unit, value)
            {
                if value.kind != SyntaxKind::Name {
                    self.borrowed_places.insert(value.span);
                } else if matches!(parameter.value_type, Some(ValueType::Reference(_)))
                    && !contract.is_async
                    && package.observes_reference_argument(unit, callee, contract, index)
                {
                    self.observed.insert(value.span);
                }
            }
        }
        Ok(())
    }
}

pub(super) fn validate_read_requirements(
    package: &SemanticPackage,
    unit: &SemanticUnit,
) -> Result<(), SemanticFailure> {
    let mut reads = CollectionReads::default();
    collect_collection_reads(package, unit, &unit.tree.root, &mut reads)?;
    validate_copy_node(
        package,
        unit,
        &unit.tree.root,
        PlaceRead::Value,
        false,
        &reads,
        false,
    )
}

fn validate_item(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    item: &ElementType,
    span: Span,
) -> Result<(), SemanticFailure> {
    // Scoped collections have a separate native ownership/storage validator.
    // Their append path transfers elements rather than using ordinary COW copies.
    if matches!(
        item.value_type_ref(),
        ValueType::InvocationScopedNative { .. }
    ) {
        return Ok(());
    }
    if !super::objects::value_type_is_cloneable(package, unit, item.value_type_ref()) {
        return Err(failure(
            &unit.source,
            "T0135",
            "collection operation cannot implicitly copy non-Clone or unconstrained elements; use a concrete typed adapter",
            span,
        ));
    }
    Ok(())
}

fn collect_collection_reads(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    reads: &mut CollectionReads,
) -> Result<(), SemanticFailure> {
    if node.kind == SyntaxKind::ForStatement
        && let [target, collection, body] = node.children.as_slice()
        && infer_value_type(unit, collection, &unit.typed_bindings)?
            .is_some_and(|ty| implicitly_borrows_iteration(package, &ty))
    {
        reads
            .borrowed_places
            .insert(ungrouped_expression(collection).span);
        for name in &target.children {
            reads.implicit_targets.insert(name.span, body.span);
        }
    }
    if node.kind == SyntaxKind::UnaryExpression && !reads.implicit_targets.is_empty() {
        collect_explicit_item_borrow(unit, node, reads);
    }
    if node.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = node.children.as_slice()
        && let receiver = ungrouped_expression(receiver)
        && reads.candidate(unit, receiver)
        && let Some(ValueType::Object(identity)) =
            infer_receiver_value_type(unit, receiver, &unit.typed_bindings)?
        && object_field_type(unit, &identity, node_text(&unit.source, member), false).is_some()
    {
        reads.observed.insert(receiver.span);
    }
    if node.kind == SyntaxKind::CallExpression {
        reads.collect_call(package, unit, node)?;
    }
    for child in &node.children {
        collect_collection_reads(package, unit, child, reads)?;
    }
    Ok(())
}

fn collect_explicit_item_borrow(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    reads: &mut CollectionReads,
) {
    if !matches!(
        unary_operator_text(unit, node).as_deref(),
        Some("ref" | "mutable ref" | "shared ref")
    ) {
        return;
    }
    let Some(mut place) = node.children.last().map(ungrouped_expression) else {
        return;
    };
    while matches!(
        place.kind,
        SyntaxKind::MemberExpression | SyntaxKind::IndexExpression
    ) && let Some(receiver) = place.children.first()
    {
        place = ungrouped_expression(receiver);
    }
    if place.kind == SyntaxKind::Name && implicit_item_body(unit, place, reads).is_some() {
        reads.explicit_item_borrows.insert(place.span);
    }
}

fn validate_resource_iteration(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    collection: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    let Some(mut ty) = infer_value_type(unit, collection, &unit.typed_bindings)? else {
        return Ok(());
    };
    let borrowed = matches!(
        &ty,
        ValueType::Reference(_) | ValueType::MutableReference(_) | ValueType::SharedReference(_)
    ) || (collection.kind == SyntaxKind::UnaryExpression
        && matches!(
            unary_operator_text(unit, collection).as_deref(),
            Some("ref" | "mutable ref")
        ));
    while let ValueType::Reference(item)
    | ValueType::MutableReference(item)
    | ValueType::SharedReference(item) = ty
    {
        ty = item.value_type();
    }
    if collection_uses_unique_storage(package, &ty) {
        let is_map = matches!(ty, ValueType::Map(_, _) | ValueType::UnorderedMap(_, _));
        if is_map && borrowed {
            return Err(failure(
                &unit.source,
                "T0135",
                "resource maps do not support reference iteration; use borrowed indexing or iterate over `keys`",
                collection.span,
            ));
        }
        let operand = ungrouped_expression(collection);
        let explicit_move = operand.kind == SyntaxKind::UnaryExpression
            && unary_operator_text(unit, operand).as_deref() == Some("move");
        if !borrowed && (!implicitly_borrows_iteration(package, &ty) || explicit_move) {
            return Err(failure(
                &unit.source,
                "T0135",
                "resource collections cannot be iterated by value; use borrowed indexing or iterate over `keys` for a resource map",
                collection.span,
            ));
        }
    }
    Ok(())
}

fn validate_collection_copy_call(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    ty: &ValueType,
    member: &str,
    span: Span,
    statement_position: bool,
) -> Result<(), SemanticFailure> {
    let unique = collection_uses_unique_storage(package, ty);
    if unique && !statement_position && matches!(member, "append" | "set" | "clear") {
        return Err(failure(
            &unit.source,
            "T0135",
            "resource collection mutation must be a standalone statement because its result would copy the collection",
            span,
        ));
    }
    if unique
        && matches!(
            member,
            "get" | "get.checked" | "values" | "entries" | "iterator"
        )
    {
        return Err(failure(
            &unit.source,
            "T0135",
            "resource collection values cannot be copied; use borrowed indexing or reference iteration",
            span,
        ));
    }
    let copied = match (ty, member) {
        (
            ValueType::List(item),
            "get" | "get.checked" | "append" | "set" | "remove" | "clear" | "sort"
            | "sort.descending",
        )
        | (ValueType::Tuple(item, _), "get" | "get.checked")
        | (
            ValueType::Map(_, item) | ValueType::UnorderedMap(_, item),
            "get" | "get.checked" | "set" | "remove" | "remove.checked" | "clear" | "values"
            | "entries",
        ) => Some(item),
        _ => None,
    };
    if !unique && let Some(item) = copied {
        validate_item(package, unit, item, span)?;
    }
    Ok(())
}

fn validate_index_read(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    read: PlaceRead,
) -> Result<(), SemanticFailure> {
    let [receiver, selector] = node.children.as_slice() else {
        return Ok(());
    };
    if read == PlaceRead::Borrow {
        return Ok(());
    }
    let Some(ty) = infer_receiver_value_type(unit, receiver, &unit.typed_bindings)? else {
        return Ok(());
    };
    let unique = collection_uses_unique_storage(package, &ty);
    if read == PlaceRead::Observe {
        if super::ownership::observation_needs_guard(package, unit, receiver)
            && (!simple_read(selector) || contains_guarded_read(package, unit, selector))
            && (unique || !super::objects::value_type_is_cloneable(package, unit, &ty))
        {
            return Err(failure(
                &unit.source,
                "T0135",
                "cannot snapshot a non-copyable collection before an effectful guarded index; evaluate the index first",
                selector.span,
            ));
        }
        return Ok(());
    }
    let item = match &ty {
        ValueType::List(item)
        | ValueType::Tuple(item, _)
        | ValueType::Map(_, item)
        | ValueType::UnorderedMap(_, item) => item.value_type_ref(),
        _ => return Ok(()),
    };
    let message = if matches!(ty, ValueType::List(_))
        && value_type_contains_nonclone_foreign(unit, item)
    {
        "persistent list indexing cannot copy an item containing a non-Clone projected foreign value (`collections/consume-non-clone-foreign-items`)"
    } else if unique {
        "resource collection indexing cannot produce an owned value; use a field observation or borrow the item"
    } else if matches!(item, ValueType::TypeParameter(_))
        || matches!(item, ValueType::Object(_))
            && !super::objects::value_type_is_cloneable(package, unit, item)
    {
        "indexing cannot copy a non-Clone value or an unconstrained type parameter; borrow the item or read a copyable field"
    } else {
        return Ok(());
    };
    Err(failure(&unit.source, "T0135", message, node.span))
}

fn validate_copy_node(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    inherited: PlaceRead,
    write_place: bool,
    reads: &CollectionReads,
    statement_position: bool,
) -> Result<(), SemanticFailure> {
    if node.kind == SyntaxKind::ForTarget {
        return Ok(());
    }
    let read = match inherited {
        PlaceRead::Value if reads.borrowed_places.contains(&node.span) => PlaceRead::Borrow,
        PlaceRead::Value if reads.observes(unit, node.span) => PlaceRead::Observe,
        _ => inherited,
    };
    if node.kind == SyntaxKind::Name && !reads.implicit_targets.is_empty() {
        validate_implicit_item_read(unit, node, reads, write_place)?;
    }
    if node.kind == SyntaxKind::IndexExpression && !write_place {
        validate_index_read(package, unit, node, read)?;
    }
    if node.kind == SyntaxKind::MemberExpression && read == PlaceRead::Value && !write_place {
        validate_resource_field_snapshot(package, unit, node, reads)?;
    }
    if node.kind == SyntaxKind::ForStatement
        && let [target, collection, _] = node.children.as_slice()
        && target.kind == SyntaxKind::ForTarget
    {
        validate_resource_iteration(package, unit, collection)?;
    }
    if node.kind == SyntaxKind::CallExpression
        && let Some(callee) = node.children.first()
        && let Some((_, ty, member)) = collection_member_call(unit, callee, &unit.typed_bindings)?
    {
        validate_collection_copy_call(package, unit, &ty, &member, node.span, statement_position)?;
    }
    if node.kind == SyntaxKind::Assignment
        && let Some(target) = node.assignment_target().map(ungrouped_expression)
        && target.kind == SyntaxKind::IndexExpression
        && let Some(receiver) = target.children.first()
        && let Some(ty) = infer_receiver_value_type(unit, receiver, &unit.typed_bindings)?
    {
        let copied = match &ty {
            ValueType::List(item) | ValueType::Map(_, item) | ValueType::UnorderedMap(_, item) => {
                Some(item)
            }
            _ => None,
        };
        if let Some(item) = copied
            && !collection_uses_unique_storage(package, &ty)
        {
            validate_item(package, unit, item, target.span)?;
        }
    }
    for (index, child) in node.children.iter().enumerate() {
        let ref_operand = node.kind == SyntaxKind::UnaryExpression
            && matches!(
                unary_operator_text(unit, node).as_deref(),
                Some("ref" | "mutable ref")
            )
            && node
                .children
                .last()
                .is_some_and(|operand| operand.span == child.span);
        let receiver_place = index == 0
            && matches!(
                node.kind,
                SyntaxKind::GroupExpression
                    | SyntaxKind::IndexExpression
                    | SyntaxKind::MemberExpression
            );
        let assignment_target = (write_place && receiver_place)
            || node.kind == SyntaxKind::Assignment
                && node
                    .assignment_target()
                    .is_some_and(|target| target.span == child.span);
        validate_copy_node(
            package,
            unit,
            child,
            if ref_operand {
                PlaceRead::Borrow
            } else if receiver_place {
                read
            } else {
                PlaceRead::Value
            },
            assignment_target,
            reads,
            node.kind == SyntaxKind::Block
                || statement_position && node.kind == SyntaxKind::GroupExpression,
        )?;
    }
    Ok(())
}

fn validate_resource_field_snapshot(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    member: &SyntaxNode,
    reads: &CollectionReads,
) -> Result<(), SemanticFailure> {
    let mut root = member;
    while matches!(
        root.kind,
        SyntaxKind::IndexExpression | SyntaxKind::MemberExpression
    ) && let Some(receiver) = root.children.first()
    {
        root = ungrouped_expression(receiver);
    }
    if (implicit_item_body(unit, root, reads).is_some()
        || resource_indexed_place(package, unit, member))
        && let Some(ty) = infer_value_type(unit, member, &unit.typed_bindings)?
        && (!super::objects::value_type_is_cloneable(package, unit, &ty)
            || super::objects::application_is_resource_owning(package, &ty))
    {
        return Err(failure(
            &unit.source,
            "T0135",
            "resource field observation cannot produce an owned non-copyable value; borrow the field instead",
            member.span,
        ));
    }
    Ok(())
}

fn implicit_item_body(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    reads: &CollectionReads,
) -> Option<Span> {
    let key = span_key(node.span);
    // Sibling loops can reuse a storage slot without sharing a lender. A
    // reaching store supersedes the slot identity, even for an explicit loop.
    if let Some(origins) = unit.flow_read_bindings.get(&key) {
        return origins
            .iter()
            .find_map(|origin| reads.implicit_targets.get(origin).copied());
    }
    unit.flow_binding_ids
        .get(&key)
        .and_then(|id| reads.implicit_targets.get(id))
        .copied()
}

fn validate_implicit_item_read(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    reads: &CollectionReads,
    write_place: bool,
) -> Result<(), SemanticFailure> {
    let Some(body) = implicit_item_body(unit, node, reads) else {
        return Ok(());
    };
    // The implicit loan is observational. In particular, a name used as a
    // value must not silently become a stored reference to an iteration item.
    if write_place
        || node.span.start < body.start
        || node.span.end > body.end
        || !reads.observes(unit, node.span)
        || unit
            .functions_containing(node.span)
            .any(|function| function.span.start >= body.start)
        || reads.explicit_item_borrows.contains(&node.span)
    {
        return Err(failure(
            &unit.source,
            "T0135",
            "ordinary resource iteration only observes the item; this use requires an owned value or an explicit reference (`collections/consume-non-clone-foreign-items`)",
            node.span,
        ));
    }
    Ok(())
}
