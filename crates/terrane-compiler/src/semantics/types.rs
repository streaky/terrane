use super::prelude::*;

fn open_projected_associated_interface(unit: &SemanticUnit, value_type: &ValueType) -> bool {
    match value_type {
        ValueType::Object(identity) => {
            identity.application.is_none()
                && unit
                    .projected_interfaces_requiring_application
                    .contains(&identity.base())
        }
        ValueType::Optional(inner) => open_projected_associated_interface(unit, inner),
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
        | ValueType::Reference(item)
        | ValueType::SharedReference(item) => {
            open_projected_associated_interface(unit, item.value_type_ref())
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            open_projected_associated_interface(unit, key.value_type_ref())
                || open_projected_associated_interface(unit, value.value_type_ref())
        }
        ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) => {
            parameters.iter().any(|parameter| {
                open_projected_associated_interface(unit, parameter.value_type_ref())
            }) || open_projected_associated_interface(unit, result.value_type_ref())
        }
        _ => false,
    }
}

pub(super) fn unresolved_invocation_result() -> ValueType {
    ValueType::InvocationScopedNative {
        rust_type: "_".to_owned(),
        concrete: false,
        family: ObjectIdentity::new("/deps", "invocation-scoped-native"),
        lifetimes: Vec::new(),
        expression_scoped: false,
        region: None,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "binding analysis keeps destination selection and initialization validation together"
)]
pub(super) fn analyze_binding_node(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    bindings: &mut Vec<TypedBinding>,
    scope: Option<Span>,
) -> Result<(), SemanticFailure> {
    let scope = if node.children.iter().any(|child| {
        child.kind == SyntaxKind::DeclarationQualifier && node_text(&unit.source, child) == "global"
    }) {
        None
    } else {
        scope
    };
    if node.kind == SyntaxKind::Assignment
        && let [target, value] = node.children.as_slice()
        && let target = ungrouped_expression(target)
        && target.kind == SyntaxKind::StaticMemberExpression
        && let [receiver, member] = target.children.as_slice()
        && let Some(identity) = class_designator_identity(unit, receiver)
    {
        infer_value_type(unit, target, bindings)?;
        let Some(expected) =
            object_field_type(unit, &identity, node_text(&unit.source, member), true)
        else {
            return Err(failure(
                &unit.source,
                "T0072",
                format!(
                    "member `{}` is read-only and cannot be assigned",
                    node_text(&unit.source, member)
                ),
                member.span,
            ));
        };
        if let Some(actual) = super::expressions::infer_boundary_value_type(unit, value, bindings)?
        {
            validate_value_destination(
                unit,
                node_text(&unit.source, member),
                &expected,
                &actual,
                value,
                "T0077",
            )?;
        }
        return Ok(());
    }
    if node.kind == SyntaxKind::Assignment
        && let [target, value] = node.children.as_slice()
        && target.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = target.children.as_slice()
    {
        infer_member_value_type(unit, target, bindings)?;
        let expected = match infer_receiver_value_type(unit, receiver, bindings)? {
            Some(ValueType::Object(identity)) => {
                object_field_type(unit, &identity, node_text(&unit.source, member), false)
            }
            // Missing type information is not evidence of a read-only member.
            // Let binding inference settle and ordinary name resolution diagnose
            // an absent receiver before checking its destination contract.
            None => return Ok(()),
            _ => None,
        };
        let Some(expected) = expected else {
            return Err(failure(
                &unit.source,
                "T0072",
                format!(
                    "member `{}` is read-only and cannot be assigned",
                    node_text(&unit.source, member)
                ),
                member.span,
            ));
        };
        if let Some(actual) = super::expressions::infer_boundary_value_type(unit, value, bindings)?
        {
            validate_value_destination(
                unit,
                node_text(&unit.source, member),
                &expected,
                &actual,
                value,
                "T0077",
            )?;
        }
        return Ok(());
    }
    if node.kind == SyntaxKind::Assignment
        && let [target, value] = node.children.as_slice()
        && target.kind == SyntaxKind::IndexExpression
        && let [receiver, _] = target.children.as_slice()
        && let Some(receiver_type) = infer_receiver_value_type(unit, receiver, bindings)?
    {
        let expected = match receiver_type {
            ValueType::List(item) => Some(item.value_type()),
            ValueType::Map(_, value) | ValueType::UnorderedMap(_, value) => {
                Some(value.value_type())
            }
            ValueType::Tuple(_, _) => {
                return Err(failure(
                    &unit.source,
                    "T0048",
                    "tuple items are fixed at construction and cannot be replaced",
                    target.span,
                ));
            }
            other => {
                return Err(failure(
                    &unit.source,
                    "T0048",
                    format!("indexed assignment is not supported for `{other}`"),
                    target.span,
                ));
            }
        };
        let actual = super::expressions::infer_boundary_value_type(unit, value, bindings)?;
        if let (Some(expected), Some(actual)) = (expected, actual) {
            validate_value_destination(
                unit,
                "indexed assignment",
                &expected,
                &actual,
                value,
                "T0046",
            )?;
        }
        return Ok(());
    }
    let Some(name_node) = node
        .assignment_target()
        .filter(|child| child.kind == SyntaxKind::Name)
    else {
        return Ok(());
    };
    let name = node_text(&unit.source, name_node).to_owned();
    let declared = node
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::TypeExpression);
    if let Some(type_node) = declared {
        let aliases = visible_descriptor_aliases(
            &unit.descriptor_aliases,
            unit.source.id(),
            type_node.span.start,
        );
        validate_nested_scalar_union_storage(unit, type_node, &aliases)?;
    }
    let initializer = node.children.iter().rev().find(|child| {
        child.span != name_node.span
            && !matches!(
                child.kind,
                SyntaxKind::Visibility
                    | SyntaxKind::DeclarationQualifier
                    | SyntaxKind::TypeExpression
            )
    });
    if let Some(initializer) = initializer {
        validate_invocation_only_member_expression(unit, initializer, bindings)?;
    }

    if name != "_"
        && node.kind == SyntaxKind::Assignment
        && declared.is_none()
        && let Some(previous) = bindings
            .iter()
            .filter(|binding| {
                binding.name == name
                    && binding.is_visible_at(unit.source.id(), name_node.span.start)
            })
            .max_by_key(|binding| binding.visible_from)
        && let Some(initializer) = initializer
        && let Some(actual) =
            super::expressions::infer_boundary_value_type(unit, initializer, bindings)?
    {
        if previous.destination_arms.is_empty() {
            if let ValueType::Scalar(expected) = previous.value_type.clone() {
                if actual == ValueType::InlineRust {
                    return Err(failure(
                        &unit.source,
                        "T0002",
                        "inline Rust cannot reassign a scalar binding; declare a new typed binding instead",
                        initializer.span,
                    ));
                }
                validate_numeric_destination(
                    &unit.source,
                    &name,
                    expected,
                    actual,
                    initializer,
                    "T0002",
                )?;
            }
        } else if matches!(actual, ValueType::Union(_)) {
            validate_value_destination(
                unit,
                &name,
                &ValueType::Union(
                    previous
                        .destination_arms
                        .iter()
                        .copied()
                        .map(ValueType::Scalar)
                        .collect(),
                ),
                &actual,
                initializer,
                "T0002",
            )?;
        } else {
            select_union_candidates(
                &unit.source,
                initializer,
                actual,
                previous.destination_arms.clone(),
            )?;
        }
        return Ok(());
    }
    let mut declared_value = declared
        .map(|type_node| {
            let aliases = visible_descriptor_aliases(
                &unit.descriptor_aliases,
                unit.source.id(),
                type_node.span.start,
            );
            declared_value_type(unit, type_node, &aliases).or_else(|failure| {
                union_destination_candidates(unit, type_node)
                    .ok()
                    .and_then(|candidates| candidates.into_iter().next())
                    .map(ValueType::Scalar)
                    .ok_or(failure)
            })
        })
        .transpose()?;
    if declared_value
        .as_ref()
        .is_some_and(|value_type| open_projected_associated_interface(unit, value_type))
    {
        return Err(failure(
            &unit.source,
            "T0127",
            "a projected interface annotation requires all associated types to be closed",
            declared
                .expect("declared value type has a syntax node")
                .span,
        ));
    }
    if declared_value.is_none()
        && let Some(initializer) = initializer
        && let Some(identity) = empty_collection_identity(unit, initializer, bindings)
    {
        let collection = identity
            .strip_prefix("/core/collections::")
            .unwrap_or(identity);
        if collection == "entry" {
            return Err(failure(
                &unit.source,
                "T0045",
                "`entry` requires exactly a key and value",
                initializer.span,
            ));
        }
        if collection == "list"
            && initializer.kind == SyntaxKind::CallExpression
            && unit.containing_function(node.span).is_some_and(|contract| {
                matches!(
                    contract.return_type,
                    Some(ValueType::InvocationScopedNative { .. })
                )
            })
        {
            // A recursive producer can build its list before the element's
            // native representation is closed. Its writes are checked together.
            declared_value = Some(ValueType::List(ElementType::new(
                unresolved_invocation_result(),
            )));
        } else {
            let message = if matches!(collection, "map" | "unordered-map") {
                format!("an empty `{collection}` requires explicit key and value types")
            } else {
                format!("an empty `{collection}` requires an explicit item type")
            };
            return Err(failure(&unit.source, "T0043", message, initializer.span));
        }
    }
    if let Some(initializer) = initializer
        && initializer.kind == SyntaxKind::Name
        && collection_constructor_identity(unit, initializer, bindings).is_some_and(|identity| {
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
            initializer.span,
        ));
    }
    let inferred = initializer
        .map(|value| {
            if let Some(declared_value) = declared_value.clone()
                && contextual_collection_constructor_matches(unit, value, &declared_value, bindings)
            {
                validate_collection_constructor_value(
                    unit,
                    value,
                    &declared_value,
                    &name,
                    bindings,
                )?;
                super::collections::contextual_constructor_type(
                    unit,
                    value,
                    declared_value,
                    bindings,
                )
                .map(Some)
            } else if let (
                Some(
                    expected
                    @ (ValueType::Function(_, _, _) | ValueType::AsyncFunction(_, _, _, _)),
                ),
                SyntaxKind::Name,
            ) = (declared_value.as_ref(), value.kind)
                && let Some(contract) = super::analysis::resolved_function_contract(
                    unit,
                    node_text(&unit.source, value),
                    value.span.start,
                )
                && let Some(actual) = infer_value_type(unit, value, bindings)?
            {
                match super::generics::close_generic_callable_value(
                    unit,
                    contract,
                    &actual,
                    expected,
                    value.span.start,
                ) {
                    Ok(Some(closed)) => Ok(Some(closed)),
                    Err(()) => Err(failure(
                        &unit.source,
                        "T0012",
                        "generic callable type arguments do not satisfy their bounds",
                        value.span,
                    )),
                    Ok(None) => infer_value_type(unit, value, bindings),
                }
            } else {
                infer_value_type(unit, value, bindings)
            }
        })
        .transpose()?
        .flatten();
    if declared_value.is_none() && inferred == Some(ValueType::InlineRust) {
        return Err(failure(
            &unit.source,
            "T0006",
            "inline Rust values require a declared destination type; write `name T = rust`",
            initializer.expect("inferred value has an initializer").span,
        ));
    }
    let value_type = if let (Some(type_node), Some(declared_type)) =
        (declared, declared_value.clone())
    {
        let mut value_type = if let (ValueType::Object(declared), Some(ValueType::Object(actual))) =
            (&declared_type, &inferred)
            && declared.base() == actual.base()
            && declared.native_projection.is_none()
            && (declared.type_arguments.is_empty()
                || declared.type_arguments == actual.type_arguments)
            && (!actual.native_arguments.is_empty() || !actual.type_arguments.is_empty())
        {
            ValueType::Object(actual.clone())
        } else if matches!(declared_type, ValueType::Optional(_)) {
            declared_type
        } else if let (Some(inferred), Some(initializer), Ok(arms)) = (
            inferred.clone(),
            initializer,
            union_destination_candidates(unit, type_node),
        ) {
            if matches!(inferred, ValueType::Union(_)) {
                ValueType::Union(arms.into_iter().map(ValueType::Scalar).collect())
            } else {
                ValueType::Scalar(select_union_destination(
                    unit,
                    type_node,
                    initializer,
                    inferred,
                )?)
            }
        } else {
            declared_type
        };
        // A local callable keeps its borrowed storage ABI, but inferred
        // throws must not grant permissions before checking the declared bound.
        match (&mut value_type, &inferred) {
            (ValueType::Function(_, _, expected), Some(ValueType::Function(_, _, actual))) => {
                expected.borrowed_environment = actual.borrowed_environment;
            }
            (
                ValueType::AsyncFunction(_, _, transferability, expected),
                Some(ValueType::AsyncFunction(_, _, actual_transferability, actual)),
            ) => {
                expected.borrowed_environment = actual.borrowed_environment;
                if *actual_transferability == TaskTransferability::Local {
                    *transferability = TaskTransferability::Local;
                }
            }
            _ => {}
        }
        if let (Some(inferred), Some(initializer)) = (inferred.clone(), initializer) {
            let inferred =
                super::expressions::infer_boundary_value_type(unit, initializer, bindings)?
                    .filter(|value| matches!(value, ValueType::Union(_)))
                    .unwrap_or(inferred);
            validate_value_destination(unit, &name, &value_type, &inferred, initializer, "T0002")?;
            retain_native_origins(&mut value_type, &inferred);
        }
        inferred.as_ref().map_or(value_type.clone(), |actual| {
            merge_callable_destination_effects(value_type, actual)
        })
    } else if let Some(inferred) = inferred.clone() {
        inferred
    } else {
        return Ok(());
    };
    let destination_arms = if matches!(value_type, ValueType::Optional(_)) {
        Vec::new()
    } else {
        declared
            .and_then(|type_node| union_destination_candidates(unit, type_node).ok())
            .filter(|arms| arms.len() > 1)
            .unwrap_or_default()
    };
    let storage_type = (value_type == ValueType::Scalar(ScalarType::Int))
        .then(|| initializer.and_then(|value| small_int_storage(unit, value, inferred.clone())))
        .flatten();

    bindings.push(TypedBinding {
        name,
        span: node.span,
        visible_from: node.span.end,
        scope,
        value_type,
        destination_arms,
        storage_type,
        mutable: false,
    });
    Ok(())
}

