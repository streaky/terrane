use super::prelude::*;
use crate::checked_program::expr::{
    AdaptiveIntegerArithmetic, BinaryExpr, FixedIntegerArithmetic, scalar_type_at,
};

fn descriptor_expression_contract<'a>(
    package: &SemanticPackage,
    unit: &'a SemanticUnit,
    node: &SyntaxNode,
) -> Option<&'a DescriptorContract> {
    let name = node_text(&unit.source, node).trim();
    match node.kind {
        SyntaxKind::Name | SyntaxKind::TypeExpression => {
            let identity = unit
                .descriptor_alias_identity(name, node.span.start)
                .or_else(|| {
                    package
                        .resolve_name_at(unit, node.span.start, name)
                        .and_then(Symbol::descriptor_identity)
                });
            identity
                .and_then(|identity| descriptor_contract_by_identity(unit, identity))
                .or_else(|| {
                    node.children
                        .first()
                        .and_then(|child| descriptor_expression_contract(package, unit, child))
                })
        }
        _ => None,
    }
}

pub(crate) fn descriptor_expression_type(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Option<ScalarType> {
    match descriptor_expression_contract(package, unit, node)?.builtin {
        Some(BuiltinDescriptor::Scalar(scalar)) => Some(scalar),
        _ => None,
    }
}

pub(crate) fn descriptor_expression_category(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Option<TypeCategory> {
    match descriptor_expression_contract(package, unit, node)?.builtin {
        Some(BuiltinDescriptor::Category(category)) => Some(category),
        _ => None,
    }
}

pub(super) fn collect_type_declarations(
    package: &str,
    unit: &SemanticUnit,
    aliases: &mut BTreeMap<String, Vec<DescriptorAlias>>,
    functions: &mut Vec<FunctionContract>,
) -> Result<(), SemanticFailure> {
    for node in &unit.tree.root.children {
        collect_type_node(unit, node, aliases, functions, None, Some(package))?;
    }
    Ok(())
}

fn collect_type_node(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    aliases: &mut BTreeMap<String, Vec<DescriptorAlias>>,
    functions: &mut Vec<FunctionContract>,
    scope: Option<Span>,
    top_level_package: Option<&str>,
) -> Result<(), SemanticFailure> {
    if let Some((name, alias)) = descriptor_alias(unit, node, aliases, scope) {
        aliases.entry(name).or_default().push(alias);
    }
    if is_function_node(node) {
        let visible = visible_descriptor_aliases(aliases, unit.source.id(), node.span.start);
        functions.push(if let Some(package) = top_level_package {
            super::source_call_interface::check_top_level(package, unit, node, &visible)?
        } else {
            analyze_function_contract(unit, node, &visible, scope.is_some())?
        });
    }
    let child_scope = is_function_node(node).then_some(node.span).or(scope);
    for child in &node.children {
        collect_type_node(unit, child, aliases, functions, child_scope, None)?;
    }
    Ok(())
}

pub(super) fn descriptor_alias(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    aliases: &BTreeMap<String, Vec<DescriptorAlias>>,
    scope: Option<Span>,
) -> Option<(String, DescriptorAlias)> {
    if !matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
        || node
            .children
            .iter()
            .any(|child| child.kind == SyntaxKind::TypeExpression)
    {
        return None;
    }
    let name = node
        .assignment_target()
        .filter(|child| child.kind == SyntaxKind::Name)?;
    let initializer = node.children.last()?;
    let descriptor_name = node_text(&unit.source, initializer).trim();
    if descriptor_name == "none" {
        return None;
    }
    let identity = match initializer.kind {
        SyntaxKind::Name => aliases.get(descriptor_name).and_then(|history| {
            history
                .iter()
                .rev()
                .find(|alias| alias.is_visible_at(unit.source.id(), initializer.span.start))
                .map(|alias| alias.identity.clone())
        }),
        _ => None,
    }?;
    Some((
        node_text(&unit.source, name).to_owned(),
        DescriptorAlias {
            visible_from: node.span.end,
            scope,
            identity,
        },
    ))
}

#[inline(never)]
fn collect_function_bindings(
    unit: &SemanticUnit,
    matches: &super::enums::MatchContext<'_>,
    node: &SyntaxNode,
    visible_bindings: &[TypedBinding],
    bindings: &mut Vec<TypedBinding>,
) -> Result<(), SemanticFailure> {
    if is_function_node(node) {
        let contract = unit
            .functions
            .iter()
            .find(|contract| contract.span == node.span)
            .expect("analyzed function declaration must have a semantic contract");
        let mut parameter_bindings = contract
            .parameters
            .iter()
            .filter_map(|parameter| {
                parameter
                    .binding_value_type()
                    .map(|value_type| TypedBinding {
                        value_type,
                        name: parameter.name.clone(),
                        span: parameter.span,
                        visible_from: parameter.span.start,
                        scope: Some(node.span),
                        destination_arms: Vec::new(),
                        storage_type: None,
                        mutable: false,
                    })
            })
            .collect::<Vec<_>>();
        if let Some(owner) = &contract.owner {
            parameter_bindings.push(TypedBinding {
                name: "self".to_owned(),
                span: implicit_receiver_span(node, "self"),
                visible_from: node.span.start,
                scope: Some(node.span),
                value_type: ValueType::Descriptor(owner.clone()),
                destination_arms: Vec::new(),
                storage_type: None,
                mutable: false,
            });
            if !contract.is_static {
                let identity = contract
                    .owner_identity
                    .clone()
                    .unwrap_or_else(|| ObjectIdentity::new(&unit.namespace, owner));
                let identity = unit
                    .descriptors
                    .iter()
                    .find(|descriptor| descriptor.identity.base() == identity.base())
                    .map_or_else(
                        || identity.clone(),
                        |descriptor| {
                            identity.clone().with_type_arguments(
                                descriptor
                                    .generic_parameters
                                    .iter()
                                    .map(|parameter| {
                                        ValueType::TypeParameter(parameter.name.clone())
                                    })
                                    .collect(),
                            )
                        },
                    );
                parameter_bindings.push(TypedBinding {
                    name: "this".to_owned(),
                    span: implicit_receiver_span(node, "this"),
                    visible_from: node.span.start,
                    scope: Some(node.span),
                    value_type: ValueType::Object(identity),
                    destination_arms: Vec::new(),
                    storage_type: None,
                    mutable: true,
                });
            }
        }
        let mut function_bindings = visible_bindings.to_vec();
        function_bindings.extend(parameter_bindings.iter().cloned());
        bindings.extend(parameter_bindings);
        for child in &node.children {
            collect_typed_bindings(
                unit,
                matches,
                child,
                &mut function_bindings,
                bindings,
                Some(node.span),
            )?;
        }
        return Ok(());
    }
    Ok(())
}

#[inline(never)]
fn collect_for_bindings(
    unit: &SemanticUnit,
    matches: &super::enums::MatchContext<'_>,
    node: &SyntaxNode,
    visible_bindings: &mut Vec<TypedBinding>,
    bindings: &mut Vec<TypedBinding>,
    scope: Option<Span>,
) -> Result<(), SemanticFailure> {
    if let [target, collection, block] = node.children.as_slice()
        && node.kind == SyntaxKind::ForStatement
        && target.kind == SyntaxKind::ForTarget
    {
        collect_typed_bindings(unit, matches, collection, visible_bindings, bindings, scope)?;
        let collection_type =
            infer_value_type(unit, collection, visible_bindings)?.ok_or_else(|| {
                failure(
                    &unit.source,
                    "T0016",
                    "collection iteration requires an iterable value",
                    collection.span,
                )
            })?;
        let item_type =
            iterable_item_type(unit, collection_type).map_err(|(code, message, span)| {
                failure(&unit.source, code, message, span.unwrap_or(collection.span))
            })?;
        let loop_bindings = iteration_target_bindings(
            unit,
            target,
            collection.span.end,
            scope.unwrap_or(block.span),
            item_type,
        )?;
        for binding in &loop_bindings {
            // Every loop target is a declaration, even when its spelling and
            // type match a prior target. Reaching flow decides whether their
            // live outputs share storage; declaration inference must retain
            // each target's origin for that decision.
            visible_bindings.push(binding.clone());
            bindings.push(binding.clone());
        }
        collect_typed_bindings(unit, matches, block, visible_bindings, bindings, scope)?;
        return Ok(());
    }
    Ok(())
}
pub(super) fn collect_typed_bindings(
    unit: &SemanticUnit,
    matches: &super::enums::MatchContext<'_>,
    node: &SyntaxNode,
    visible_bindings: &mut Vec<TypedBinding>,
    bindings: &mut Vec<TypedBinding>,
    scope: Option<Span>,
) -> Result<(), SemanticFailure> {
    if node.kind == SyntaxKind::ForStatement
        && let [target, _, _] = node.children.as_slice()
        && target.kind == SyntaxKind::ForTarget
    {
        return collect_for_bindings(unit, matches, node, visible_bindings, bindings, scope);
    }
    if is_function_node(node) {
        return collect_function_bindings(unit, matches, node, visible_bindings, bindings);
    }
    if collect_scoped_bindings(unit, matches, node, visible_bindings, bindings, scope)? {
        return Ok(());
    }
    if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment) {
        let prior_len = visible_bindings.len();
        analyze_binding_node(unit, node, visible_bindings, scope)?;
        bindings.extend_from_slice(&visible_bindings[prior_len..]);
    }
    super::collections::retain_appended_native_origins(unit, node, visible_bindings, bindings)?;
    for child in &node.children {
        collect_typed_bindings(unit, matches, child, visible_bindings, bindings, scope)?;
    }
    Ok(())
}

#[inline(never)]
#[expect(
    clippy::too_many_lines,
    reason = "scoped declarations preserve binding visibility and diagnostic ordering"
)]
fn collect_scoped_bindings(
    unit: &SemanticUnit,
    matches: &super::enums::MatchContext<'_>,
    node: &SyntaxNode,
    visible_bindings: &mut Vec<TypedBinding>,
    bindings: &mut Vec<TypedBinding>,
    scope: Option<Span>,
) -> Result<bool, SemanticFailure> {
    if matches!(
        node.kind,
        SyntaxKind::ClassDeclaration
            | SyntaxKind::InterfaceDeclaration
            | SyntaxKind::TraitDeclaration
    ) {
        if let Some(block) = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        {
            for method in block
                .children
                .iter()
                .filter(|child| child.kind == SyntaxKind::FunctionDeclaration)
            {
                collect_typed_bindings(
                    unit,
                    matches,
                    method,
                    visible_bindings,
                    bindings,
                    Some(method.span),
                )?;
            }
            for field in block
                .children
                .iter()
                .filter(|child| child.kind == SyntaxKind::Binding)
            {
                if let Some(initializer) = super::ownership::binding_initializer(field) {
                    let mut field_bindings = visible_bindings.clone();
                    collect_typed_bindings(
                        unit,
                        matches,
                        initializer,
                        &mut field_bindings,
                        bindings,
                        scope,
                    )?;
                }
            }
        }
        return Ok(true);
    }
    if node.kind == SyntaxKind::SelectCase {
        let [header, block] = node.children.as_slice() else {
            return Ok(true);
        };
        let awaited = if header.kind == SyntaxKind::Binding {
            header.children.last()
        } else {
            Some(header)
        };
        if let Some(operand) = awaited.and_then(|awaited| awaited.children.last()) {
            let operand_type = infer_value_type(unit, operand, visible_bindings)?;
            if !matches!(operand_type, Some(ValueType::Task(_, _))) {
                let found = operand_type.map_or_else(
                    || "an unresolved value".to_owned(),
                    |value_type| format!("`{value_type}`"),
                );
                return Err(failure(
                    &unit.source,
                    "T0131",
                    format!("select case expression must produce a task, found {found}"),
                    operand.span,
                ));
            }
        }
        if header.kind == SyntaxKind::Binding {
            analyze_binding_node(unit, header, visible_bindings, scope)?;
            bindings.extend(
                visible_bindings
                    .iter()
                    .filter(|binding| binding.span == header.span)
                    .cloned(),
            );
        } else {
            infer_value_type(unit, header, visible_bindings)?;
        }
        collect_typed_bindings(unit, matches, block, visible_bindings, bindings, scope)?;
        return Ok(true);
    }
    if node.kind == SyntaxKind::SwitchCase {
        let [header, block] = node.children.as_slice() else {
            return Ok(true);
        };
        if header.kind == SyntaxKind::ArgumentList {
            for expression in &header.children {
                infer_value_type(unit, expression, visible_bindings)?;
            }
        } else if header.kind != SyntaxKind::MatchCatchAll {
            infer_value_type(unit, header, visible_bindings)?;
        }
        collect_typed_bindings(unit, matches, block, visible_bindings, bindings, scope)?;
        return Ok(true);
    }
    if node.kind == SyntaxKind::MatchStatement {
        let payloads = matches.bindings(unit, node, visible_bindings)?;
        visible_bindings.extend(payloads.iter().cloned());
        bindings.extend(payloads);
    }

    if node.kind == SyntaxKind::CatchClause {
        let Some(alias) = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::CatchBinding)
        else {
            for child in &node.children {
                collect_typed_bindings(unit, matches, child, visible_bindings, bindings, scope)?;
            }
            return Ok(true);
        };
        let block = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
            .expect("parsed catch clause has a block");
        let catch_binding = TypedBinding {
            name: node_text(&unit.source, alias).to_owned(),
            span: alias.span,
            visible_from: alias.span.start,
            scope,
            value_type: ValueType::Object(ObjectIdentity::new("/core/errors", "throwable")),
            destination_arms: Vec::new(),
            storage_type: None,
            mutable: false,
        };
        bindings.push(catch_binding.clone());
        visible_bindings.push(catch_binding);
        collect_typed_bindings(unit, matches, block, visible_bindings, bindings, scope)?;
        return Ok(true);
    }
    if node.kind == SyntaxKind::InitializationExpression {
        let mut local_bindings = visible_bindings.clone();
        for child in &node.children {
            collect_typed_bindings(
                unit,
                matches,
                child,
                &mut local_bindings,
                bindings,
                Some(node.span),
            )?;
        }
        return Ok(true);
    }
    if node.kind == SyntaxKind::WithRegion {
        if let [acquisition, body] = node.children.as_slice() {
            let mut region_bindings = visible_bindings.clone();
            if acquisition.kind == SyntaxKind::Assignment
                && let Some(target) = acquisition
                    .assignment_target()
                    .filter(|child| child.kind == SyntaxKind::Name)
                && let Some(initializer) = acquisition.children.last()
            {
                let name = node_text(&unit.source, target);
                if let Some(previous) = region_bindings
                    .iter_mut()
                    .filter(|binding| {
                        binding.name == name
                            && binding.is_visible_at(unit.source.id(), target.span.start)
                    })
                    .max_by_key(|binding| binding.visible_from)
                {
                    previous.visible_from = initializer.span.start;
                }
            }
            let prior_len = region_bindings.len();
            analyze_binding_node(unit, acquisition, &mut region_bindings, Some(node.span))?;
            bindings.extend_from_slice(&region_bindings[prior_len..]);
            collect_typed_bindings(
                unit,
                matches,
                body,
                &mut region_bindings,
                bindings,
                Some(node.span),
            )?;
        }
        return Ok(true);
    }
    Ok(false)
}