pub(super) fn declared_value_type(
    unit: &SemanticUnit,
    type_node: &SyntaxNode,
    aliases: &BTreeMap<String, ScalarType>,
) -> Result<ValueType, SemanticFailure> {
    declared_value_type_with_visible_objects(unit, type_node, aliases, &BTreeMap::new())
}

pub(super) fn declared_value_type_with_visible_objects(
    unit: &SemanticUnit,
    type_node: &SyntaxNode,
    aliases: &BTreeMap<String, ScalarType>,
    visible_objects: &BTreeMap<String, ObjectIdentity>,
) -> Result<ValueType, SemanticFailure> {
    declared_value_type_with_source_interfaces(
        unit,
        type_node,
        aliases,
        visible_objects,
        &BTreeMap::new(),
    )
}

#[expect(
    clippy::too_many_lines,
    reason = "type-shape validation keeps all supported composite forms in one ordered match"
)]
pub(super) fn declared_value_type_with_source_interfaces(
    unit: &SemanticUnit,
    type_node: &SyntaxNode,
    aliases: &BTreeMap<String, ScalarType>,
    visible_objects: &BTreeMap<String, ObjectIdentity>,
    source_interfaces: &BTreeMap<ObjectIdentity, usize>,
) -> Result<ValueType, SemanticFailure> {
    if let Some(selected) = unit.selected_expression_types.get(&(
        type_node.span.file,
        type_node.span.start,
        type_node.span.end,
    )) {
        return Ok(selected.clone());
    }
    let resolve_nested = |node: &SyntaxNode| {
        declared_value_type_with_source_interfaces(
            unit,
            node,
            aliases,
            visible_objects,
            source_interfaces,
        )
    };
    let shape = if type_node.kind == SyntaxKind::TypeExpression {
        type_node.children.first().unwrap_or(type_node)
    } else {
        type_node
    };
    if shape.kind == SyntaxKind::PrefixType
        && let Some(inner) = shape.children.first()
    {
        if node_text(&unit.source, shape).split_whitespace().next() == Some("unsafe") {
            let resolved = resolve_nested(inner)?;
            let ValueType::Object(identity) = resolved else {
                return Err(failure(
                    &unit.source,
                    "T0131",
                    "`unsafe` type selection requires an unsafe interface",
                    shape.span,
                ));
            };
            let unsafe_identity = identity.with_safety(true);
            let exists = visible_objects
                .get(&format!("unsafe::{}", unsafe_identity.name))
                .is_some()
                || unit.descriptors.iter().any(|descriptor| {
                    descriptor.identity.namespace == unsafe_identity.namespace
                        && descriptor.identity.name == unsafe_identity.name
                        && descriptor.is_unsafe
                });
            if !exists {
                return Err(failure(
                    &unit.source,
                    "T0131",
                    format!(
                        "`{}` has no unsafe interface declaration",
                        unsafe_identity.name
                    ),
                    shape.span,
                ));
            }
            return Ok(ValueType::Object(unsafe_identity));
        }
        let inner = ElementType::new(resolve_nested(inner)?);
        let reference_kind = node_text(&unit.source, shape)
            .split_whitespace()
            .take(2)
            .collect::<Vec<_>>();
        return Ok(match reference_kind.as_slice() {
            ["shared", "ref"] => ValueType::SharedReference(inner),
            ["mutable", "ref"] => ValueType::MutableReference(inner),
            _ => ValueType::Reference(inner),
        });
    }
    if shape.kind == SyntaxKind::FunctionType {
        let function = shape;
        if function.children.iter().any(|child| {
            child.kind == SyntaxKind::DeclarationQualifier
                && node_text(&unit.source, child) == "unsafe"
        }) {
            return Err(failure(
                &unit.source,
                "T0130",
                "unsafe function types are unsupported because unsafe declarations are direct-call contracts",
                function.span,
            ));
        }
        let mut signature = function
            .children
            .iter()
            .filter(|child| child.kind == SyntaxKind::TypeExpression)
            .collect::<Vec<_>>();
        let Some(result) = signature.pop() else {
            return Err(failure(
                &unit.source,
                "T0001",
                "function type requires a result type",
                type_node.span,
            ));
        };
        let variadic = function
            .children
            .iter()
            .any(|child| child.kind == SyntaxKind::VariadicMarker);
        let parameter_count = signature.len();
        let parameters = signature
            .into_iter()
            .enumerate()
            .map(|(index, parameter)| {
                resolve_nested(parameter)
                    .map(ElementType::new)
                    .map(|element| {
                        if variadic && index + 1 == parameter_count {
                            CallableParameterType::variadic(element)
                        } else {
                            CallableParameterType::fixed(element)
                        }
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let result = ElementType::new(resolve_nested(result)?);
        let upper_bound = function
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::EffectClause)
            .and_then(|effect| effect.children.first())
            .map(resolve_nested)
            .transpose()?;
        let has_qualifier = |qualifier| {
            function.children.iter().any(|child| {
                child.kind == SyntaxKind::DeclarationQualifier
                    && node_text(&unit.source, child) == qualifier
            })
        };
        let written = if has_qualifier("consuming") {
            InvocationMode::Consuming
        } else if has_qualifier("mutable") {
            InvocationMode::Mutable
        } else {
            InvocationMode::Shared
        };
        let mut effects = CallableEffects {
            modes: CallableModes {
                written,
                exact: written,
            },
            upper_bound: upper_bound.clone().map(Box::new),
            escaping: BTreeSet::new(),
            borrowed_environment: false,
            async_result_lenders: None,
            async_writer_lenders: Vec::new(),
        };
        if let Some(bound) = &upper_bound {
            let throwable = ValueType::Object(ObjectIdentity::new("/core/errors", "throwable"));
            let native_error = matches!(
                bound,
                ValueType::Object(identity)
                    if unit.projected_error_objects.contains(&identity.base())
            );
            if !native_error && !value_types_compatible(&unit.descriptors, &throwable, bound) {
                return Err(failure(
                    &unit.source,
                    "T0027",
                    "callable `throws` upper bound must be a throwable object type",
                    type_node.span,
                ));
            }
            let ValueType::Object(identity) = bound else {
                unreachable!("throwable-compatible callable bound must be an object");
            };
            effects.escaping.insert(identity.qualified_base());
        }
        return Ok(if has_qualifier("async") {
            let transferability = if parameters
                .iter()
                .any(|parameter| super::has_explicit_loans(parameter.value_type_ref(), &|_| false))
            {
                TaskTransferability::Local
            } else {
                TaskTransferability::Transferable
            };
            ValueType::AsyncFunction(parameters, result, transferability, effects)
        } else {
            ValueType::Function(parameters, result, effects)
        });
    }
    if let Some(union) = type_node
        .children
        .first()
        .filter(|child| child.kind == SyntaxKind::UnionType)
    {
        let mut arms = Vec::new();
        for arm in &union.children {
            let value = resolve_nested(arm)?;
            if !arms.contains(&value) {
                arms.push(value);
            }
        }
        match arms.as_slice() {
            [ValueType::Scalar(ScalarType::None)] => {
                return Ok(ValueType::Scalar(ScalarType::None));
            }
            [inner, ValueType::Scalar(ScalarType::None)]
            | [ValueType::Scalar(ScalarType::None), inner] => {
                if matches!(
                    inner,
                    ValueType::Optional(_) | ValueType::Scalar(ScalarType::None)
                ) {
                    return Err(failure(
                        &unit.source,
                        "T0001",
                        "an optional type cannot contain `none` or another optional type",
                        union.span,
                    ));
                }
                return Ok(ValueType::Optional(Box::new(inner.clone())));
            }
            [only] => return Ok(only.clone()),
            [first, ..] if arms.iter().all(|arm| matches!(arm, ValueType::Scalar(_))) => {
                return Ok(first.clone());
            }
            _ => {}
        }
    }
    if shape.kind == SyntaxKind::GroupExpression
        && let Some(inner) = shape.children.first()
    {
        return resolve_nested(inner);
    }
    if shape.kind == SyntaxKind::AppliedType
        && let Some((base, arguments)) = shape.children.split_first()
    {
        let base_name = node_text(&unit.source, base).trim();
        if let [argument] = arguments {
            let construct = match base_name {
                "list" => Some(ValueType::List as fn(ElementType) -> ValueType),
                "tuple" => {
                    Some((|item| ValueType::Tuple(item, None)) as fn(ElementType) -> ValueType)
                }
                "set" => Some(ValueType::Set as fn(ElementType) -> ValueType),
                "unordered-set" => Some(ValueType::UnorderedSet as fn(ElementType) -> ValueType),
                "channel-sender" => Some(ValueType::ChannelSender as fn(ElementType) -> ValueType),
                "channel-receiver" => {
                    Some(ValueType::ChannelReceiver as fn(ElementType) -> ValueType)
                }
                "iterator" => Some(ValueType::Iterator as fn(ElementType) -> ValueType),
                "iteration-step" => Some(ValueType::IterationStep as fn(ElementType) -> ValueType),
                "async-iteration-step" => {
                    Some(ValueType::AsyncIterationStep as fn(ElementType) -> ValueType)
                }
                _ => None,
            };
            if let Some(construct) = construct {
                let item = ElementType::new(resolve_nested(argument)?);
                if matches!(base_name, "set" | "unordered-set")
                    && item.scalar().is_none()
                    && !(base_name == "set"
                        && item.value_type()
                            == ValueType::Object(ObjectIdentity::new(
                                "/core/process-signals",
                                "process-signal",
                            )))
                {
                    return Err(failure(
                        &unit.source,
                        "T0001",
                        format!("`{base_name}` requires a scalar item type"),
                        argument.span,
                    ));
                }
                return Ok(construct(item));
            }
        }
        if let [key_node, value_node] = arguments
            && let Some(construct) = match base_name {
                "map" => Some(ValueType::Map as fn(ElementType, ElementType) -> ValueType),
                "unordered-map" => {
                    Some(ValueType::UnorderedMap as fn(ElementType, ElementType) -> ValueType)
                }
                "entry" => Some(ValueType::Entry as fn(ElementType, ElementType) -> ValueType),
                _ => None,
            }
        {
            let key = ElementType::new(resolve_nested(key_node)?);
            if key.scalar().is_none() {
                return Err(failure(
                    &unit.source,
                    "T0001",
                    format!("`{base_name}` requires a scalar key type"),
                    key_node.span,
                ));
            }
            return Ok(construct(
                key,
                ElementType::new(resolve_nested(value_node)?),
            ));
        }
        let lexical_identity = lexical_scope_chain(unit, base.span.start).find_map(|scope| {
            scope.symbols.get(base_name).and_then(|symbols| {
                symbols.iter().rev().find_map(|symbol| {
                    matches!(
                        symbol.kind,
                        SymbolKind::Class
                            | SymbolKind::Interface
                            | SymbolKind::Trait
                            | SymbolKind::Enum
                    )
                    .then(|| ObjectIdentity::new(&symbol.namespace, &symbol.name))
                })
            })
        });
        let object_identity = lexical_identity
            .or_else(|| visible_objects.get(base_name).cloned())
            .or_else(|| {
                unit.descriptors
                    .iter()
                    .find(|object| object.builtin.is_none() && object.name == base_name)
                    .map(|object| object.identity.clone())
            });
        if let Some(identity) = object_identity {
            let descriptor = unit
                .descriptors
                .iter()
                .find(|descriptor| descriptor.identity == identity);
            let expected = descriptor
                .map(|descriptor| descriptor.generic_parameters.len())
                .or_else(|| source_interfaces.get(&identity).copied())
                .or_else(|| {
                    (identity.namespace == unit.namespace).then(|| {
                        unit.tree
                            .root
                            .children
                            .iter()
                            .find(|declaration| {
                                declaration_name(declaration, &unit.source).as_deref()
                                    == Some(identity.name.as_str())
                            })
                            .and_then(|declaration| {
                                declaration
                                    .children
                                    .iter()
                                    .find(|child| child.kind == SyntaxKind::TypeParameterList)
                            })
                            .map_or(0, |parameters| parameters.children.len())
                    })
                })
                .unwrap_or(0);
            if expected != 0 && arguments.len() != expected {
                return Err(failure(
                    &unit.source,
                    if identity.namespace.starts_with("/deps/") {
                        "T0117"
                    } else {
                        "T0001"
                    },
                    format!(
                        "`{base_name}` requires {expected} type arguments, found {}",
                        arguments.len()
                    ),
                    shape.span,
                ));
            }
            if unit
                .projected_interfaces_requiring_application
                .contains(&identity.base())
                && let [argument] = arguments
            {
                return Ok(ValueType::Object(
                    identity.with_application(resolve_nested(argument)?),
                ));
            }
            if !arguments.is_empty() && (expected != 0 || identity.namespace.starts_with("/deps/"))
            {
                let arguments = arguments
                    .iter()
                    .map(resolve_nested)
                    .collect::<Result<_, _>>()?;
                return Ok(ValueType::Object(identity.with_type_arguments(arguments)));
            }
            if let [argument] = arguments {
                return Ok(ValueType::Object(
                    identity.with_application(resolve_nested(argument)?),
                ));
            }
            return Ok(ValueType::Object(identity));
        }
    }
    let type_name = node_text(&unit.source, type_node).trim();
    let type_name = type_name
        .strip_prefix('(')
        .and_then(|value| value.strip_suffix(')'))
        .unwrap_or(type_name)
        .trim();
    if let Some(owner) = unit
        .tree
        .root
        .children
        .iter()
        .find(|declaration| {
            matches!(
                declaration.kind,
                SyntaxKind::ClassDeclaration | SyntaxKind::InterfaceDeclaration
            ) && declaration.span.start <= type_node.span.start
                && type_node.span.end <= declaration.span.end
        })
        .and_then(|declaration| declaration_name(declaration, &unit.source))
        && let Some(slot) = unit
            .descriptors
            .iter()
            .find(|descriptor| descriptor.name == owner)
            .and_then(|descriptor| {
                descriptor
                    .associated_types
                    .iter()
                    .find(|slot| slot.name == type_name)
            })
    {
        return Ok(slot
            .value_type
            .clone()
            .unwrap_or_else(|| ValueType::TypeParameter(slot.name.clone())));
    }
    if super::generics::lexical_type_parameter(unit, type_node.span.start, type_name) {
        return Ok(ValueType::TypeParameter(type_name.to_owned()));
    }
    let lexical_identity = lexical_scope_chain(unit, type_node.span.start).find_map(|scope| {
        scope.symbols.get(type_name).and_then(|symbols| {
            symbols.iter().rev().find_map(|symbol| {
                matches!(
                    symbol.kind,
                    SymbolKind::Class
                        | SymbolKind::Interface
                        | SymbolKind::Trait
                        | SymbolKind::Enum
                        | SymbolKind::ErrorObject
                )
                .then(|| ObjectIdentity::new(&symbol.namespace, &symbol.name))
            })
        })
    });
    let object_identity = lexical_identity
        .or_else(|| visible_objects.get(type_name).cloned())
        .or_else(|| {
            unit.descriptors
                .iter()
                .find(|object| object.builtin.is_none() && object.name == type_name)
                .map(|object| object.identity.clone())
        });
    if let Some(identity) = object_identity {
        return Ok(ValueType::Object(identity));
    }
    if let Some(name) = type_name.strip_prefix("host-projected-generic-") {
        return Ok(ValueType::ProjectedGeneric(name.to_owned()));
    }
    match type_name {
        "host-projected-associated" => return Ok(ValueType::ProjectedAssociated),
        "host-resource-handle" => return Ok(ValueType::PlatformStreamHandle),
        "host-filesystem-authority" => return Ok(ValueType::FilesystemAuthority),
        "host-temporary-path" => return Ok(ValueType::PlatformTemporaryPath),
        "host-platform-data-result" => return Ok(ValueType::PlatformDataResult),
        "host-platform-url-result" => return Ok(ValueType::PlatformUrlResult),
        "host-platform-capability" => return Ok(ValueType::PlatformCapability),
        "host-platform-resource-handle" => return Ok(ValueType::PlatformResourceHandle),
        "host-platform-result" => return Ok(ValueType::PlatformResult),
        "text-range" => return Ok(ValueType::TextRange),
        "host-regex-pattern" if unit.bundled => return Ok(ValueType::RegexPattern),
        "host-regex-captures" if unit.bundled => return Ok(ValueType::RegexCaptures),
        _ => {}
    }
    if type_name == "encoding" {
        return Ok(ValueType::Encoding);
    }
    parse_declared_value_type(type_name, aliases).ok_or_else(|| {
        failure(
            &unit.source,
            "T0001",
            format!("`{type_name}` does not resolve to a type descriptor"),
            type_node.span,
        )
    })
}

fn is_builtin_error_type(type_name: &str) -> bool {
    type_name == "throwable" || BUILTIN_ERROR_NAMES.contains(&type_name)
}

fn parse_single_argument_value_type(
    type_name: &str,
    aliases: &BTreeMap<String, ScalarType>,
) -> Option<ValueType> {
    for (constructor, construct) in [
        ("list of ", ValueType::List as fn(ElementType) -> ValueType),
        (
            "tuple of ",
            (|item| ValueType::Tuple(item, None)) as fn(ElementType) -> ValueType,
        ),
        ("set of ", ValueType::Set as fn(ElementType) -> ValueType),
        (
            "unordered-set of ",
            ValueType::UnorderedSet as fn(ElementType) -> ValueType,
        ),
        (
            "channel-sender of ",
            ValueType::ChannelSender as fn(ElementType) -> ValueType,
        ),
        (
            "channel-receiver of ",
            ValueType::ChannelReceiver as fn(ElementType) -> ValueType,
        ),
        (
            "iterator of ",
            ValueType::Iterator as fn(ElementType) -> ValueType,
        ),
        (
            "iteration-step of ",
            ValueType::IterationStep as fn(ElementType) -> ValueType,
        ),
    ] {
        if let Some(argument) = type_name.strip_prefix(constructor) {
            let item = ElementType::new(parse_declared_value_type(argument, aliases)?);
            if matches!(constructor, "set of " | "unordered-set of ") && item.scalar().is_none() {
                return None;
            }
            return Some(construct(item));
        }
    }
    None
}

pub(super) fn parse_declared_value_type(
    type_name: &str,
    aliases: &BTreeMap<String, ScalarType>,
) -> Option<ValueType> {
    let type_name = type_name.trim();
    if let Some(referent) = type_name.strip_prefix("mutable ref ") {
        return Some(ValueType::MutableReference(ElementType::new(
            parse_declared_value_type(referent, aliases)?,
        )));
    }
    if let Some(inner) = type_name
        .strip_prefix('(')
        .and_then(|type_name| type_name.strip_suffix(')'))
    {
        return parse_declared_value_type(inner, aliases);
    }
    if is_builtin_error_type(type_name) {
        return Some(ValueType::Object(ObjectIdentity::new(
            "/core/errors",
            type_name,
        )));
    }
    if let Some(scalar) = aliases
        .get(type_name)
        .copied()
        .or_else(|| ScalarType::from_source_name(type_name))
    {
        return Some(ValueType::Scalar(scalar));
    }
    for (constructor, construct) in [
        (
            "overflow-result of ",
            ValueType::OverflowResult as fn(ScalarType) -> ValueType,
        ),
        (
            "div-rem-result of ",
            ValueType::DivRemResult as fn(ScalarType) -> ValueType,
        ),
    ] {
        if let Some(argument) = type_name.strip_prefix(constructor)
            && let Some(scalar) = aliases
                .get(argument.trim())
                .copied()
                .or_else(|| ScalarType::from_source_name(argument.trim()))
        {
            return Some(construct(scalar));
        }
    }
    if type_name == "async-sink-outcome" {
        return Some(ValueType::AsyncSinkOutcome);
    }
    if let Some(argument) = type_name.strip_prefix("async-iteration-step of ") {
        return Some(ValueType::AsyncIterationStep(ElementType::new(
            parse_declared_value_type(argument, aliases)?,
        )));
    }
    if let Some(value_type) = parse_single_argument_value_type(type_name, aliases) {
        return Some(value_type);
    }
    for (constructor, construct) in [
        (
            "map of ",
            ValueType::Map as fn(ElementType, ElementType) -> ValueType,
        ),
        (
            "unordered-map of ",
            ValueType::UnorderedMap as fn(ElementType, ElementType) -> ValueType,
        ),
        (
            "entry of ",
            ValueType::Entry as fn(ElementType, ElementType) -> ValueType,
        ),
    ] {
        if let Some(arguments) = type_name.strip_prefix(constructor)
            && let Some((key, value)) = arguments.split_once(',')
        {
            let key = ElementType::new(parse_declared_value_type(key, aliases)?);
            key.scalar()?;
            let value = ElementType::new(parse_declared_value_type(value, aliases)?);
            return Some(construct(key, value));
        }
    }
    None
}

pub(super) fn validate_scalar_union_declaration(
    unit: &SemanticUnit,
    type_node: &SyntaxNode,
    aliases: &BTreeMap<String, ScalarType>,
) -> Result<(), SemanticFailure> {
    fn visit(
        unit: &SemanticUnit,
        node: &SyntaxNode,
        aliases: &BTreeMap<String, ScalarType>,
    ) -> Result<(), SemanticFailure> {
        if node.kind == SyntaxKind::UnionType {
            let mut arms = Vec::new();
            let mut scalar_only = true;
            for arm in &node.children {
                let name = node_text(&unit.source, arm).trim();
                match aliases
                    .get(name)
                    .copied()
                    .or_else(|| unit.descriptor_alias_at(name, arm.span.start))
                {
                    Some(value) => {
                        if !arms.contains(&value) {
                            arms.push(value);
                        }
                    }
                    None => scalar_only = false,
                }
            }
            if scalar_only
                && arms.len() > 1
                && !(arms.len() == 2 && arms.contains(&ScalarType::None))
            {
                return Err(failure(
                    &unit.source,
                    "T0012",
                    "heterogeneous scalar unions are supported only as local binding destinations",
                    node.span,
                ));
            }
        }
        for child in &node.children {
            visit(unit, child, aliases)?;
        }
        Ok(())
    }

    visit(unit, type_node, aliases)
}
pub(super) fn validate_nested_scalar_union_storage(
    unit: &SemanticUnit,
    type_node: &SyntaxNode,
    aliases: &BTreeMap<String, ScalarType>,
) -> Result<(), SemanticFailure> {
    fn visit(
        unit: &SemanticUnit,
        node: &SyntaxNode,
        top_level_union: Option<crate::Span>,
        aliases: &BTreeMap<String, ScalarType>,
    ) -> Result<(), SemanticFailure> {
        if node.kind == SyntaxKind::UnionType && Some(node.span) != top_level_union {
            validate_scalar_union_declaration(unit, node, aliases)?;
        }
        for child in &node.children {
            visit(unit, child, top_level_union, aliases)?;
        }
        Ok(())
    }
    let top_level_union = type_node
        .children
        .first()
        .filter(|child| child.kind == SyntaxKind::UnionType)
        .map(|union| union.span);
    visit(unit, type_node, top_level_union, aliases)
}

pub(super) fn union_destination_candidates(
    unit: &SemanticUnit,
    type_node: &SyntaxNode,
) -> Result<Vec<ScalarType>, SemanticFailure> {
    let Some(union) = type_node
        .children
        .first()
        .filter(|child| child.kind == SyntaxKind::UnionType)
    else {
        return Err(failure(
            &unit.source,
            "T0001",
            format!(
                "`{}` does not resolve to a scalar type descriptor",
                node_text(&unit.source, type_node).trim()
            ),
            type_node.span,
        ));
    };
    let mut candidates = Vec::new();
    for arm in &union.children {
        let name = node_text(&unit.source, arm).trim();
        let candidate = unit
            .descriptor_alias_at(name, arm.span.start)
            .ok_or_else(|| {
                failure(
                    &unit.source,
                    "T0001",
                    format!("`{name}` does not resolve to a scalar type descriptor"),
                    arm.span,
                )
            })?;
        if !candidates.contains(&candidate) {
            candidates.push(candidate);
        }
    }
    Ok(candidates)
}

pub(super) fn select_union_destination(
    unit: &SemanticUnit,
    type_node: &SyntaxNode,
    value: &SyntaxNode,
    actual: ValueType,
) -> Result<ScalarType, SemanticFailure> {
    select_union_candidates(
        &unit.source,
        value,
        actual,
        union_destination_candidates(unit, type_node)?,
    )
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "union selection owns the inferred recursive value type for complete matching"
)]
pub(super) fn select_union_candidates(
    source: &SourceFile,
    value: &SyntaxNode,
    actual: ValueType,
    candidates: Vec<ScalarType>,
) -> Result<ScalarType, SemanticFailure> {
    let is_constant = candidates
        .iter()
        .any(|candidate| contextual_constant(source, value, *candidate).is_some());
    if !is_constant
        && let ValueType::Scalar(actual) = actual
        && candidates.contains(&actual)
    {
        return Ok(actual);
    }
    let admitted = candidates
        .into_iter()
        .filter(|candidate| {
            if let Some(result) = contextual_constant(source, value, *candidate) {
                return result.is_ok();
            }
            matches!(actual, ValueType::Scalar(actual) if is_numeric(actual) && is_numeric(*candidate))
        })
        .collect::<Vec<_>>();
    match admitted.as_slice() {
        [candidate] => Ok(*candidate),
        [] => Err(failure(
            source,
            "T0002",
            "value is not admitted by any union destination arm",
            value.span,
        )),
        candidates => Err(failure(
            source,
            "T0002",
            format!(
                "numeric destination is ambiguous between {}",
                candidates
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            value.span,
        )),
    }
}

pub(super) fn validate_numeric_destination(
    source: &SourceFile,
    name: &str,
    expected: ScalarType,
    actual: ValueType,
    value: &SyntaxNode,
    mismatch_code: &'static str,
) -> Result<(), SemanticFailure> {
    let ValueType::Scalar(actual) = actual else {
        return Err(failure(
            source,
            mismatch_code,
            destination_mismatch_message(mismatch_code, name, expected, actual),
            value.span,
        ));
    };
    if is_numeric(expected)
        && let Some(constant) = contextual_constant(source, value, expected)
    {
        constant?;
        return Ok(());
    }
    if actual == expected {
        return Ok(());
    }
    if is_numeric(actual) && is_numeric(expected) {
        return Ok(());
    }
    Err(failure(
        source,
        mismatch_code,
        destination_mismatch_message(mismatch_code, name, expected, ValueType::Scalar(actual)),
        value.span,
    ))
}

pub(super) fn diagnostic_object_identity(
    objects: &[DescriptorContract],
    identity: &ObjectIdentity,
) -> String {
    let identities = objects
        .iter()
        .filter(|object| object.identity.name == identity.name)
        .map(|object| &object.identity)
        .collect::<BTreeSet<_>>();
    if identities.len() > 1 {
        identity.qualified()
    } else {
        identity.to_string()
    }
}

pub(super) fn diagnostic_value_type(
    objects: &[DescriptorContract],
    value_type: &ValueType,
) -> String {
    let nested = |item: &ElementType| diagnostic_value_type(objects, &item.value_type());
    match value_type {
        ValueType::Optional(inner) => {
            let inner = diagnostic_value_type(objects, inner);
            if matches!(value_type, ValueType::Optional(inner) if matches!(inner.as_ref(), ValueType::Reference(_) | ValueType::SharedReference(_)))
            {
                format!("({inner})|none")
            } else {
                format!("{inner}|none")
            }
        }
        ValueType::Object(identity) => diagnostic_object_identity(objects, identity),
        ValueType::Iterator(item) => format!("iterator of {}", nested(item)),
        ValueType::IterationStep(item) => format!("iteration-step of {}", nested(item)),
        ValueType::IterationEnd => "iteration-step.end".to_owned(),
        ValueType::AsyncIterationStep(item) => {
            format!("async-iteration-step of {}", nested(item))
        }
        ValueType::List(item) => format!("list of {}", nested(item)),
        ValueType::Map(key, value) => format!("map of {}, {}", nested(key), nested(value)),
        ValueType::Set(item) => format!("set of {}", nested(item)),
        ValueType::Tuple(item, Some(length)) => {
            format!("tuple of {} (length {length})", nested(item))
        }
        ValueType::Tuple(item, None) => format!("tuple of {} (unknown length)", nested(item)),
        ValueType::Entry(key, value) => format!("entry of {}, {}", nested(key), nested(value)),
        ValueType::UnorderedMap(key, value) => {
            format!("unordered-map of {}, {}", nested(key), nested(value))
        }
        ValueType::UnorderedSet(item) => format!("unordered-set of {}", nested(item)),
        ValueType::Function(parameters, result, effects)
        | ValueType::AsyncFunction(parameters, result, _, effects) => {
            let asynchronous = if matches!(value_type, ValueType::AsyncFunction(..)) {
                "async "
            } else {
                ""
            };
            let prefix = format!(
                "{}{asynchronous}function",
                effects.modes.written.source_prefix()
            );
            let parameters = parameters
                .iter()
                .map(|parameter| nested(&parameter.element_type()))
                .collect::<Vec<_>>()
                .join(", ");
            let from = if parameters.is_empty() {
                String::new()
            } else {
                format!(" from {parameters}")
            };
            let throws = effects.upper_bound.as_deref().map_or_else(
                || {
                    if effects.escaping.is_empty() {
                        String::new()
                    } else {
                        let identities = effects
                            .escaping
                            .iter()
                            .map(|identity| {
                                throwable_identity_type(identity).map_or_else(
                                    || identity.clone(),
                                    |identity| diagnostic_value_type(objects, &identity),
                                )
                            })
                            .collect::<Vec<_>>()
                            .join(" | ");
                        format!(" throws {identities}")
                    }
                },
                |bound| format!(" throws {}", diagnostic_value_type(objects, bound)),
            );
            let captures = if effects.borrowed_environment {
                " (captures borrowed references)"
            } else {
                ""
            };
            let future = if matches!(
                value_type,
                ValueType::AsyncFunction(_, _, TaskTransferability::Local, _)
            ) {
                " (executor-local future)"
            } else {
                ""
            };
            format!(
                "{prefix}{from} to {}{throws}{captures}{future}",
                nested(result)
            )
        }
        ValueType::Task(result, _) => format!("task of {}", nested(result)),
        ValueType::ScopedTask(result, _) => format!("scoped task of {}", nested(result)),
        ValueType::TaskOutcome(result) => format!("task-outcome of {}", nested(result)),
        ValueType::TaskGroup(result) => format!("task-group of {}", nested(result)),
        ValueType::Reference(item) => format!("ref {}", nested(item)),
        ValueType::MutableReference(item) => format!("mutable ref {}", nested(item)),
        ValueType::SharedReference(item) => format!("shared ref {}", nested(item)),
        _ => value_type.to_string(),
    }
}
/// Preserve inferred native lifetime metadata after destination compatibility
/// succeeds; written native names alone may denote a static projection alias.
pub(super) fn retain_native_origins(expected: &mut ValueType, actual: &ValueType) {
    match (expected, actual) {
        (
            expected @ (ValueType::Object(_) | ValueType::InvocationScopedNative { .. }),
            actual @ ValueType::InvocationScopedNative { .. },
        ) => {
            expected.clone_from(actual);
        }
        (ValueType::Optional(expected), ValueType::Optional(actual)) => {
            retain_native_origins(expected, actual);
        }
        (ValueType::Optional(expected), actual) => retain_native_origins(expected, actual),
        (ValueType::List(expected), ValueType::List(actual))
        | (ValueType::Tuple(expected, _), ValueType::Tuple(actual, _))
        | (ValueType::Set(expected), ValueType::Set(actual))
        | (ValueType::UnorderedSet(expected), ValueType::UnorderedSet(actual))
        | (ValueType::Reference(expected), ValueType::Reference(actual))
        | (ValueType::MutableReference(expected), ValueType::MutableReference(actual))
        | (ValueType::SharedReference(expected), ValueType::SharedReference(actual)) => {
            retain_native_origins(expected.value_type_mut(), actual.value_type_ref());
        }
        (
            ValueType::Map(expected_key, expected_value),
            ValueType::Map(actual_key, actual_value),
        )
        | (
            ValueType::UnorderedMap(expected_key, expected_value),
            ValueType::UnorderedMap(actual_key, actual_value),
        )
        | (
            ValueType::Entry(expected_key, expected_value),
            ValueType::Entry(actual_key, actual_value),
        ) => {
            retain_native_origins(expected_key.value_type_mut(), actual_key.value_type_ref());
            retain_native_origins(
                expected_value.value_type_mut(),
                actual_value.value_type_ref(),
            );
        }
        _ => {}
    }
}

fn merge_callable_destination_effects(expected: ValueType, actual: &ValueType) -> ValueType {
    match (expected, actual) {
        (
            ValueType::Function(parameters, result, mut effects),
            ValueType::Function(_, _, actual_effects),
        ) => {
            effects.escaping.clone_from(&actual_effects.escaping);
            effects.modes.exact = actual_effects.modes.exact;
            effects.borrowed_environment = actual_effects.borrowed_environment;
            ValueType::Function(parameters, result, effects)
        }
        (
            ValueType::AsyncFunction(parameters, result, transferability, mut effects),
            ValueType::AsyncFunction(_, _, _, actual_effects),
        ) => {
            effects.escaping.clone_from(&actual_effects.escaping);
            effects.modes.exact = actual_effects.modes.exact;
            effects.borrowed_environment = actual_effects.borrowed_environment;
            effects
                .async_result_lenders
                .clone_from(&actual_effects.async_result_lenders);
            effects
                .async_writer_lenders
                .clone_from(&actual_effects.async_writer_lenders);
            ValueType::AsyncFunction(parameters, result, transferability, effects)
        }
        (expected, _) => expected,
    }
}

fn throwable_identity_type(identity: &str) -> Option<ValueType> {
    let (namespace, name) = identity.rsplit_once("::")?;
    Some(ValueType::Object(ObjectIdentity::new(namespace, name)))
}

fn callable_effects_compatible(
    objects: &[DescriptorContract],
    expected: &CallableEffects,
    actual: &CallableEffects,
) -> bool {
    // An owning, copyable callable slot cannot retain a lexically borrowed,
    // noncopyable environment. Local initializers retain their actual ABI above.
    if actual.borrowed_environment && !expected.borrowed_environment {
        return false;
    }
    // Every inferred escaping identity is a throwable, even when an opaque native
    // error has not been imported as a value type into this unit.
    if matches!(
        expected.upper_bound.as_deref(),
        Some(ValueType::Object(identity))
            if identity.namespace == "/core/errors" && identity.name == "throwable"
    ) || expected.escaping.contains("/core/errors::throwable")
    {
        return true;
    }
    let accepts = |actual: &ValueType| {
        expected
            .upper_bound
            .as_deref()
            .is_some_and(|bound| value_types_compatible(objects, bound, actual))
            || expected.escaping.iter().any(|bound| {
                throwable_identity_type(bound)
                    .is_some_and(|bound| value_types_compatible(objects, &bound, actual))
            })
    };
    if let Some(actual) = actual.upper_bound.as_deref() {
        return accepts(actual);
    }
    actual
        .escaping
        .iter()
        .all(|identity| throwable_identity_type(identity).is_some_and(|actual| accepts(&actual)))
}

#[expect(
    clippy::too_many_lines,
    reason = "destination compatibility and native lifetime mismatch diagnostics share one ordered validation path"
)]
pub(super) fn validate_value_destination(
    unit: &SemanticUnit,
    name: &str,
    expected: &ValueType,
    actual: &ValueType,
    value: &SyntaxNode,
    mismatch_code: &'static str,
) -> Result<(), SemanticFailure> {
    let source = &unit.source;
    let mut destination = expected;
    let mut supplied = actual;
    while let ValueType::Optional(inner) = destination {
        if supplied == &ValueType::Scalar(ScalarType::None) {
            return Ok(());
        }
        destination = inner;
        if let ValueType::Optional(inner) = supplied {
            supplied = inner;
        }
    }
    if let (ValueType::AsyncFunction(_, _, _, expected), ValueType::AsyncFunction(_, _, _, actual)) =
        (destination, supplied)
        && actual
            .async_result_lenders
            .as_ref()
            .is_some_and(|lenders| !lenders.is_empty())
        && expected.modes.written != InvocationMode::Shared
    {
        return Err(failure(
            source,
            "T0150",
            "async callable values that return a parameter loan require shared invocation",
            value.span,
        ));
    }
    if supplied == &ValueType::InlineRust
        || matches!(destination, ValueType::ProjectedGeneric(_))
        || matches!(supplied, ValueType::ProjectedGeneric(_))
    {
        return Ok(());
    }
    if let ValueType::Scalar(expected) = destination {
        let actual = match supplied {
            ValueType::Reference(inner)
            | ValueType::MutableReference(inner)
            | ValueType::SharedReference(inner)
                if inner.value_type_ref() == &ValueType::Scalar(*expected) =>
            {
                inner.value_type()
            }
            actual => actual.clone(),
        };
        return validate_numeric_destination(source, name, *expected, actual, value, mismatch_code);
    }
    if native_mutating_callable_destination(destination, supplied) {
        return Err(failure(
            source,
            "T0140",
            format!(
                "native-mutating callable cannot enter `{name}`: function-typed storage requires shared native references"
            ),
            value.span,
        ));
    }
    if value_types_compatible(&unit.descriptors, destination, supplied) {
        super::objects::record_class_upcast(unit, destination, supplied);
        return Ok(());
    }
    if let (
        ValueType::InvocationScopedNative {
            family: expected_family,
            rust_type: expected_rust,
            lifetimes: expected_lifetimes,
            region: expected_region,
            ..
        },
        ValueType::InvocationScopedNative {
            family: actual_family,
            rust_type: actual_rust,
            lifetimes: actual_lifetimes,
            region: actual_region,
            ..
        },
    ) = (destination, supplied)
        && expected_family == actual_family
        && (expected_rust != actual_rust
            || expected_lifetimes != actual_lifetimes
            || expected_region != actual_region)
    {
        return Err(failure(
            source,
            "T0119",
            format!(
                "cannot replace `{name}` with a native value using an incompatible lifetime or region representation: existing `{expected_rust}` ({expected_lifetimes:?}, region {expected_region:?}), supplied `{actual_rust}` ({actual_lifetimes:?}, region {actual_region:?}); bind the helper result to a new local instead"
            ),
            value.span,
        ));
    }
    if let (
        ValueType::InvocationScopedNative {
            family,
            rust_type,
            lifetimes,
            region,
            ..
        },
        ValueType::Object(actual),
    ) = (destination, supplied)
        && family.namespace == actual.namespace
        && family.name == actual.name
    {
        return Err(failure(
            source,
            "T0119",
            format!(
                "cannot replace `{name}`: existing native `{rust_type}` (lifetimes {lifetimes:?}, region {region:?}) and helper result `{}` have incompatible scoped lifetime representations; bind the helper result to a new local instead",
                actual.name
            ),
            value.span,
        ));
    }
    Err(failure(
        source,
        mismatch_code,
        format!(
            "`{name}` requires `{}`, found `{}`",
            diagnostic_value_type(&unit.descriptors, expected),
            diagnostic_value_type(&unit.descriptors, actual)
        ),
        value.span,
    ))
}

pub(super) fn validate_inferred_collection_storage(
    source: &SourceFile,
    inferred: &ValueType,
    value: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    if native_mutating_callable_destination(inferred, inferred) {
        return Err(failure(
            source,
            "T0140",
            "native-mutating callable cannot enter `collection`: function-typed storage requires shared native references",
            value.span,
        ));
    }
    Ok(())
}

fn native_mutating_callable_destination(expected: &ValueType, actual: &ValueType) -> bool {
    match (expected, actual) {
        (
            ValueType::Function(expected, expected_result, _),
            ValueType::Function(actual, actual_result, _),
        )
        | (
            ValueType::AsyncFunction(expected, expected_result, _, _),
            ValueType::AsyncFunction(actual, actual_result, _, _),
        ) => {
            expected.iter().zip(actual).any(|(expected, actual)| {
                actual.requires_mutable_reference
                    && matches!(expected.value_type_ref(), ValueType::Reference(_))
                    || native_mutating_callable_destination(
                        expected.value_type_ref(),
                        actual.value_type_ref(),
                    )
            }) || native_mutating_callable_destination(
                expected_result.value_type_ref(),
                actual_result.value_type_ref(),
            )
        }
        (ValueType::Optional(expected), ValueType::Optional(actual)) => {
            native_mutating_callable_destination(expected, actual)
        }
        (ValueType::List(expected), ValueType::List(actual))
        | (ValueType::Set(expected), ValueType::Set(actual))
        | (ValueType::UnorderedSet(expected), ValueType::UnorderedSet(actual))
        | (ValueType::Tuple(expected, _), ValueType::Tuple(actual, _)) => {
            native_mutating_callable_destination(expected.value_type_ref(), actual.value_type_ref())
        }
        (
            ValueType::Map(expected_key, expected_value),
            ValueType::Map(actual_key, actual_value),
        )
        | (
            ValueType::Entry(expected_key, expected_value),
            ValueType::Entry(actual_key, actual_value),
        )
        | (
            ValueType::UnorderedMap(expected_key, expected_value),
            ValueType::UnorderedMap(actual_key, actual_value),
        ) => {
            native_mutating_callable_destination(
                expected_key.value_type_ref(),
                actual_key.value_type_ref(),
            ) || native_mutating_callable_destination(
                expected_value.value_type_ref(),
                actual_value.value_type_ref(),
            )
        }
        _ => false,
    }
}

fn callable_types_compatible(
    objects: &[DescriptorContract],
    expected_parameters: &[CallableParameterType],
    expected_result: &ElementType,
    expected_effects: &CallableEffects,
    actual_parameters: &[CallableParameterType],
    actual_result: &ElementType,
    actual_effects: &CallableEffects,
) -> bool {
    expected_effects
        .modes
        .written
        .accepts(actual_effects.modes.written)
        && expected_parameters.len() == actual_parameters.len()
        && expected_parameters
            .iter()
            .zip(actual_parameters)
            .all(|(expected, actual)| {
                expected.is_variadic() == actual.is_variadic()
                    && value_types_compatible(
                        objects,
                        expected.value_type_ref(),
                        actual.value_type_ref(),
                    )
            })
        && value_types_compatible(
            &[],
            expected_result.value_type_ref(),
            actual_result.value_type_ref(),
        )
        && callable_effects_compatible(objects, expected_effects, actual_effects)
}

pub(super) fn object_types_compatible(
    objects: &[DescriptorContract],
    expected: &ObjectIdentity,
    actual: &ObjectIdentity,
) -> bool {
    let same_applied_nominal = |left: &ObjectIdentity, right: &ObjectIdentity| {
        left.is_unsafe == right.is_unsafe
            && match (&left.native_projection, &right.native_projection) {
                (Some(left), Some(right)) => left == right,
                (None, None) => {
                    left.namespace == right.namespace
                        && left.name == right.name
                        && left.application == right.application
                        && left.type_arguments.len() == right.type_arguments.len()
                        && left
                            .type_arguments
                            .iter()
                            .zip(&right.type_arguments)
                            .all(|(left, right)| reference_storage_types_equal(left, right))
                        && left.native_arguments == right.native_arguments
                }
                (Some(_), None) | (None, Some(_)) => {
                    left.namespace == right.namespace
                        && left.name == right.name
                        && left.application == right.application
                        && reconcile_projected_native_arguments(left, right)
                }
            }
    };
    if same_applied_nominal(expected, actual)
        || (expected == &ObjectIdentity::new("/core/errors", "throwable")
            && actual.namespace == "/core/errors"
            && is_builtin_error_type(&actual.name))
    {
        return true;
    }
    // Prefer an exact applied contract (including projected interfaces); authored generic
    // applications otherwise use their declaration's nominal conformance.
    let descriptor_for = |identity: &ObjectIdentity| {
        let mut declaration = None;
        for object in objects {
            if &object.identity == identity {
                return Some(object);
            }
            if object.identity.type_arguments.is_empty()
                && object.identity.namespace == identity.namespace
                && object.identity.name == identity.name
                && object.identity.is_unsafe == identity.is_unsafe
            {
                declaration = Some(object);
            }
        }
        declaration
    };
    let mut pending = vec![actual.clone()];
    let mut visited = BTreeSet::new();
    while let Some(identity) = pending.pop() {
        if !visited.insert(identity.clone()) {
            continue;
        }
        let Some(object) = descriptor_for(&identity) else {
            continue;
        };
        let substitutions = object
            .generic_parameters
            .iter()
            .zip(&identity.type_arguments)
            .map(|(parameter, argument)| (parameter.name.clone(), argument.clone()))
            .collect();
        for relation in object.interfaces.iter().chain(object.base.iter()) {
            let ValueType::Object(applied) =
                substitute_value_type(&ValueType::Object(relation.clone()), &substitutions)
            else {
                unreachable!("nominal substitution retains nominal identity")
            };
            if same_applied_nominal(expected, &applied) {
                return true;
            }
            pending.push(applied);
        }
    }
    false
}

fn canonicalize_scoped_native_families(package: &SemanticPackage, value_type: &mut ValueType) {
    match value_type {
        ValueType::InvocationScopedNative { family, .. } => {
            let mut canonical = ValueType::Object(family.clone());
            super::objects::canonicalize_native_value_type(package, &mut canonical);
            if let ValueType::Object(canonical) = canonical {
                *family = canonical;
            }
        }
        ValueType::Optional(inner) => {
            canonicalize_scoped_native_families(package, inner);
        }
        ValueType::Reference(inner)
        | ValueType::MutableReference(inner)
        | ValueType::SharedReference(inner)
        | ValueType::List(inner)
        | ValueType::Set(inner)
        | ValueType::UnorderedSet(inner)
        | ValueType::Iterator(inner)
        | ValueType::IterationStep(inner)
        | ValueType::AsyncIterationStep(inner)
        | ValueType::Tuple(inner, _)
        | ValueType::Task(inner, _)
        | ValueType::ScopedTask(inner, _)
        | ValueType::TaskOutcome(inner)
        | ValueType::TaskGroup(inner)
        | ValueType::ChannelPair(inner)
        | ValueType::ChannelSender(inner)
        | ValueType::ChannelReceiver(inner)
        | ValueType::ChannelSendOutcome(inner)
        | ValueType::ChannelReceiveOutcome(inner)
        | ValueType::DocumentDecodeOutcome(inner) => {
            canonicalize_scoped_native_families(package, inner.value_type_mut());
        }
        ValueType::Map(key, value)
        | ValueType::UnorderedMap(key, value)
        | ValueType::Entry(key, value) => {
            canonicalize_scoped_native_families(package, key.value_type_mut());
            canonicalize_scoped_native_families(package, value.value_type_mut());
        }
        ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) => {
            for parameter in parameters {
                canonicalize_scoped_native_families(package, parameter.value_type_mut());
            }
            canonicalize_scoped_native_families(package, result.value_type_mut());
        }
        _ => {}
    }
}

/// Loan classification permits native aliases/provenance of the same storage,
/// not the owned-value inheritance or container conversions used at assignments.
pub(crate) fn reference_target_types_equal(
    package: &SemanticPackage,
    expected: &ValueType,
    actual: &ValueType,
) -> bool {
    if expected == actual {
        return true;
    }
    let mut expected = expected.clone();
    let mut actual = actual.clone();
    super::objects::canonicalize_native_value_type(package, &mut expected);
    super::objects::canonicalize_native_value_type(package, &mut actual);
    canonicalize_scoped_native_families(package, &mut expected);
    canonicalize_scoped_native_families(package, &mut actual);
    reference_storage_types_equal(&expected, &actual)
}

pub(super) fn reference_storage_types_equal(expected: &ValueType, actual: &ValueType) -> bool {
    if expected == actual {
        return true;
    }
    match (expected, actual) {
        (
            ValueType::Object(expected)
            | ValueType::InvocationScopedNative {
                family: expected, ..
            },
            ValueType::Object(actual) | ValueType::InvocationScopedNative { family: actual, .. },
        ) => object_types_compatible(&[], expected, actual),
        (ValueType::Optional(expected), ValueType::Optional(actual)) => {
            reference_storage_types_equal(expected, actual)
        }
        (ValueType::List(expected), ValueType::List(actual))
        | (ValueType::Set(expected), ValueType::Set(actual))
        | (ValueType::Iterator(expected), ValueType::Iterator(actual))
        | (ValueType::IterationStep(expected), ValueType::IterationStep(actual))
        | (ValueType::AsyncIterationStep(expected), ValueType::AsyncIterationStep(actual))
        | (ValueType::UnorderedSet(expected), ValueType::UnorderedSet(actual))
        | (ValueType::Reference(expected), ValueType::Reference(actual))
        | (ValueType::MutableReference(expected), ValueType::MutableReference(actual))
        | (ValueType::SharedReference(expected), ValueType::SharedReference(actual)) => {
            reference_storage_types_equal(expected.value_type_ref(), actual.value_type_ref())
        }
        (
            ValueType::Map(expected_key, expected_value),
            ValueType::Map(actual_key, actual_value),
        )
        | (
            ValueType::UnorderedMap(expected_key, expected_value),
            ValueType::UnorderedMap(actual_key, actual_value),
        )
        | (
            ValueType::Entry(expected_key, expected_value),
            ValueType::Entry(actual_key, actual_value),
        ) => {
            reference_storage_types_equal(
                expected_key.value_type_ref(),
                actual_key.value_type_ref(),
            ) && reference_storage_types_equal(
                expected_value.value_type_ref(),
                actual_value.value_type_ref(),
            )
        }
        (ValueType::Tuple(expected, expected_len), ValueType::Tuple(actual, actual_len)) => {
            expected_len == actual_len
                && reference_storage_types_equal(expected.value_type_ref(), actual.value_type_ref())
        }
        (
            ValueType::Task(expected, expected_transfer),
            ValueType::Task(actual, actual_transfer),
        )
        | (
            ValueType::ScopedTask(expected, expected_transfer),
            ValueType::ScopedTask(actual, actual_transfer),
        ) => {
            expected_transfer == actual_transfer
                && reference_storage_types_equal(expected.value_type_ref(), actual.value_type_ref())
        }
        _ => false,
    }
}