#[expect(
    clippy::too_many_lines,
    reason = "callable signature analysis keeps parameter and result contracts in source order"
)]
pub(super) fn analyze_function_contract(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    aliases: &BTreeMap<String, ScalarType>,
    local: bool,
) -> Result<FunctionContract, SemanticFailure> {
    fn contains_direct_await(unit: &SemanticUnit, node: &SyntaxNode) -> bool {
        node.children.iter().any(|child| {
            (child.kind == SyntaxKind::UnaryExpression
                && unary_operator_text(unit, child).as_deref() == Some("await"))
                || (!matches!(
                    child.kind,
                    SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
                ) && contains_direct_await(unit, child))
        })
    }
    let name_node = node
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::Name);
    if node.kind == SyntaxKind::FunctionDeclaration && name_node.is_none() {
        return Err(failure(
            &unit.source,
            "T0004",
            "function requires a name",
            node.span,
        ));
    }
    let generic_parameters =
        super::generics::generic_parameters(unit, node, aliases, &BTreeMap::new())?;
    let return_type = node
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::TypeExpression)
        .map(|type_node| {
            super::types::validate_scalar_union_declaration(unit, type_node, aliases)?;
            declared_value_type(unit, type_node, aliases)
        })
        .transpose()?;
    let mut parameters = Vec::new();
    let mut optional_seen = false;
    if let Some(parameter_list) = node
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::ParameterList)
    {
        for (parameter_index, parameter) in parameter_list.children.iter().enumerate() {
            let Some(parameter_name) = parameter
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::Name)
            else {
                continue;
            };
            let type_node = parameter
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::TypeExpression);
            let value_type = type_node
                .map(|type_node| {
                    super::types::validate_scalar_union_declaration(unit, type_node, aliases)?;
                    declared_value_type(unit, type_node, aliases)
                })
                .transpose()?;
            let variadic = parameter
                .children
                .iter()
                .any(|child| child.kind == SyntaxKind::VariadicMarker);
            let default = parameter.children.iter().find(|child| {
                child.span != parameter_name.span
                    && !matches!(
                        child.kind,
                        SyntaxKind::TypeExpression | SyntaxKind::VariadicMarker
                    )
            });
            let optional = default.is_some();
            if variadic && optional {
                return Err(failure(
                    &unit.source,
                    "T0005",
                    "a variadic parameter cannot declare a default",
                    parameter.span,
                ));
            }
            if variadic && parameter_index + 1 != parameter_list.children.len() {
                return Err(failure(
                    &unit.source,
                    "T0005",
                    "the variadic parameter must be final",
                    parameter.span,
                ));
            }
            if optional {
                optional_seen = true;
            } else if optional_seen && !variadic {
                return Err(failure(
                    &unit.source,
                    "T0005",
                    "required parameters must precede optional parameters",
                    parameter.span,
                ));
            }
            if let (Some(expected), Some(default)) = (value_type.as_ref(), default) {
                let actual =
                    infer_value_type(unit, default, &unit.typed_bindings)?.ok_or_else(|| {
                        failure(
                            &unit.source,
                            "T0006",
                            "parameter default has no value",
                            default.span,
                        )
                    })?;
                validate_value_destination(
                    unit,
                    node_text(&unit.source, parameter_name),
                    expected,
                    &actual,
                    default,
                    "T0006",
                )?;
            }
            parameters.push(ParameterContract {
                name: node_text(&unit.source, parameter_name).to_owned(),
                span: parameter.span,
                value_type,
                optional,
                mutable: false,
                variadic,
            });
        }
    }
    // Lexical class context still applies to `self` inside a local function,
    // but only a declaration outside another callable can be a method.
    let owner = (!local && node.kind == SyntaxKind::FunctionDeclaration)
        .then(|| object_name_containing(unit, node.span))
        .flatten();
    if name_node.is_some_and(|name| node_text(&unit.source, name) == "main")
        && !local
        && owner.is_none()
        && !parameters.is_empty()
    {
        return Err(failure(
            &unit.source,
            "T0078",
            "program entrypoint `main` cannot declare parameters",
            node.span,
        ));
    }
    let mut thrown_types = Vec::new();
    for child in &node.children {
        if child.kind == SyntaxKind::EffectClause
            && let Some(type_node) = child
                .children
                .iter()
                .find(|part| part.kind == SyntaxKind::TypeExpression)
        {
            thrown_types.push(declared_value_type(unit, type_node, aliases)?);
        }
    }
    let declared_async = node.children.iter().any(|child| {
        child.kind == SyntaxKind::DeclarationQualifier && node_text(&unit.source, child) == "async"
    });
    let is_static = node.children.iter().any(|child| {
        child.kind == SyntaxKind::DeclarationQualifier && node_text(&unit.source, child) == "static"
    });
    let lifecycle_mode = name_node.filter(|_| owner.is_some()).and_then(|name| {
        match node_text(&unit.source, name) {
            "construct" => Some(InvocationMode::Mutable),
            "destruct" => Some(InvocationMode::Consuming),
            _ => None,
        }
    });
    let is_destructor = lifecycle_mode == Some(InvocationMode::Consuming)
        && name_node.is_some_and(|name| node_text(&unit.source, name) == "destruct");
    let is_constructor = lifecycle_mode == Some(InvocationMode::Mutable)
        && name_node.is_some_and(|name| node_text(&unit.source, name) == "construct");
    if is_constructor
        && let Some(qualifier) = node.children.iter().find(|child| {
            child.kind == SyntaxKind::DeclarationQualifier
                && node_text(&unit.source, child) == "unsafe"
        })
    {
        return Err(failure(
            &unit.source,
            "T0136",
            "`construct` is invoked through `instance` and cannot declare `unsafe`",
            qualifier.span,
        ));
    }
    if is_destructor {
        for qualifier in node
            .children
            .iter()
            .filter(|child| child.kind == SyntaxKind::DeclarationQualifier)
        {
            let qualifier_name = node_text(&unit.source, qualifier);
            if qualifier_name != "consuming" {
                return Err(failure(
                    &unit.source,
                    "T0136",
                    format!(
                        "`destruct` is implicitly consuming and cannot declare `{qualifier_name}`"
                    ),
                    qualifier.span,
                ));
            }
        }
    }
    let is_async = declared_async || (is_destructor && contains_direct_await(unit, node));
    let written_invocation_mode = if node.children.iter().any(|child| {
        child.kind == SyntaxKind::DeclarationQualifier
            && node_text(&unit.source, child) == "consuming"
    }) {
        InvocationMode::Consuming
    } else if node.children.iter().any(|child| {
        child.kind == SyntaxKind::DeclarationQualifier
            && node_text(&unit.source, child) == "mutable"
    }) {
        InvocationMode::Mutable
    } else {
        lifecycle_mode.unwrap_or(InvocationMode::Shared)
    };
    let exact_invocation_mode = lifecycle_mode.unwrap_or(InvocationMode::Shared);
    let throws = !thrown_types.is_empty();
    let exported = node.children.iter().any(|child| {
        child.kind == SyntaxKind::Visibility && node_text(&unit.source, child) == "public"
    });
    let owner_identity = owner
        .as_ref()
        .map(|owner| ObjectIdentity::new(&unit.namespace, owner));
    let name = name_node.map_or_else(
        || {
            let (line, column) = unit.source.line_column(node.span.start);
            format!("anonymous function at {}:{line}:{column}", unit.source_path)
        },
        |name| node_text(&unit.source, name).to_owned(),
    );
    let borrows_input = is_async
        && parameters.iter().any(|parameter| {
            parameter
                .value_type
                .as_ref()
                .is_some_and(ValueType::is_ordinary_reference)
        });
    Ok(FunctionContract {
        name,
        span: node.span,
        owner,
        owner_identity,
        is_anonymous: name_node.is_none(),
        projected_provided: false,
        generic_parameters,
        parameters,
        captures: Vec::new(),
        return_type,
        thrown_types,
        escaping_throwables: BTreeSet::new(),
        throws,
        is_async,
        is_unsafe: node.children.iter().any(|child| {
            child.kind == SyntaxKind::DeclarationQualifier
                && node_text(&unit.source, child) == "unsafe"
        }),
        async_result_lenders: None,
        task_transferability: if borrows_input || unit.namespace.starts_with("/deps/") {
            TaskTransferability::Local
        } else {
            TaskTransferability::Transferable
        },
        execution_requirements: if is_async {
            crate::execution::ExecutionRequirements::for_async(unit.namespace.starts_with("/deps/"))
        } else {
            crate::execution::ExecutionRequirements::default()
        },
        is_static,
        written_invocation_mode,
        exact_invocation_mode,
        exported,
    })
}