pub(super) fn reconcile_projected_native_arguments(
    left: &ObjectIdentity,
    right: &ObjectIdentity,
) -> bool {
    let positions_match = |owner: &ObjectIdentity, other: &ObjectIdentity| {
        owner.native_arguments.iter().all(|(name, argument)| {
            owner.corresponding_native_argument(other, name) == Some(argument)
        })
    };
    left.type_arguments == right.type_arguments
        && positions_match(left, right)
        && positions_match(right, left)
}

#[expect(
    clippy::too_many_lines,
    reason = "compatibility exhaustively covers the recursive semantic value type model"
)]
pub(super) fn value_types_compatible(
    objects: &[DescriptorContract],
    expected: &ValueType,
    actual: &ValueType,
) -> bool {
    match (expected, actual) {
        (ValueType::Object(expected), actual) if super::interpolatable::is_protocol(expected) => {
            super::interpolatable::concrete_conforms(objects, actual)
        }
        (_, ValueType::Union(actual)) => actual
            .iter()
            .all(|actual| value_types_compatible(objects, expected, actual)),
        (ValueType::Union(expected), actual) => expected
            .iter()
            .any(|expected| value_types_compatible(objects, expected, actual)),
        (ValueType::Optional(expected), ValueType::Optional(actual)) => {
            value_types_compatible(objects, expected, actual)
        }
        (ValueType::Tuple(expected_item, None), ValueType::Tuple(actual_item, _)) => {
            value_types_compatible(&[], &expected_item.value_type(), &actual_item.value_type())
        }
        (
            ValueType::Tuple(expected_item, Some(expected_length)),
            ValueType::Tuple(actual_item, Some(actual_length)),
        ) => {
            expected_length == actual_length
                && value_types_compatible(
                    &[],
                    &expected_item.value_type(),
                    &actual_item.value_type(),
                )
        }
        (ValueType::Object(expected), ValueType::InvocationScopedNative { family: actual, .. })
        | (
            ValueType::InvocationScopedNative {
                family: expected, ..
            },
            ValueType::Object(actual),
        ) => object_types_compatible(&[], expected, actual),
        (
            ValueType::InvocationScopedNative {
                concrete: false, ..
            },
            ValueType::InvocationScopedNative { .. },
        )
        | (
            ValueType::InvocationScopedNative { .. },
            ValueType::InvocationScopedNative {
                concrete: false, ..
            },
        )
        | (ValueType::ProjectedGeneric(_), _)
        | (_, ValueType::ProjectedGeneric(_))
        | (ValueType::IterationStep(_), ValueType::IterationEnd)
        | (ValueType::Object(_), ValueType::ProjectedAssociated) => true,
        (
            ValueType::InvocationScopedNative {
                rust_type: expected,
                concrete: true,
                ..
            },
            ValueType::InvocationScopedNative {
                rust_type: actual,
                concrete: true,
                ..
            },
        ) if expected == actual || {
            let expected =
                crate::rust_interop::projection::source_storage_rust_type(expected.clone());
            let actual = crate::rust_interop::projection::source_storage_rust_type(actual.clone());
            matches!((syn::parse_str::<syn::Type>(&expected), syn::parse_str::<syn::Type>(&actual)),
                    (Ok(expected), Ok(actual)) if expected == actual)
        } =>
        {
            true
        }
        (ValueType::List(expected), ValueType::List(actual))
        | (ValueType::Set(expected), ValueType::Set(actual))
        | (ValueType::Iterator(expected), ValueType::Iterator(actual))
        | (ValueType::IterationStep(expected), ValueType::IterationStep(actual))
        | (ValueType::AsyncIterationStep(expected), ValueType::AsyncIterationStep(actual)) => {
            // Containers retain their element storage; nominal upcasts must be
            // applied to each element before constructing the destination.
            value_types_compatible(&[], &expected.value_type(), &actual.value_type())
        }
        (
            ValueType::Map(expected_key, expected_value),
            ValueType::Map(actual_key, actual_value),
        )
        | (
            ValueType::UnorderedMap(expected_key, expected_value),
            ValueType::UnorderedMap(actual_key, actual_value),
        )
        | (
            ValueType::Entry(expected_key, expected_value),
            ValueType::Entry(actual_key, actual_value),
        ) => {
            value_types_compatible(&[], &expected_key.value_type(), &actual_key.value_type())
                && value_types_compatible(
                    &[],
                    &expected_value.value_type(),
                    &actual_value.value_type(),
                )
        }
        (
            ValueType::Function(expected_parameters, expected_result, expected_effects),
            ValueType::Function(actual_parameters, actual_result, actual_effects),
        ) => callable_types_compatible(
            objects,
            expected_parameters,
            expected_result,
            expected_effects,
            actual_parameters,
            actual_result,
            actual_effects,
        ),
        (
            ValueType::AsyncFunction(
                expected_parameters,
                expected_result,
                expected_transferability,
                expected_effects,
            ),
            ValueType::AsyncFunction(
                actual_parameters,
                actual_result,
                actual_transferability,
                actual_effects,
            ),
        ) => {
            // RustProven and Transferable both supply a Send future. Only
            // executor-local futures need a different callable representation.
            (*expected_transferability == TaskTransferability::Local)
                == (*actual_transferability == TaskTransferability::Local)
                && callable_types_compatible(
                    objects,
                    expected_parameters,
                    expected_result,
                    expected_effects,
                    actual_parameters,
                    actual_result,
                    actual_effects,
                )
        }
        (ValueType::Object(expected), ValueType::Object(actual)) => {
            object_types_compatible(objects, expected, actual)
        }
        _ => expected == actual,
    }
}