type FunctionKey = (u32, usize, usize);

fn key(span: Span) -> FunctionKey {
    (span.file, span.start, span.end)
}
fn direct_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> BTreeSet<String> {
    if node.kind == SyntaxKind::FunctionDeclaration {
        return BTreeSet::new();
    }
    if node.kind == SyntaxKind::ThrowStatement {
        return node
            .children
            .first()
            .and_then(|error| {
                if let Ok(Some(ValueType::Object(identity))) =
                    infer_value_type(unit, error, &unit.typed_bindings)
                {
                    return Some(identity.qualified_base());
                }
                let descriptor = if error.kind == SyntaxKind::CallExpression {
                    error.children.first().unwrap_or(error)
                } else {
                    error
                };
                let descriptor = if descriptor.kind == SyntaxKind::ConstructionExpression {
                    descriptor.children.first().unwrap_or(descriptor)
                } else {
                    descriptor
                };
                package
                    .resolve_name_at(
                        unit,
                        descriptor.span.start,
                        node_text(&unit.source, descriptor),
                    )
                    .map(|symbol| symbol.identity.clone())
            })
            .into_iter()
            .collect();
    }
    if node.kind == SyntaxKind::TryStatement {
        let mut errors = node
            .children
            .first()
            .map_or_else(BTreeSet::new, |block| direct_errors(package, unit, block));
        let mut clauses_finished = false;
        let mut handler_errors = BTreeSet::new();
        for child in node.children.iter().skip(1) {
            if child.kind == SyntaxKind::CatchClause {
                let mut descriptors = child
                    .children
                    .iter()
                    .take_while(|candidate| candidate.kind == SyntaxKind::Name)
                    .peekable();
                if descriptors.peek().is_none() {
                    errors.clear();
                }
                for descriptor in descriptors {
                    if let Some(symbol) = package.resolve_name_at(
                        unit,
                        descriptor.span.start,
                        node_text(&unit.source, descriptor),
                    ) {
                        if symbol.identity == "/core/errors::throwable" {
                            errors.clear();
                        } else {
                            errors.remove(&symbol.identity);
                        }
                    }
                }
                if let Some(block) = child.children.last() {
                    handler_errors.extend(direct_errors(package, unit, block));
                }
                clauses_finished = true;
            } else if child.kind == SyntaxKind::FinallyClause
                && let Some(block) = child.children.last()
            {
                errors.append(&mut handler_errors);
                let finally_errors = direct_errors(package, unit, block);
                if super::scope_validation::block_may_fall_through(block) {
                    errors.extend(finally_errors);
                } else {
                    errors = finally_errors;
                }
            } else if !clauses_finished {
                errors.extend(direct_errors(package, unit, child));
            }
        }
        errors.extend(handler_errors);
        return errors;
    }
    node.children
        .iter()
        .flat_map(|child| direct_errors(package, unit, child))
        .collect()
}

fn numeric_coercion_error(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Option<&'static str> {
    let [callee, arguments] = node.children.as_slice() else {
        return None;
    };
    // The two-argument overload invokes the supplied callback instead.
    let [argument] = arguments.children.as_slice() else {
        return None;
    };
    let (source_node, CoercionPolicy::Default) = numeric_coercion_call(&unit.source, callee)?
    else {
        return None;
    };
    let ValueType::Scalar(source) =
        infer_receiver_value_type(unit, source_node, &unit.typed_bindings)
            .ok()
            .flatten()?
    else {
        return None;
    };
    let destination =
        descriptor_expression_type(package, unit, argument.children.last().unwrap_or(argument))?;
    if destination.is_integer() {
        if destination == ScalarType::Int {
            return None;
        }
        let destination_bounds = scalar_integer_bounds(destination)?;
        let Some(source_bounds) = scalar_integer_bounds(source) else {
            return (source == ScalarType::Int)
                .then_some("/core/errors::integer-conversion-overflow");
        };
        return (source_bounds.0 < destination_bounds.0 || source_bounds.1 > destination_bounds.1)
            .then_some("/core/errors::integer-conversion-overflow");
    }
    match (source, destination) {
        (ScalarType::Int, ScalarType::Float32 | ScalarType::Float64)
        | (ScalarType::Uint128 | ScalarType::Float64, ScalarType::Float32) => {
            Some("/core/errors::coercion-error")
        }
        _ => None,
    }
}

fn fixed_integer_bits(ty: ScalarType) -> Option<u16> {
    match ty {
        ScalarType::Int8 | ScalarType::Uint8 => Some(8),
        ScalarType::Int16 | ScalarType::Uint16 => Some(16),
        ScalarType::Int32 | ScalarType::Uint32 => Some(32),
        ScalarType::Int64 | ScalarType::Uint64 => Some(64),
        ScalarType::Int128 | ScalarType::Uint128 => Some(128),
        _ => None,
    }
}

fn numeric_conversion_can_fail(source: ScalarType, destination: ScalarType) -> bool {
    if source == destination {
        return false;
    }
    if destination == ScalarType::Int {
        return matches!(source, ScalarType::Float32 | ScalarType::Float64);
    }
    if source == ScalarType::Int {
        return destination.is_integer()
            || matches!(destination, ScalarType::Float32 | ScalarType::Float64);
    }
    if source.is_integer() && destination.is_integer() {
        let Some(source_bounds) = scalar_integer_bounds(source) else {
            return false;
        };
        let Some(destination_bounds) = scalar_integer_bounds(destination) else {
            return false;
        };
        return source_bounds.0 < destination_bounds.0 || source_bounds.1 > destination_bounds.1;
    }
    if source == ScalarType::Float32 && destination == ScalarType::Float64 {
        return false;
    }
    if source.is_integer() && matches!(destination, ScalarType::Float32 | ScalarType::Float64) {
        let exact_bits = if destination == ScalarType::Float32 {
            16
        } else {
            32
        };
        return fixed_integer_bits(source).is_some_and(|bits| bits > exact_bits);
    }
    matches!(source, ScalarType::Float32 | ScalarType::Float64)
        && (destination.is_integer() || destination == ScalarType::Float32)
}

// Builtin lengths are nonnegative host sizes. A user field has no such bound.
fn builtin_length(unit: &SemanticUnit, value: &SyntaxNode) -> bool {
    let [receiver, member] = value.children.as_slice() else {
        return false;
    };
    value.kind == SyntaxKind::MemberExpression
        && node_text(&unit.source, member) == "length"
        && matches!(
            infer_receiver_value_type(unit, receiver, &unit.typed_bindings),
            Ok(Some(
                ValueType::StringView(_)
                    | ValueType::Scalar(ScalarType::Bytes | ScalarType::String)
                    | ValueType::StringList
                    | ValueType::TextRangeList
                    | ValueType::List(_)
                    | ValueType::Map(_, _)
                    | ValueType::Set(_)
                    | ValueType::Tuple(_, _)
                    | ValueType::UnorderedMap(_, _)
                    | ValueType::UnorderedSet(_)
            ))
        )
}

fn destination_conversion_can_fail(
    unit: &SemanticUnit,
    expected: &ValueType,
    value: &SyntaxNode,
) -> bool {
    if value.kind == SyntaxKind::GroupExpression
        && let [grouped] = value.children.as_slice()
    {
        return destination_conversion_can_fail(unit, expected, grouped);
    }
    if let ValueType::Optional(inner) = expected {
        return destination_conversion_can_fail(unit, inner, value);
    }
    if let ValueType::Scalar(destination) = expected {
        if contextual_constant(&unit.source, value, *destination).is_some() {
            return false;
        }
        let Ok(Some(ValueType::Scalar(source))) =
            infer_value_type(unit, value, &unit.typed_bindings)
        else {
            return false;
        };
        if source == ScalarType::Int
            && matches!(
                destination,
                ScalarType::Uint64 | ScalarType::Uint128 | ScalarType::Int128
            )
            && builtin_length(unit, value)
        {
            return false;
        }
        return numeric_conversion_can_fail(source, *destination);
    }
    let [callee, arguments] = value.children.as_slice() else {
        return false;
    };
    if value.kind != SyntaxKind::CallExpression {
        return false;
    }
    let Some(identity) = collection_constructor_identity(unit, callee, &unit.typed_bindings) else {
        return false;
    };
    let name = identity
        .strip_prefix("/core/collections::")
        .unwrap_or(identity);
    match (name, expected) {
        (
            "list" | "tuple" | "set" | "unordered-set",
            ValueType::List(item)
            | ValueType::Tuple(item, _)
            | ValueType::Set(item)
            | ValueType::UnorderedSet(item),
        ) => arguments.children.iter().any(|argument| {
            destination_conversion_can_fail(
                unit,
                &item.value_type(),
                argument.children.last().unwrap_or(argument),
            )
        }),
        ("entry", ValueType::Entry(key, entry_value)) => {
            let [key_argument, value_argument] = arguments.children.as_slice() else {
                return false;
            };
            destination_conversion_can_fail(
                unit,
                &key.value_type(),
                key_argument.children.last().unwrap_or(key_argument),
            ) || destination_conversion_can_fail(
                unit,
                &entry_value.value_type(),
                value_argument.children.last().unwrap_or(value_argument),
            )
        }
        (
            "map" | "unordered-map",
            ValueType::Map(key, map_value) | ValueType::UnorderedMap(key, map_value),
        ) => arguments.children.iter().any(|argument| {
            let value_node = argument.children.last().unwrap_or(argument);
            if argument.children.len() < 2
                && matches!(
                    infer_value_type(unit, value_node, &unit.typed_bindings),
                    Ok(Some(ValueType::Entry(_, _)))
                )
            {
                destination_conversion_can_fail(
                    unit,
                    &ValueType::Entry(key.clone(), map_value.clone()),
                    value_node,
                )
            } else {
                destination_conversion_can_fail(unit, &map_value.value_type(), value_node)
            }
        }),
        _ => false,
    }
}