pub(super) fn erase_tuple_lengths(value_type: ValueType) -> ValueType {
    match value_type {
        ValueType::Tuple(item, _) => ValueType::Tuple(
            ElementType::new(erase_tuple_lengths(item.value_type())),
            None,
        ),
        ValueType::List(item) => {
            ValueType::List(ElementType::new(erase_tuple_lengths(item.value_type())))
        }
        ValueType::Set(item) => {
            ValueType::Set(ElementType::new(erase_tuple_lengths(item.value_type())))
        }
        ValueType::UnorderedSet(item) => {
            ValueType::UnorderedSet(ElementType::new(erase_tuple_lengths(item.value_type())))
        }
        ValueType::Map(key, value) => ValueType::Map(
            ElementType::new(erase_tuple_lengths(key.value_type())),
            ElementType::new(erase_tuple_lengths(value.value_type())),
        ),
        ValueType::UnorderedMap(key, value) => ValueType::UnorderedMap(
            ElementType::new(erase_tuple_lengths(key.value_type())),
            ElementType::new(erase_tuple_lengths(value.value_type())),
        ),
        ValueType::Entry(key, value) => ValueType::Entry(
            ElementType::new(erase_tuple_lengths(key.value_type())),
            ElementType::new(erase_tuple_lengths(value.value_type())),
        ),
        other => other,
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "diagnostic rendering owns the recursive actual type description"
)]
pub(super) fn destination_mismatch_message(
    code: &str,
    name: &str,
    expected: ScalarType,
    actual: ValueType,
) -> String {
    match code {
        "T0012" => {
            format!("argument for parameter `{name}` has type `{actual}`, expected `{expected}`")
        }
        "T0015" => format!("function `{name}` must return `{expected}`"),
        _ => format!("cannot assign `{actual}` to `{name}` of type `{expected}`"),
    }
}