fn call_argument_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> BTreeSet<String> {
    let mut errors = BTreeSet::new();
    let [callee, arguments] = node.children.as_slice() else {
        return errors;
    };
    if node.kind != SyntaxKind::CallExpression {
        return errors;
    }
    if callee.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = callee.children.as_slice()
        && let Ok(Some(receiver_type)) =
            infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
    {
        let argument_can_fail = |index: usize, expected: &ValueType| {
            arguments.children.get(index).is_some_and(|argument| {
                destination_conversion_can_fail(
                    unit,
                    expected,
                    argument.children.last().unwrap_or(argument),
                )
            })
        };
        let conversion_can_fail = match (&receiver_type, node_text(&unit.source, member)) {
            (ValueType::List(item), "append")
            | (
                ValueType::Set(item) | ValueType::UnorderedSet(item),
                "add" | "contains" | "remove",
            ) => argument_can_fail(0, &item.value_type()),
            (ValueType::List(item), "set") => argument_can_fail(1, &item.value_type()),
            (ValueType::Map(key, value) | ValueType::UnorderedMap(key, value), "set") => {
                argument_can_fail(0, &key.value_type()) || argument_can_fail(1, &value.value_type())
            }
            _ => false,
        };
        if conversion_can_fail {
            errors.insert("/core/errors::integer-conversion-overflow".to_owned());
        }
        if matches!(
            receiver_type,
            ValueType::Map(_, _) | ValueType::UnorderedMap(_, _)
        ) && node_text(&unit.source, member) == "remove"
        {
            errors.insert("/core/errors::missing-key".to_owned());
        }
    }
    let Some(parameters) = function_parameters(package, unit, callee) else {
        return errors;
    };
    let mut positional = 0;
    for argument in &arguments.children {
        let name = argument
            .children
            .first()
            .filter(|child| child.kind == SyntaxKind::Name && argument.children.len() > 1)
            .map(|name| node_text(&unit.source, name));
        let parameter = if let Some(name) = name {
            parameters.iter().find(|parameter| parameter.name == name)
        } else {
            let parameter = parameters
                .get(positional)
                .or_else(|| parameters.last().filter(|parameter| parameter.variadic));
            positional += 1;
            parameter
        };
        let value = argument.children.last().unwrap_or(argument);
        if parameter
            .and_then(ParameterContract::element_value_type)
            .is_some_and(|expected| destination_conversion_can_fail(unit, &expected, value))
        {
            errors.insert("/core/errors::integer-conversion-overflow".to_owned());
        }
    }
    errors
}

fn native_field_coercion_errors(
    ty: &crate::rust_interop::projection::ProjectedType,
    errors: &mut BTreeSet<String>,
) {
    use crate::rust_interop::projection::ProjectedType;
    match ty {
        ProjectedType::Int | ProjectedType::RustInt(_) => {
            errors.insert("/core/errors::integer-conversion-overflow".to_owned());
        }
        ProjectedType::Char => {
            errors.insert("/core/errors::coercion-error".to_owned());
        }
        ProjectedType::Optional(item)
        | ProjectedType::Sequence { item, .. }
        | ProjectedType::Set { item, .. } => native_field_coercion_errors(item, errors),
        ProjectedType::Mapping { key, value, .. } => {
            native_field_coercion_errors(key, errors);
            native_field_coercion_errors(value, errors);
        }
        ProjectedType::Tuple(items) => {
            for item in items {
                native_field_coercion_errors(item, errors);
            }
        }
        _ => {}
    }
}

fn assignment_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    errors: &mut BTreeSet<String>,
) -> bool {
    let Some((target, value)) = node.assignment_target().zip(node.children.get(1)) else {
        return false;
    };
    if let [receiver, member_or_index] = target.children.as_slice()
        && matches!(
            target.kind,
            SyntaxKind::IndexExpression | SyntaxKind::MemberExpression
        )
        && let Ok(Some(receiver_type)) =
            infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
    {
        match (target.kind, receiver_type) {
            (SyntaxKind::IndexExpression, ValueType::List(item)) => {
                return destination_conversion_can_fail(unit, item.value_type_ref(), value);
            }
            (
                SyntaxKind::IndexExpression,
                ValueType::Map(key, item) | ValueType::UnorderedMap(key, item),
            ) => {
                // Index syntax here inserts a key; it does not perform a lookup.
                return destination_conversion_can_fail(
                    unit,
                    key.value_type_ref(),
                    member_or_index,
                ) || destination_conversion_can_fail(unit, item.value_type_ref(), value);
            }
            (SyntaxKind::MemberExpression, ValueType::Object(identity)) => {
                if let Some(projected) = super::objects::projected_stored_field_type(
                    package,
                    &identity,
                    node_text(&unit.source, member_or_index),
                ) {
                    native_field_coercion_errors(&projected, errors);
                }
            }
            _ => {}
        }
    }
    unit.inferred_value_type(target).is_some_and(|expected| {
        let expected = match &expected {
            ValueType::MutableReference(item) => item.value_type_ref(),
            _ => &expected,
        };
        destination_conversion_can_fail(unit, expected, value)
    })
}

fn local_call_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> BTreeSet<String> {
    if node.kind != SyntaxKind::CallExpression {
        return BTreeSet::new();
    }
    let mut errors = call_argument_errors(package, unit, node);
    if let Some(contract) =
        super::native_constructors::implicit_record_constructor(package, unit, node)
    {
        errors.extend(contract.escaping_throwables);
    }
    super::macros::input_conversion_errors(package, unit, node, &mut errors);
    if let Some(callee) = node.children.first()
        && callee.kind == SyntaxKind::MemberExpression
        && let [_, member] = callee.children.as_slice()
        && node_text(&unit.source, member) == "decode"
        && super::calls::selected_callable_contract(
            package,
            unit,
            node,
            crate::syntax::call_is_unsafe(node),
        )
        .is_none()
    {
        errors.insert("/core/errors::decode-error".to_owned());
    }
    if let Some(error) = numeric_coercion_error(package, unit, node) {
        errors.insert(error.to_owned());
    }
    if let Some(callee) = node.children.first()
        && callee.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = callee.children.as_slice()
        && node_text(&unit.source, member) == "replace"
        && infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
            .ok()
            .flatten()
            == Some(ValueType::Scalar(ScalarType::String))
        && let Some(arguments) = node.children.get(1)
        && arguments.children.len() == 2
    {
        let first = arguments.children[0]
            .children
            .last()
            .unwrap_or(&arguments.children[0]);
        let second = arguments.children[1]
            .children
            .last()
            .unwrap_or(&arguments.children[1]);
        let first_type = infer_value_type(unit, first, &unit.typed_bindings)
            .ok()
            .flatten();
        let second_type = infer_value_type(unit, second, &unit.typed_bindings)
            .ok()
            .flatten();
        let string = ValueType::Scalar(ScalarType::String);
        let is_string_list = |value: Option<&ValueType>| match value {
            Some(ValueType::StringList) => true,
            Some(ValueType::List(item)) => item.value_type_ref() == &string,
            _ => false,
        };
        if is_string_list(first_type.as_ref()) && is_string_list(second_type.as_ref()) {
            errors.insert("/core/errors::replace-error".to_owned());
        }
    }
    errors
}

fn local_builtin_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> BTreeSet<String> {
    let mut errors = local_call_errors(package, unit, node);
    if node.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = node.children.as_slice()
        && matches!(
            node_text(&unit.source, member),
            "round" | "floor" | "ceiling" | "truncate"
        )
        && matches!(
            infer_receiver_value_type(unit, receiver, &unit.typed_bindings),
            Ok(Some(ValueType::Scalar(
                ScalarType::Float32 | ScalarType::Float64
            )))
        )
    {
        errors.insert("/core/errors::integer-conversion-overflow".to_owned());
    }
    let conversion_can_fail = match node.kind {
        SyntaxKind::Binding => super::ownership::binding_initializer(node).is_some_and(|value| {
            super::bindings::declared_bindings_at_node(unit, node)
                .next()
                .is_some_and(|binding| {
                    destination_conversion_can_fail(unit, &binding.value_type, value)
                })
        }),
        SyntaxKind::Assignment => assignment_errors(package, unit, node, &mut errors),
        _ => false,
    };
    if conversion_can_fail {
        errors.insert("/core/errors::integer-conversion-overflow".to_owned());
    }
    if node.kind == SyntaxKind::ReturnStatement
        && let Some(value) = node.children.first()
        && let Some(function_span) = unit
            .enclosing_function_spans
            .get(&node.span.start)
            .copied()
            .flatten()
        && let Some(expected) = unit
            .functions
            .iter()
            .find(|contract| contract.span == function_span)
            .and_then(|contract| contract.return_type.as_ref())
        && destination_conversion_can_fail(unit, expected, value)
    {
        errors.insert("/core/errors::integer-conversion-overflow".to_owned());
    }
    errors
}

fn coercion_callback<'a>(unit: &SemanticUnit, node: &'a SyntaxNode) -> Option<&'a SyntaxNode> {
    if node.kind != SyntaxKind::CallExpression {
        return None;
    }
    let [callee, arguments] = node.children.as_slice() else {
        return None;
    };
    let [_, callback] = arguments.children.as_slice() else {
        return None;
    };
    let (receiver, CoercionPolicy::Default) = numeric_coercion_call(&unit.source, callee)? else {
        return None;
    };
    // Authored methods on nominal receivers are not builtin coercions.
    let receiver_type = infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
        .ok()
        .flatten()?;
    (!matches!(
        receiver_type,
        ValueType::Object(_) | ValueType::TypeParameter(_)
    ))
    .then(|| callback.children.last().unwrap_or(callback))
}

fn implicit_callbacks<'a>(
    unit: &'a SemanticUnit,
    node: &'a SyntaxNode,
) -> impl Iterator<Item = &'a SyntaxNode> {
    coercion_callback(unit, node).into_iter().chain(
        (node.kind == SyntaxKind::PipelineExpression)
            .then_some(node.children.as_slice())
            .into_iter()
            .flatten()
            .skip(1)
            .filter_map(|stage| {
                let [operation, arguments] = stage.children.as_slice() else {
                    return None;
                };
                matches!(node_text(&unit.source, operation), "filter" | "map")
                    .then(|| arguments.children.first())
                    .flatten()
            }),
    )
}

// Like indexed reads, list writes and removals have a runtime bounds check
// that can enter a local handler. This is not a new callable throws bound.
pub(crate) fn checks_list_bounds(unit: &SemanticUnit, node: &SyntaxNode) -> bool {
    let receiver = match node.kind {
        SyntaxKind::Assignment => node
            .assignment_target()
            .filter(|target| target.kind == SyntaxKind::IndexExpression)
            .and_then(|target| target.children.first()),
        SyntaxKind::CallExpression => node.children.first().and_then(|callee| {
            let [receiver, member] = callee.children.as_slice() else {
                return None;
            };
            (callee.kind == SyntaxKind::MemberExpression
                && matches!(node_text(&unit.source, member), "set" | "remove"))
            .then_some(receiver)
        }),
        _ => None,
    };
    receiver.is_some_and(|receiver| {
        matches!(
            infer_receiver_value_type(unit, receiver, &unit.typed_bindings),
            Ok(Some(ValueType::List(_)))
        )
    })
}

// Fixed-width checks can reach a local handler without changing the callable
// ABI. Adaptive errors are part of both the local CFG and the escaping set.
enum IntegerFailure {
    Fixed,
    Division,
    Shift { negative: bool, resource: bool },
}

fn integer_failure(unit: &SemanticUnit, node: &SyntaxNode) -> Option<IntegerFailure> {
    let (operation, value, argument) = match node.kind {
        SyntaxKind::BinaryExpression => {
            let scalar = scalar_type_at(unit, node)?;
            let binary = BinaryExpr::new(node, unit);
            if scalar != ScalarType::Int {
                return matches!(
                    binary.fixed_integer_arithmetic(unit, scalar),
                    Some(FixedIntegerArithmetic::Checked(_))
                )
                .then_some(IntegerFailure::Fixed);
            }
            (
                binary.operator.adaptive_arithmetic()?,
                binary.left,
                binary.right,
            )
        }
        SyntaxKind::PostfixExpression => {
            return scalar_type_at(unit, node.children.first()?)?
                .conforms_to(TypeCategory::FixedInteger)
                .then_some(IntegerFailure::Fixed);
        }
        SyntaxKind::CallExpression => {
            let callee = node.children.first()?;
            let BoundMethod {
                family: MemberFamily::Arithmetic(family),
                child,
                ..
            } = bound_method(&unit.source, callee)?
            else {
                return None;
            };
            // A policy child adds a member access: `value.add` vs `value.add.checked`.
            let mut receiver = &callee.children[0];
            if child != "default" {
                receiver = &receiver.children[0];
            }
            let ValueType::Scalar(scalar) =
                infer_receiver_value_type(unit, receiver, &unit.typed_bindings).ok()??
            else {
                return None;
            };
            if scalar.conforms_to(TypeCategory::FixedInteger) {
                return family
                    .fixed_helper_can_fail(child)
                    .then_some(IntegerFailure::Fixed);
            }
            if scalar != ScalarType::Int || child != "default" {
                return None;
            }
            let operation = AdaptiveIntegerArithmetic::for_family(family)?;
            let argument = node.children.get(1)?.children.first()?.children.last()?;
            (operation, receiver, argument)
        }
        _ => return None,
    };
    if !operation.is_shift() {
        return Some(IntegerFailure::Division);
    }
    let (negative, oversized) = shift_count_failures(unit, argument);
    let resource = oversized
        && operation == AdaptiveIntegerArithmetic::ShiftLeft
        && integer_literal(unit, value).is_none_or(|n| n.sign() != num_bigint::Sign::NoSign);
    (negative || resource).then_some(IntegerFailure::Shift { negative, resource })
}

fn integer_literal(unit: &SemanticUnit, node: &SyntaxNode) -> Option<BigInt> {
    let node = super::ungrouped_expression(node);
    if node.kind == SyntaxKind::Literal
        || (node.kind == SyntaxKind::UnaryExpression
            && node.children.last()?.kind == SyntaxKind::Literal)
    {
        return super::numeric::parse_integer_source_text(&unit.source, node);
    }
    None
}

fn shift_count_failures(unit: &SemanticUnit, count: &SyntaxNode) -> (bool, bool) {
    use terrane_int_support::MAX_MATERIALIZED_SHIFT_BITS;

    // Do not turn an infallible `uint8` shift into a throwing callback. Large
    // unsigned counts can fail on the left, but never on the right.
    if let Some(value) = integer_literal(unit, count) {
        let negative = value.sign() == num_bigint::Sign::Minus;
        return (
            negative,
            !negative
                && value
                    .to_usize()
                    .is_none_or(|n| n > MAX_MATERIALIZED_SHIFT_BITS),
        );
    }
    let Ok(Some(ValueType::Scalar(scalar))) =
        infer_receiver_value_type(unit, count, &unit.typed_bindings)
    else {
        return (true, true);
    };
    let signed = !scalar.conforms_to(TypeCategory::UnsignedFixedInteger);
    let oversized = fixed_integer_bits(scalar).is_none_or(|bits| {
        u32::from(bits) - u32::from(signed) > MAX_MATERIALIZED_SHIFT_BITS.ilog2()
    });
    (signed, oversized)
}