pub(crate) const fn is_numeric(ty: ScalarType) -> bool {
    ty.is_integer() || matches!(ty, ScalarType::Float32 | ScalarType::Float64)
}

pub(super) fn optional_inner(value_type: ValueType) -> Option<ValueType> {
    match value_type {
        ValueType::Optional(inner) => Some(*inner),
        ValueType::Reference(inner) => match inner.value_type_ref() {
            ValueType::Optional(present) => Some(ValueType::Reference(ElementType::new(
                present.as_ref().clone(),
            ))),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn ungrouped_expression(mut node: &SyntaxNode) -> &SyntaxNode {
    while node.kind == SyntaxKind::GroupExpression {
        let Some(child) = node.children.first() else {
            break;
        };
        node = child;
    }
    node
}

pub(super) fn membership_names<'a>(
    source: &'a SourceFile,
    node: &'a SyntaxNode,
) -> Option<(&'a str, &'a str)> {
    let [left, right] = node.children.as_slice() else {
        return None;
    };
    let left = ungrouped_expression(left);
    let right = ungrouped_expression(right);
    Some((node_text(source, left), node_text(source, right)))
}

pub(super) fn condition_proves_present(source: &SourceFile, node: &SyntaxNode, name: &str) -> bool {
    if node.kind == SyntaxKind::GroupExpression {
        return node
            .children
            .first()
            .is_some_and(|child| condition_proves_present(source, child, name));
    }
    if node.kind == SyntaxKind::BinaryExpression {
        let [left, right] = node.children.as_slice() else {
            return false;
        };
        let operator = source.text()[left.span.end..right.span.start].trim();
        let left = ungrouped_expression(left);
        let right = ungrouped_expression(right);
        let names = (node_text(source, left), node_text(source, right));
        return operator == "!="
            && matches!(names, (left, "none") | ("none", left) if left == name);
    }
    if node.kind == SyntaxKind::UnaryExpression
        && node.children.iter().any(|child| {
            child.kind == SyntaxKind::UnaryOperator && node_text(source, child) == "not"
        })
        && let Some(child) = node
            .children
            .iter()
            .find(|child| child.kind != SyntaxKind::UnaryOperator)
    {
        let child = ungrouped_expression(child);
        return child.kind == SyntaxKind::TypeMembershipExpression
            && membership_names(source, child).is_some_and(|names| names == (name, "none"));
    }
    false
}

pub(super) fn is_presence_test_occurrence(
    source: &SourceFile,
    current: &SyntaxNode,
    position: usize,
    name: &str,
) -> bool {
    if current.kind == SyntaxKind::BinaryExpression
        && condition_proves_present(source, current, name)
    {
        return true;
    }
    current
        .children
        .iter()
        .filter(|child| child.span.start <= position && position <= child.span.end)
        .any(|child| is_presence_test_occurrence(source, child, position, name))
}

pub(super) fn assigns_name_before(
    source: &SourceFile,
    node: &SyntaxNode,
    position: usize,
    name: &str,
) -> bool {
    if node.span.start >= position {
        return false;
    }
    if node.kind == SyntaxKind::Assignment
        && node
            .children
            .first()
            .is_some_and(|target| node_text(source, target) == name)
    {
        return true;
    }
    node.children
        .iter()
        .any(|child| assigns_name_before(source, child, position, name))
}

pub(super) fn enclosed_by_present_guard(
    source: &SourceFile,
    current: &SyntaxNode,
    position: usize,
    name: &str,
) -> bool {
    if current.kind == SyntaxKind::IfStatement
        && let Some(condition) = current.children.first()
        && let Some(block) = current.children.iter().find(|child| {
            child.kind == SyntaxKind::Block
                && child.span.start <= position
                && position <= child.span.end
        })
    {
        if condition_proves_present(source, condition, name)
            && !assigns_name_before(source, block, position, name)
        {
            return true;
        }
        return enclosed_by_present_guard(source, block, position, name);
    }
    current
        .children
        .iter()
        .filter(|child| child.span.start <= position && position <= child.span.end)
        .any(|child| enclosed_by_present_guard(source, child, position, name))
}

pub(crate) fn narrowed_optional_type(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    value_type: ValueType,
) -> Option<ValueType> {
    let name = node_text(&unit.source, node);
    if is_presence_test_occurrence(&unit.source, &unit.tree.root, node.span.start, name) {
        return None;
    }
    let inner = optional_inner(value_type)?;
    enclosed_by_present_guard(&unit.source, &unit.tree.root, node.span.start, name).then_some(inner)
}

pub(crate) fn narrowed_value_type(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    bindings: &[TypedBinding],
) -> Option<ValueType> {
    // Reaching-path facts already account for guards and subsequent replacements.
    // A lexical guard must not narrow a newly assigned nullable value again.
    if unit
        .flow_types
        .contains_key(&(node.span.file, node.span.start, node.span.end))
    {
        return None;
    }
    let name = node_text(&unit.source, node);
    let function_span = unit
        .enclosing_function_spans
        .get(&node.span.start)
        .copied()
        .flatten();
    let binding = bindings
        .iter()
        .filter(|binding| {
            binding.name == name
                && binding.is_visible_at(unit.source.id(), node.span.start)
                && unit
                    .enclosing_function_spans
                    .get(&binding.span.start)
                    .copied()
                    .flatten()
                    == function_span
        })
        .max_by_key(|binding| binding.visible_from)?;
    let value_type = unit
        .flow_types
        .get(&(node.span.file, node.span.start, node.span.end))
        .cloned()
        .unwrap_or_else(|| binding.value_type.clone());
    if is_presence_test_occurrence(&unit.source, &unit.tree.root, node.span.start, name)
        || !enclosed_by_present_guard(&unit.source, &unit.tree.root, node.span.start, name)
    {
        return None;
    }
    match value_type {
        value_type @ (ValueType::Optional(_) | ValueType::Reference(_)) => {
            optional_inner(value_type)
        }
        ValueType::Union(arms) => {
            let mut narrowed = arms
                .into_iter()
                .filter_map(|arm| match arm {
                    ValueType::Optional(inner) => Some(*inner),
                    ValueType::Scalar(ScalarType::None) => None,
                    arm => Some(arm),
                })
                .collect::<Vec<_>>();
            narrowed.sort_by_key(|arm| format!("{arm:?}"));
            narrowed.dedup();
            match narrowed.len() {
                0 => None,
                1 => narrowed.pop(),
                _ => Some(ValueType::Union(narrowed)),
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::object_types_compatible;
    use crate::semantics::ObjectIdentity;

    #[test]
    fn nominal_compatibility_preserves_identity_and_aliases() {
        let source = ObjectIdentity::new("/app", "Record");
        assert!(object_types_compatible(&[], &source, &source));
        assert!(!object_types_compatible(
            &[],
            &source,
            &ObjectIdentity::new("/other", "Record"),
        ));
        let alias = ObjectIdentity::new("/deps/facade", "Alias")
            .with_native_projection("owner::Record<u8>");
        let owner = ObjectIdentity::new("/deps/owner", "Record")
            .with_native_projection("owner::Record<u8>");
        assert!(object_types_compatible(&[], &alias, &owner));
        let other = ObjectIdentity::new("/deps/owner", "Record")
            .with_native_projection("owner::Record<u16>");
        assert!(!object_types_compatible(&[], &alias, &other));
        assert!(!object_types_compatible(&[], &alias, &source));
    }

    #[test]
    fn nominal_compatibility_rejects_hidden_native_args() {
        use crate::ScalarType;
        use crate::semantics::ValueType;
        use std::collections::BTreeMap;

        let integer = ValueType::Scalar(ScalarType::Int);
        let written = ObjectIdentity::new("/deps/witness", "Container")
            .with_type_arguments(vec![integer.clone()]);
        let native = written
            .clone()
            .with_native_parameters(vec!["T".to_owned()])
            .with_native_arguments(BTreeMap::from([("T".to_owned(), integer)]))
            .with_native_projection("witness::Container<i64>");
        assert!(object_types_compatible(&[], &native, &written));
        assert!(object_types_compatible(&[], &written, &native));
        let conflicting = written.clone().with_native_arguments(BTreeMap::from([(
            "T".to_owned(),
            ValueType::Scalar(ScalarType::String),
        )]));
        assert!(!object_types_compatible(&[], &native, &conflicting));
        let hidden = native.with_native_arguments(BTreeMap::from([(
            "Hidden".to_owned(),
            ValueType::Scalar(ScalarType::Bool),
        )]));
        assert!(!object_types_compatible(&[], &hidden, &written));
        let other = ObjectIdentity::new("/deps/witness", "Container")
            .with_type_arguments(vec![ValueType::Scalar(ScalarType::String)]);
        assert!(!object_types_compatible(&[], &hidden, &other));
    }

    #[test]
    fn native_argument_positions_follow_declarations() {
        use crate::ScalarType;
        use crate::semantics::ValueType;
        use std::collections::BTreeMap;

        let integer = ValueType::Scalar(ScalarType::Int);
        let string = ValueType::Scalar(ScalarType::String);
        let written = ObjectIdentity::new("/deps/witness", "Pair")
            .with_type_arguments(vec![integer.clone(), string.clone()]);
        let native = written
            .clone()
            .with_native_parameters(vec!["Z".to_owned(), "A".to_owned()])
            .with_native_arguments(BTreeMap::from([
                ("Z".to_owned(), integer.clone()),
                ("A".to_owned(), string.clone()),
            ]))
            .with_native_projection("witness::Pair<i64, String>");
        assert!(object_types_compatible(&[], &native, &written));
        assert!(object_types_compatible(&[], &written, &native));
        let swapped = native.clone().with_native_arguments(BTreeMap::from([
            ("Z".to_owned(), string),
            ("A".to_owned(), integer.clone()),
        ]));
        assert!(!object_types_compatible(&[], &swapped, &written));
        assert!(!object_types_compatible(&[], &written, &swapped));
        let hidden = native.with_native_arguments(BTreeMap::from([("Hidden".to_owned(), integer)]));
        assert!(!object_types_compatible(&[], &hidden, &written));
        assert!(!object_types_compatible(&[], &written, &hidden));
    }
}