/// Other failures after operand evaluation, before writes commit. The CFG
/// handles list bounds separately because index conversion can also fail
/// between operands, and authored calls can throw after writing.
pub(crate) fn operation_may_fail_before_commit(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> bool {
    !local_builtin_errors(package, unit, node).is_empty()
        || integer_failure(unit, node).is_some()
        || implicit_callbacks(unit, node).any(|callback| {
            matches!(
                unit.inferred_value_type(callback),
                Some(ValueType::Function(_, _, effects)) if effects.requires_throwing_abi()
            )
        })
        || super::display::implicit_display_methods(package, unit, node)
            .into_iter()
            .any(|method| method.throws)
}

fn callable_expression_errors(
    unit: &SemanticUnit,
    callable: &SyntaxNode,
    inferred: &BTreeMap<FunctionKey, BTreeSet<String>>,
) -> BTreeSet<String> {
    fn resolve(
        unit: &SemanticUnit,
        callable: &SyntaxNode,
        inferred: &BTreeMap<FunctionKey, BTreeSet<String>>,
        visited: &mut BTreeSet<FunctionKey>,
    ) -> BTreeSet<String> {
        let callable = super::types::ungrouped_expression(callable);
        if !visited.insert(key(callable.span)) {
            return BTreeSet::new();
        }
        if callable.kind == SyntaxKind::Name {
            let name = node_text(&unit.source, callable);
            if let Some(binding) = unit.typed_bindings.iter().rev().find(|binding| {
                binding.name == name && binding.is_visible_at(unit.source.id(), callable.span.start)
            }) && let Some(initializer) = find_binding_initializer(&unit.tree.root, binding.span)
            {
                return resolve(unit, initializer, inferred, visited);
            }
            if let Some(contract) = resolved_function_contract(unit, name, callable.span.start) {
                return inferred
                    .get(&key(contract.span))
                    .cloned()
                    .unwrap_or_else(|| contract.escaping_throwables.clone());
            }
        }
        if callable.kind == SyntaxKind::AnonymousFunction
            && let Some(contract) = unit
                .functions
                .iter()
                .find(|contract| contract.span == callable.span)
        {
            return inferred
                .get(&key(contract.span))
                .cloned()
                .unwrap_or_else(|| contract.escaping_throwables.clone());
        }
        if callable.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = callable.children.as_slice()
            && let Ok(Some(ValueType::Object(identity))) =
                infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
            && let Some(contract) =
                object_method_contract(unit, &identity, node_text(&unit.source, member), false)
        {
            return inferred
                .get(&key(contract.span))
                .cloned()
                .unwrap_or_else(|| contract.escaping_throwables.clone());
        }
        match infer_value_type(unit, callable, &unit.typed_bindings) {
            Ok(Some(
                ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects),
            )) => effects.possible_throwables(),
            _ => BTreeSet::new(),
        }
    }

    resolve(unit, callable, inferred, &mut BTreeSet::new())
}

pub(crate) fn task_transfer_source<'a>(
    unit: &SemanticUnit,
    mut value: &'a SyntaxNode,
) -> &'a SyntaxNode {
    loop {
        match (value.kind, value.children.as_slice()) {
            (SyntaxKind::GroupExpression, [inner]) => value = inner,
            (SyntaxKind::UnaryExpression, [_, operand])
                if unary_operator_text(unit, value).as_deref() == Some("move") =>
            {
                value = operand;
            }
            _ => return value,
        }
    }
}

fn task_expression_throwables_with_inferred(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    expression: &SyntaxNode,
    inferred: &BTreeMap<FunctionKey, BTreeSet<String>>,
) -> BTreeSet<String> {
    fn from_binding(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        binding_span: Span,
        inferred: &BTreeMap<FunctionKey, BTreeSet<String>>,
        visited: &mut BTreeSet<Span>,
    ) -> BTreeSet<String> {
        if !visited.insert(binding_span) {
            return BTreeSet::new();
        }
        let Some(initializer) = find_binding_initializer(&unit.tree.root, binding_span) else {
            return BTreeSet::new();
        };
        from_value(package, unit, initializer, inferred, visited)
    }

    fn from_value(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        value: &SyntaxNode,
        inferred: &BTreeMap<FunctionKey, BTreeSet<String>>,
        visited: &mut BTreeSet<Span>,
    ) -> BTreeSet<String> {
        let value = task_transfer_source(unit, value);
        if value.kind == SyntaxKind::Name {
            if let Some(origins) = unit.flow_read_bindings.get(&span_key(value.span)) {
                return origins
                    .iter()
                    .flat_map(|origin| from_binding(package, unit, *origin, inferred, visited))
                    .collect();
            }
            if let Some(identity) = unit.flow_binding_ids.get(&span_key(value.span)).copied() {
                return from_binding(package, unit, identity, inferred, visited);
            }
            let name = node_text(&unit.source, value);
            if let Some(binding) = unit.typed_bindings.iter().rev().find(|binding| {
                binding.name == name && binding.is_visible_at(unit.source.id(), value.span.start)
            }) {
                return from_binding(package, unit, binding.span, inferred, visited);
            }
        }
        if value.kind == SyntaxKind::CallExpression
            && let Some(callee) = value.children.first()
        {
            return callable_expression_errors(unit, callee, inferred);
        }
        escaping_throwables(package, unit, value, inferred)
    }

    let mut visited = BTreeSet::new();
    if let Some(origins) = unit.flow_read_bindings.get(&span_key(expression.span)) {
        return origins
            .iter()
            .flat_map(|origin| from_binding(package, unit, *origin, inferred, &mut visited))
            .collect();
    }
    from_value(package, unit, expression, inferred, &mut visited)
}

pub(crate) fn task_expression_throwables(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    expression: &SyntaxNode,
) -> BTreeSet<String> {
    task_expression_throwables_with_inferred(package, unit, expression, &BTreeMap::new())
}

enum EscapingTraversal {
    Complete(BTreeSet<String>),
    Children(BTreeSet<String>, usize),
}

pub(super) fn escaping_throwables(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    inferred: &BTreeMap<FunctionKey, BTreeSet<String>>,
) -> BTreeSet<String> {
    let (mut errors, skip) = match escaping_node_errors(package, unit, node, inferred) {
        EscapingTraversal::Complete(errors) => return errors,
        EscapingTraversal::Children(errors, skip) => (errors, skip),
    };
    for child in node.children.iter().skip(skip) {
        errors.extend(escaping_throwables(package, unit, child, inferred));
    }
    errors
}

#[inline(never)]
#[expect(
    clippy::too_many_lines,
    reason = "canonical escaping effects combine evaluation, deferred tasks, and protected catches"
)]
fn escaping_node_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    inferred: &BTreeMap<FunctionKey, BTreeSet<String>>,
) -> EscapingTraversal {
    if matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    ) {
        return EscapingTraversal::Complete(BTreeSet::new());
    }
    if node.kind == SyntaxKind::ThrowStatement {
        return EscapingTraversal::Complete(direct_errors(package, unit, node));
    }
    let mut local_errors = local_builtin_errors(package, unit, node);
    match integer_failure(unit, node) {
        Some(IntegerFailure::Division) => {
            local_errors.insert("/core/errors::division-by-zero".to_owned());
        }
        Some(IntegerFailure::Shift { negative, resource }) => {
            if negative {
                local_errors.insert("/core/errors::negative-shift-count".to_owned());
            }
            if resource {
                local_errors.insert("/core/errors::resource-error".to_owned());
            }
        }
        Some(IntegerFailure::Fixed) | None => {}
    }
    if let Some(plan) = unit.checked_native_await_at(node.span) {
        if let Some(error) = &plan.result_error {
            local_errors.insert(
                package
                    .projection
                    .projected_error_identity(error)
                    .map_or_else(
                        || "/core/errors::dependency-error".to_owned(),
                        |(namespace, name)| format!("{namespace}::{name}"),
                    ),
            );
        }
        // Construction and evaluation of the operand still run synchronously.
        return EscapingTraversal::Children(local_errors, 0);
    }
    for callback in implicit_callbacks(unit, node) {
        local_errors.extend(callable_expression_errors(unit, callback, inferred));
    }
    for method in super::display::implicit_display_methods(package, unit, node) {
        local_errors.extend(
            inferred
                .get(&key(method.span))
                .cloned()
                .unwrap_or_else(|| method.escaping_throwables.clone()),
        );
    }
    if node.kind == SyntaxKind::CallExpression
        && let Some(callee) = node.children.first()
        && callee.kind == SyntaxKind::StaticMemberExpression
        && let Some(contract) = super::namespaces::function_contract_for_call_with_safety(
            package,
            unit,
            callee,
            crate::syntax::call_is_unsafe(node),
        )
    {
        let mut errors = inferred
            .get(&key(contract.span))
            .cloned()
            .unwrap_or_default();
        errors.extend(local_errors);
        return EscapingTraversal::Children(errors, 1);
    }
    if node.kind == SyntaxKind::CallExpression
        && let Some(callee) = node.children.first()
        && callee.kind == SyntaxKind::MemberExpression
    {
        if let Some(contract) = super::calls::selected_callable_contract(
            package,
            unit,
            node,
            crate::syntax::call_is_unsafe(node),
        ) {
            local_errors.extend(
                inferred
                    .get(&key(contract.span))
                    .unwrap_or(&contract.escaping_throwables)
                    .iter()
                    .cloned(),
            );
        }
        return EscapingTraversal::Children(local_errors, 0);
    }
    if node.kind == SyntaxKind::CallExpression
        && let Some(callee) = node.children.first()
        && callee.kind == SyntaxKind::Name
        && let Some(symbol) =
            package.resolve_name_at(unit, callee.span.start, node_text(&unit.source, callee))
        && symbol.kind == SymbolKind::Function
        && let Some(span) = symbol.declaration_span
    {
        let mut errors = inferred.get(&key(span)).cloned().unwrap_or_default();
        errors.extend(local_errors);
        return EscapingTraversal::Children(errors, 1);
    }
    if node.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, node).as_deref() == Some("await")
        && let Some(task) = node.children.last()
        && matches!(
            infer_value_type(unit, task, &unit.typed_bindings),
            Ok(Some(ValueType::Task(_, _)))
        )
    {
        let mut errors = local_errors;
        errors.extend(task_expression_throwables_with_inferred(
            package, unit, task, inferred,
        ));
        return EscapingTraversal::Complete(errors);
    }
    if node.kind == SyntaxKind::CallExpression
        && let Some(callee) = node.children.first()
        && matches!(callee.kind, SyntaxKind::Name | SyntaxKind::MemberExpression)
        && matches!(
            infer_value_type(unit, callee, &unit.typed_bindings),
            Ok(Some(ValueType::Function(..) | ValueType::AsyncFunction(..)))
        )
    {
        let mut errors = callable_expression_errors(unit, callee, inferred);
        errors.extend(local_errors);
        return EscapingTraversal::Children(errors, 1);
    }
    if node.kind == SyntaxKind::TryStatement {
        let mut errors = node.children.first().map_or_else(BTreeSet::new, |block| {
            escaping_throwables(package, unit, block, inferred)
        });
        let mut clauses_finished = false;
        let mut handler_errors = BTreeSet::new();
        for child in node.children.iter().skip(1) {
            if child.kind == SyntaxKind::CatchClause {
                let mut descriptors = child
                    .children
                    .iter()
                    .take_while(|candidate| candidate.kind == SyntaxKind::Name)
                    .peekable();
                if descriptors.peek().is_none() {
                    errors.clear();
                }
                for descriptor in descriptors {
                    if let Some(symbol) = package.resolve_name_at(
                        unit,
                        descriptor.span.start,
                        node_text(&unit.source, descriptor),
                    ) {
                        if symbol.identity == "/core/errors::throwable" {
                            errors.clear();
                        } else {
                            errors.remove(&symbol.identity);
                        }
                    }
                }
                if let Some(block) = child.children.last() {
                    handler_errors.extend(escaping_throwables(package, unit, block, inferred));
                }
                clauses_finished = true;
            } else if child.kind == SyntaxKind::FinallyClause
                && let Some(block) = child.children.last()
            {
                errors.append(&mut handler_errors);
                let finally_errors = escaping_throwables(package, unit, block, inferred);
                if super::scope_validation::block_may_fall_through(block) {
                    errors.extend(finally_errors);
                } else {
                    errors = finally_errors;
                }
            } else if !clauses_finished {
                errors.extend(escaping_throwables(package, unit, child, inferred));
            }
        }
        errors.extend(handler_errors);
        return EscapingTraversal::Complete(errors);
    }
    EscapingTraversal::Children(local_errors, 0)
}
#[expect(
    clippy::too_many_lines,
    reason = "the fixed-point call graph and its local traversals form one auditable effect analysis"
)]
pub(super) fn infer_throwing_effects(package: &mut SemanticPackage) -> Result<(), SemanticFailure> {
    let mut inferred_throwables = BTreeMap::<FunctionKey, BTreeSet<String>>::new();
    let mut bodies = BTreeMap::<FunctionKey, (usize, SyntaxNode)>::new();
    for (unit_index, unit) in package.units.iter().enumerate() {
        for contract in unit
            .functions
            .iter()
            .filter(|contract| contract.span.file == unit.source.id())
        {
            // Opaque native and interface calls carry the producer's declared bound;
            // neither has an authored body whose effects can be inferred here.
            if unit.namespace.starts_with("/deps/")
                || contract.owner_identity.as_ref().is_some_and(|owner| {
                    unit.descriptors.iter().any(|descriptor| {
                        descriptor.identity == *owner && descriptor.kind == ObjectKind::Interface
                    })
                })
            {
                inferred_throwables.insert(
                    key(contract.span),
                    contract
                        .thrown_types
                        .iter()
                        .filter_map(|value| match value {
                            ValueType::Object(identity) => Some(identity.qualified_base()),
                            _ => None,
                        })
                        .collect(),
                );
                continue;
            }
            let Some(function) = find_node_by_span(&unit.tree.root, contract.span) else {
                continue;
            };
            let function_key = key(function.span);
            bodies.insert(function_key, (unit_index, function.clone()));
            let function_throwables = function
                .children
                .iter()
                .flat_map(|child| direct_errors(package, unit, child))
                .collect();
            inferred_throwables.insert(function_key, function_throwables);
        }
    }

    loop {
        let mut changed = false;
        for function in bodies.keys() {
            let (unit_index, body) = &bodies[function];
            let unit = &package.units[*unit_index];
            let combined_throwables = body
                .children
                .iter()
                .flat_map(|child| escaping_throwables(package, unit, child, &inferred_throwables))
                .collect::<BTreeSet<_>>();
            if combined_throwables != inferred_throwables[function] {
                inferred_throwables.insert(*function, combined_throwables);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for unit in &package.units {
        if unit.namespace.starts_with("/deps/") {
            // Generated signatures use a fallback bound; projection owns the exact error.
            continue;
        }
        for contract in unit
            .functions
            .iter()
            .filter(|contract| contract.span.file == unit.source.id())
        {
            let Some(ValueType::Object(bound)) = contract.thrown_types.first() else {
                continue;
            };
            let bound_identity = bound.qualified_base();
            for identity in inferred_throwables
                .get(&key(contract.span))
                .into_iter()
                .flatten()
            {
                let actual = identity
                    .rsplit_once("::")
                    .map_or(identity.as_str(), |(_, name)| name);
                let compatible = bound_identity == "/core/errors::throwable"
                    || &bound_identity == identity
                    || identity_implements(package, identity, &bound_identity);
                if !compatible {
                    return Err(failure(
                        &unit.source,
                        "T0027",
                        format!(
                            "`{actual}` may escape `{}` but does not satisfy its `throws {bound}` contract",
                            contract.name
                        ),
                        contract.span,
                    ));
                }
            }
        }
    }

    for unit in &mut package.units {
        for contract in &mut unit.functions {
            contract.escaping_throwables = inferred_throwables
                .get(&key(contract.span))
                .cloned()
                .unwrap_or_default();
            // A native member's paired ABI can be infallible even when its caller-side
            // argument conversions are not. Its declared `throws` is produced separately.
            if !contract
                .owner_identity
                .as_ref()
                .is_some_and(|owner| owner.namespace.starts_with("/deps/"))
            {
                contract.throws = !contract.escaping_throwables.is_empty();
            }
        }
    }
    Ok(())
}
