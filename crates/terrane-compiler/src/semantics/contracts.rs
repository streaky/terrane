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
    package: &SemanticPackage,
    unit: &SemanticUnit,
    aliases: &mut BTreeMap<String, Vec<DescriptorAlias>>,
    functions: &mut Vec<FunctionContract>,
) -> Result<(), SemanticFailure> {
    for node in &unit.tree.root.children {
        collect_type_node(package, unit, node, aliases, functions, None, true)?;
    }
    Ok(())
}

fn collect_type_node(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    aliases: &mut BTreeMap<String, Vec<DescriptorAlias>>,
    functions: &mut Vec<FunctionContract>,
    scope: Option<usize>,
    top_level: bool,
) -> Result<(), SemanticFailure> {
    let enclosing_span = scope.map(|index| functions[index].span);
    if let Some((name, alias)) = descriptor_alias(unit, node, aliases, enclosing_span) {
        aliases.entry(name).or_default().push(alias);
    }
    let mut child_scope = scope;
    if is_function_node(node) {
        let visible = visible_descriptor_aliases(aliases, unit.source.id(), node.span.start);
        functions.push(if top_level {
            super::source_call_interface::check_top_level(&package.identity, unit, node, &visible)?
        } else {
            analyze_function_contract(unit, node, &visible, scope.is_some())?
        });
        child_scope = Some(functions.len() - 1);
    } else if node.kind == SyntaxKind::ReturnStatement
        && !node.children.is_empty()
        && !package.projection.dependencies.is_empty()
        && let Some(index) = scope
    {
        let contract = &mut functions[index];
        // A header cache hit must not decide a body-dependent result. Only
        // the innermost body's own value returns ask for native inference;
        // the producer graph must close the result before it can be used.
        if contract.return_type.is_none()
            && !contract.is_async
            && !matches!(contract.name.as_str(), "construct" | "destruct" | "main")
        {
            contract.return_type = Some(super::types::unresolved_invocation_result());
        }
    }
    for child in &node.children {
        collect_type_node(package, unit, child, aliases, functions, child_scope, false)?;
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
        let item_type = iterable_item_type(matches.package, unit, collection_type).map_err(
            |(code, message, span)| {
                failure(&unit.source, code, message, span.unwrap_or(collection.span))
            },
        )?;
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
            let bound = declared_value_type(unit, type_node, aliases)?;
            if !matches!(bound, ValueType::Object(_) | ValueType::TypeParameter(_)) {
                return Err(failure(
                    &unit.source,
                    "T0027",
                    "`throws` upper bound must be a throwable object type",
                    type_node.span,
                ));
            }
            thrown_types.push(bound);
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
                .is_some_and(|ty| super::has_explicit_loans(ty, &|_| false))
        });
    let static_class_result = if is_static
        && matches!(&return_type, Some(ValueType::Object(returned))
            if owner_identity.as_ref() == Some(returned))
    {
        super::objects::class_factory_result(unit, node)
    } else {
        StaticClassResult::Declared
    };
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
        async_writer_lenders: Vec::new(),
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
        static_class_result,
        written_invocation_mode,
        exact_invocation_mode,
        exported,
    })
}

type FunctionKey = (u32, usize, usize);

fn key(span: Span) -> FunctionKey {
    (span.file, span.start, span.end)
}

const THROWABLE: &str = "/core/errors::throwable";
const INDEX_ERROR: &str = "/core/errors::index-error";
const MISSING_KEY: &str = "/core/errors::missing-key";
const ARITHMETIC_OVERFLOW: &str = "/core/errors::arithmetic-overflow";
const DIVISION_BY_ZERO: &str = "/core/errors::division-by-zero";
const NEGATIVE_SHIFT_COUNT: &str = "/core/errors::negative-shift-count";
const RESOURCE_ERROR: &str = "/core/errors::resource-error";

fn thrown_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    caught: &BTreeSet<String>,
) -> BTreeSet<String> {
    let Some(error) = node.children.first() else {
        return caught.clone();
    };
    if let Ok(Some(ValueType::Object(identity))) =
        infer_value_type(unit, error, &unit.typed_bindings)
    {
        return BTreeSet::from([identity.qualified_base()]);
    }
    let error = error.type_designator_head().unwrap_or(error);
    let descriptor = if error.kind == SyntaxKind::CallExpression {
        error.children.first().unwrap_or(error)
    } else {
        error
    };
    let descriptor = descriptor.type_designator_head().unwrap_or(descriptor);
    let descriptor = if descriptor.kind == SyntaxKind::ConstructionExpression {
        descriptor.children.first().unwrap_or(descriptor)
    } else {
        descriptor
    };
    let descriptor = descriptor.type_designator_head().unwrap_or(descriptor);
    package
        .resolve_name_at(
            unit,
            descriptor.span.start,
            node_text(&unit.source, descriptor),
        )
        .map(|symbol| symbol.identity.clone())
        .into_iter()
        .collect()
}

/// Only errors from the protected body enter these handlers. A bare throw
/// forwards the subset selected here, never errors raised by a sibling catch.
fn take_caught_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    clause: &SyntaxNode,
    pending: &mut EscapingErrors,
) -> BTreeSet<String> {
    let mut descriptors = clause
        .children
        .iter()
        .take_while(|child| child.kind == SyntaxKind::Name)
        .peekable();
    if descriptors.peek().is_none() {
        return pending.take_all();
    }
    let mut caught = BTreeSet::new();
    for descriptor in descriptors {
        if let Some(symbol) = package.resolve_name_at(
            unit,
            descriptor.span.start,
            node_text(&unit.source, descriptor),
        ) {
            if symbol.identity == THROWABLE {
                caught.extend(pending.take_all());
                break;
            }
            let runtime_check = pending.runtime_checks.remove(symbol.identity.as_str());
            if let Some(identity) = pending.declared.take(&symbol.identity) {
                caught.insert(identity);
            } else if runtime_check || pending.declared.contains(THROWABLE) {
                // An opaque throwable source can contain this exact runtime
                // kind; retain its residual broad effect for subsequent clauses.
                caught.insert(symbol.identity.clone());
            }
        }
    }
    caught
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
    let callee = callee.type_designator_head()?;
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

// Contextual conversion happens as each value is evaluated. The escaping
// set needs only the error kind; flow needs each individual evaluation site.
fn destination_conversions(
    unit: &SemanticUnit,
    expected: &ValueType,
    value: &SyntaxNode,
    report: &mut dyn FnMut(Span),
) {
    if value.kind == SyntaxKind::GroupExpression
        && let [grouped] = value.children.as_slice()
    {
        return destination_conversions(unit, expected, grouped, report);
    }
    if let ValueType::Optional(inner) = expected {
        return destination_conversions(unit, inner, value, report);
    }
    if let ValueType::Scalar(destination) = expected {
        if contextual_constant(&unit.source, value, *destination).is_some() {
            return;
        }
        let Ok(Some(ValueType::Scalar(source))) =
            infer_value_type(unit, value, &unit.typed_bindings)
        else {
            return;
        };
        if source == ScalarType::Int
            && matches!(
                destination,
                ScalarType::Uint64 | ScalarType::Uint128 | ScalarType::Int128
            )
            && builtin_length(unit, value)
        {
            return;
        }
        if numeric_conversion_can_fail(source, *destination) {
            report(value.span);
        }
        return;
    }
    let [callee, arguments] = value.children.as_slice() else {
        return;
    };
    if value.kind != SyntaxKind::CallExpression {
        return;
    }
    let Some(identity) = collection_constructor_identity(unit, callee, &unit.typed_bindings) else {
        return;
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
        ) => {
            for argument in &arguments.children {
                destination_conversions(
                    unit,
                    item.value_type_ref(),
                    argument.children.last().unwrap_or(argument),
                    report,
                );
            }
        }
        ("entry", ValueType::Entry(key, entry_value)) => {
            for (argument, item) in arguments.children.iter().zip([key, entry_value]) {
                destination_conversions(
                    unit,
                    item.value_type_ref(),
                    argument.children.last().unwrap_or(argument),
                    report,
                );
            }
        }
        (
            "map" | "unordered-map",
            ValueType::Map(key, map_value) | ValueType::UnorderedMap(key, map_value),
        ) => {
            for argument in &arguments.children {
                let value = argument.children.last().unwrap_or(argument);
                if argument.children.len() < 2
                    && matches!(
                        infer_value_type(unit, value, &unit.typed_bindings),
                        Ok(Some(ValueType::Entry(_, _)))
                    )
                {
                    destination_conversions(
                        unit,
                        &ValueType::Entry(key.clone(), map_value.clone()),
                        value,
                        report,
                    );
                } else {
                    destination_conversions(unit, map_value.value_type_ref(), value, report);
                }
            }
        }
        _ => {}
    }
}

fn collection_argument_errors(
    unit: &SemanticUnit,
    callee: &SyntaxNode,
    arguments: &SyntaxNode,
    report: &mut dyn FnMut(Span),
) -> BTreeSet<String> {
    let mut errors = BTreeSet::new();
    if let Ok(Some((_, receiver, member))) =
        collection_member_call(unit, callee, &unit.typed_bindings)
    {
        let mut argument = |index: usize, expected: &ElementType| {
            if let Some(argument) = arguments.children.get(index) {
                destination_conversions(
                    unit,
                    expected.value_type_ref(),
                    argument.children.last().unwrap_or(argument),
                    report,
                );
            }
        };
        match (&receiver, member.as_str()) {
            (ValueType::List(item), "append")
            | (
                ValueType::Set(item) | ValueType::UnorderedSet(item),
                "add" | "contains" | "remove",
            ) => argument(0, item),
            (ValueType::List(item), "set") => argument(1, item),
            (ValueType::Map(key, value) | ValueType::UnorderedMap(key, value), "set") => {
                argument(0, key);
                argument(1, value);
            }
            (
                ValueType::Map(key, _) | ValueType::UnorderedMap(key, _),
                "get" | "get.checked" | "remove" | "remove.checked",
            ) => {
                argument(0, key);
                if member == "remove" {
                    errors.insert("/core/errors::missing-key".to_owned());
                }
            }
            _ => {}
        }
    }
    errors
}

fn call_argument_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    report: &mut dyn FnMut(Span),
) -> BTreeSet<String> {
    if node.kind != SyntaxKind::CallExpression {
        return BTreeSet::new();
    }
    let [callee, arguments] = node.children.as_slice() else {
        return BTreeSet::new();
    };
    let errors = collection_argument_errors(unit, callee, arguments, report);
    if arguments.children.is_empty() {
        return errors;
    }
    let head = callee.type_designator_head().unwrap_or(callee);
    let is_unsafe = crate::syntax::call_is_unsafe(node) || crate::syntax::call_is_unsafe(head);
    let Some(contract) = direct_callable_contract(package, unit, head, is_unsafe) else {
        callable_argument_conversions(unit, callee, arguments, report);
        return errors;
    };
    // A method or constructor's declaration can be monomorphic while its
    // owner supplies type arguments. Use the destinations lowering selected.
    let specialized = (!contract.generic_parameters.is_empty()
        || contract.owner_identity.as_ref().is_some_and(|owner| {
            package
                .find_nominal_descriptor(owner, |descriptor| {
                    !descriptor.generic_parameters.is_empty()
                })
                .is_some()
        }))
    .then(|| super::calls::selected_callable_contract(package, unit, node, is_unsafe))
    .flatten();
    let parameters = &specialized.as_ref().unwrap_or(contract).parameters;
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
        if let Some(expected) = parameter.and_then(ParameterContract::element_value_type) {
            destination_conversions(unit, &expected, value, report);
        }
    }
    errors
}

fn callable_argument_conversions(
    unit: &SemanticUnit,
    callee: &SyntaxNode,
    arguments: &SyntaxNode,
    report: &mut dyn FnMut(Span),
) {
    // Callable values carry destinations but no parameter names. Each
    // argument in the variadic tail converts to the element type.
    if let Some(
        ValueType::Function(parameters, _, _) | ValueType::AsyncFunction(parameters, _, _, _),
    ) = unit.inferred_value_type(callee)
    {
        let variadic = parameters
            .last()
            .filter(|parameter| parameter.is_variadic());
        for (index, argument) in arguments.children.iter().enumerate() {
            if let Some(parameter) = parameters.get(index).or(variadic) {
                destination_conversions(
                    unit,
                    parameter.value_type_ref(),
                    argument.children.last().unwrap_or(argument),
                    report,
                );
            }
        }
    }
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
    report: &mut dyn FnMut(Span),
) {
    let Some((target, value)) = node.assignment_target().zip(node.children.get(1)) else {
        return;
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
                return destination_conversions(unit, item.value_type_ref(), value, report);
            }
            (
                SyntaxKind::IndexExpression,
                ValueType::Map(key, item) | ValueType::UnorderedMap(key, item),
            ) => {
                // Index syntax here inserts a key; it does not perform a lookup.
                destination_conversions(unit, key.value_type_ref(), member_or_index, report);
                return destination_conversions(unit, item.value_type_ref(), value, report);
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
    if let Some(expected) = unit.inferred_value_type(target) {
        let expected = match &expected {
            ValueType::MutableReference(item) => item.value_type_ref(),
            _ => &expected,
        };
        destination_conversions(unit, expected, value, report);
    }
}

fn local_call_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    report: &mut dyn FnMut(Span),
) -> BTreeSet<String> {
    if node.kind != SyntaxKind::CallExpression {
        return BTreeSet::new();
    }
    let mut errors = call_argument_errors(package, unit, node, report);
    let callee = node
        .children
        .first()
        .and_then(SyntaxNode::type_designator_head);
    if let Some(callee) = callee
        && callee.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = callee.children.as_slice()
        && node_text(&unit.source, member) == "radix"
        && matches!(infer_receiver_value_type(unit, receiver, &unit.typed_bindings),
            Ok(Some(ValueType::Scalar(scalar))) if scalar == ScalarType::String || scalar.is_integer())
    {
        errors.insert("/core/errors::coercion-error".to_owned());
    }
    if let Some(contract) =
        super::native_constructors::implicit_record_constructor(package, unit, node)
    {
        errors.extend(contract.escaping_throwables);
    }
    super::macros::input_conversion_errors(package, unit, node, &mut errors);
    if let Some(callee) = callee
        && callee.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = callee.children.as_slice()
        && node_text(&unit.source, member) == "decode"
        && matches!(
            infer_receiver_value_type(unit, receiver, &unit.typed_bindings),
            Ok(Some(ValueType::Scalar(ScalarType::Bytes)))
        )
    {
        errors.insert("/core/errors::decode-error".to_owned());
    }
    if let Some(error) = numeric_coercion_error(package, unit, node) {
        errors.insert(error.to_owned());
    }
    if let Some(callee) = callee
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
    report: &mut dyn FnMut(Span),
) -> BTreeSet<String> {
    let mut errors = local_call_errors(package, unit, node, report);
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
    match node.kind {
        SyntaxKind::Binding => {
            if let Some(value) = super::ownership::binding_initializer(node)
                && let Some(binding) = super::bindings::declared_bindings_at_node(unit, node).next()
            {
                destination_conversions(unit, &binding.value_type, value, report);
            }
        }
        SyntaxKind::Assignment => assignment_errors(package, unit, node, &mut errors, report),
        _ => {}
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
    {
        destination_conversions(unit, expected, value, report);
    }
    errors
}

fn conversion_callback<'a>(unit: &SemanticUnit, node: &'a SyntaxNode) -> Option<&'a SyntaxNode> {
    if node.kind != SyntaxKind::CallExpression {
        return None;
    }
    let [callee, arguments] = node.children.as_slice() else {
        return None;
    };
    let callee = callee.type_designator_head()?;
    if callee.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = callee.children.as_slice()
        && node_text(&unit.source, member) == "parse"
        && let [callback] = arguments.children.as_slice()
        && matches!(
            infer_receiver_value_type(unit, receiver, &unit.typed_bindings),
            Ok(Some(ValueType::Scalar(ScalarType::String)))
        )
    {
        return callback.children.last();
    }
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
    conversion_callback(unit, node).into_iter().chain(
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

// These operations already report runtime errors to a local handler without
// requiring a throwing callable ABI. Explicit rethrow promotes a matched
// runtime error to an escaping effect.
fn lookup_runtime_error(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    report: &mut dyn FnMut(Span),
) -> Option<&'static str> {
    match node.kind {
        SyntaxKind::IndexExpression => {
            let [receiver, _] = node.children.as_slice() else {
                return None;
            };
            match infer_receiver_value_type(unit, receiver, &unit.typed_bindings).ok()?? {
                ValueType::Map(..) | ValueType::UnorderedMap(..) => Some(MISSING_KEY),
                _ => Some(INDEX_ERROR),
            }
        }
        SyntaxKind::Assignment => {
            let target = node.assignment_target()?;
            if target.kind == SyntaxKind::IndexExpression
                && let [receiver, index] = target.children.as_slice()
                && matches!(
                    infer_receiver_value_type(unit, receiver, &unit.typed_bindings),
                    Ok(Some(ValueType::List(_)))
                )
            {
                // Index conversion precedes the RHS; bounds checking follows it.
                report(index.span);
                Some(INDEX_ERROR)
            } else {
                None
            }
        }
        SyntaxKind::CallExpression => {
            let [callee, arguments] = node.children.as_slice() else {
                return None;
            };
            let callee = callee.type_designator_head()?;
            let [receiver, member] = callee.children.as_slice() else {
                return None;
            };
            if callee.kind != SyntaxKind::MemberExpression {
                return None;
            }
            let name = node_text(&unit.source, member);
            if !matches!(name, "get" | "remove" | "set") {
                return None;
            }
            match (
                infer_receiver_value_type(unit, receiver, &unit.typed_bindings).ok()??,
                name,
            ) {
                (ValueType::List(_), "set") => {
                    if let Some(index) = arguments.children.first() {
                        report(index.span);
                    }
                    Some(INDEX_ERROR)
                }
                (ValueType::List(_), "remove" | "get") | (ValueType::Tuple(..), "get") => {
                    Some(INDEX_ERROR)
                }
                (ValueType::Map(..) | ValueType::UnorderedMap(..), "get") => Some(MISSING_KEY),
                _ => None,
            }
        }
        _ => None,
    }
}

fn runtime_check(unit: &SemanticUnit, node: &SyntaxNode, report: &mut dyn FnMut(Span)) -> bool {
    if node.kind == SyntaxKind::IndexExpression
        || lookup_runtime_error(unit, node, report).is_some()
    {
        return true;
    }
    if node.kind != SyntaxKind::CallExpression {
        return false;
    }
    let Some(callee) = node
        .children
        .first()
        .and_then(SyntaxNode::type_designator_head)
    else {
        return false;
    };
    let range = match callee.children.as_slice() {
        [receiver, member]
            if callee.kind == SyntaxKind::MemberExpression
                && node_text(&unit.source, member) == "through" =>
        {
            receiver
        }
        _ => callee,
    };
    resolved_compiler_object_identity(unit, range) == Some("/core/collections::range")
}

// Fixed-width checks can reach a local handler without changing the callable
// ABI. Adaptive errors are part of both the local CFG and the escaping set.
enum IntegerFailure {
    Fixed([Option<&'static str>; 3]),
    Division,
    Shift { negative: bool, resource: bool },
}

fn fixed_integer_errors(
    operation: Option<AdaptiveIntegerArithmetic>,
    scalar: ScalarType,
    default: bool,
    unit: &SemanticUnit,
    argument: Option<&SyntaxNode>,
) -> IntegerFailure {
    use AdaptiveIntegerArithmetic as Op;

    let signed = !scalar.conforms_to(TypeCategory::UnsignedFixedInteger);
    if matches!(operation, Some(Op::Divide | Op::Remainder | Op::DivRem)) {
        return IntegerFailure::Fixed([
            Some(DIVISION_BY_ZERO),
            (default && signed).then_some(ARITHMETIC_OVERFLOW),
            None,
        ]);
    }
    if matches!(operation, Some(Op::ShiftLeft | Op::ShiftRight)) {
        let (negative, unrepresentable, out_of_width) = if let Some(argument) = argument
            && let Some(Ok(ContextualConstant::Integer(count))) =
                contextual_constant(&unit.source, argument, ScalarType::Int)
        {
            let negative = count.sign() == num_bigint::Sign::Minus;
            let count = count.to_u32();
            (
                negative,
                !negative && count.is_none(),
                count
                    .zip(fixed_integer_bits(scalar))
                    .is_some_and(|(count, width)| count >= u32::from(width)),
            )
        } else {
            let count_type = argument.and_then(|argument| scalar_type_at(unit, argument));
            let count_signed =
                count_type.is_none_or(|ty| !ty.conforms_to(TypeCategory::UnsignedFixedInteger));
            (
                count_signed,
                count_type
                    .and_then(fixed_integer_bits)
                    .is_none_or(|bits| bits - u16::from(count_signed) > 32),
                true,
            )
        };
        return IntegerFailure::Fixed([
            negative.then_some(NEGATIVE_SHIFT_COUNT),
            (unrepresentable || (default && operation == Some(Op::ShiftRight) && out_of_width))
                .then_some(RESOURCE_ERROR),
            (default && operation == Some(Op::ShiftLeft)).then_some(ARITHMETIC_OVERFLOW),
        ]);
    }
    IntegerFailure::Fixed([Some(ARITHMETIC_OVERFLOW), None, None])
}

fn integer_failure(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Option<IntegerFailure> {
    let (operation, value, argument) = match node.kind {
        SyntaxKind::BinaryExpression => {
            let scalar = scalar_type_at(unit, node)?;
            let binary = BinaryExpr::new(node, unit);
            if scalar != ScalarType::Int {
                return matches!(
                    binary.fixed_integer_arithmetic(unit, scalar),
                    Some(FixedIntegerArithmetic::Checked(_))
                )
                .then(|| {
                    fixed_integer_errors(
                        binary.operator.adaptive_arithmetic(),
                        scalar,
                        true,
                        unit,
                        Some(binary.right),
                    )
                });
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
                .then_some(IntegerFailure::Fixed([
                    Some(ARITHMETIC_OVERFLOW),
                    None,
                    None,
                ]));
        }
        SyntaxKind::CallExpression => {
            let callee = node.children.first()?.type_designator_head()?;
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
                return family.fixed_helper_can_fail(child).then(|| {
                    fixed_integer_errors(
                        AdaptiveIntegerArithmetic::for_family(family),
                        scalar,
                        child == "default",
                        unit,
                        node.children
                            .get(1)
                            .and_then(|arguments| arguments.children.first()?.children.last()),
                    )
                });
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
    adaptive_integer_failure(package, unit, operation, value, argument)
}

pub(crate) fn adaptive_integer_may_fail(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    operation: AdaptiveIntegerArithmetic,
    value: &SyntaxNode,
    argument: &SyntaxNode,
) -> bool {
    adaptive_integer_failure(package, unit, operation, value, argument).is_some()
}

fn adaptive_integer_failure(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    operation: AdaptiveIntegerArithmetic,
    value: &SyntaxNode,
    argument: &SyntaxNode,
) -> Option<IntegerFailure> {
    if !operation.is_shift() {
        return contextual_int(package, unit, argument)
            .is_none_or(|n| n.sign() == num_bigint::Sign::NoSign)
            .then_some(IntegerFailure::Division);
    }
    let (negative, oversized) = shift_count_failures(package, unit, argument);
    let resource = oversized
        && operation == AdaptiveIntegerArithmetic::ShiftLeft
        && contextual_int(package, unit, value)
            .is_none_or(|n| n.sign() != num_bigint::Sign::NoSign);
    (negative || resource).then_some(IntegerFailure::Shift { negative, resource })
}

fn contextual_int(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Option<BigInt> {
    IntegerProof {
        package,
        declarations: BTreeMap::new(),
    }
    .expression(unit, node, ScalarType::Int, 0)
}

struct IntegerProof<'a> {
    package: &'a SemanticPackage,
    // Unknown results also stand in for declarations on the active path.
    declarations: BTreeMap<Span, Option<BigInt>>,
}

impl IntegerProof<'_> {
    fn expression(
        &mut self,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        destination: ScalarType,
        depth: usize,
    ) -> Option<BigInt> {
        // Alias chains need not be bounded by the parser's expression depth.
        if depth == 128 {
            return None;
        }
        let node = super::types::ungrouped_expression(node);
        if let Some(constant) = contextual_constant(&unit.source, node, destination) {
            return match constant.ok()? {
                ContextualConstant::Integer(value) => Some(value),
                _ => None,
            };
        }
        let depth = depth + 1;
        let value = match node.kind {
            SyntaxKind::Name => self.initializer(unit, node, depth)?,
            SyntaxKind::UnaryExpression => {
                let operator = node.unary_operator_text(unit.source.text())?;
                if !matches!(operator, "-" | "~") {
                    return None;
                }
                let operand = node.children.last()?;
                let scalar = scalar_type_at(unit, operand).filter(|ty| ty.is_integer())?;
                let value = self.expression(unit, operand, scalar, depth)?;
                let result = if operator == "-" {
                    -value
                } else if let Some(bits) = fixed_integer_bits(scalar)
                    .filter(|_| scalar.conforms_to(TypeCategory::UnsignedFixedInteger))
                {
                    ((BigInt::from(1_u8) << usize::from(bits)) - 1_u8) ^ value
                } else {
                    !value
                };
                super::numeric::check_integer_range(&unit.source, scalar, &result, node.span)
                    .ok()?;
                result
            }
            SyntaxKind::BinaryExpression => self.binary(unit, node, depth)?,
            _ => return None,
        };
        super::numeric::check_integer_range(&unit.source, destination, &value, node.span).ok()?;
        Some(value)
    }

    fn initializer(
        &mut self,
        unit: &SemanticUnit,
        name: &SyntaxNode,
        depth: usize,
    ) -> Option<BigInt> {
        let symbol =
            self.package
                .resolve_name_at(unit, name.span.start, node_text(&unit.source, name))?;
        let span = symbol.declaration_span?;
        let key = span_key(name.span);
        if symbol.kind != SymbolKind::Binding
            || unit
                .flow_binding_ids
                .get(&key)
                .is_some_and(|id| *id != span)
            || unit
                .flow_read_bindings
                .get(&key)
                .is_some_and(|origins| origins.iter().any(|origin| *origin != span))
        {
            return None;
        }
        if let Some(result) = self.declarations.get(&span) {
            return result.clone();
        }
        let defining_unit = if span.file == unit.source.id() {
            unit
        } else {
            self.package
                .units
                .iter()
                .find(|unit| unit.source.id() == span.file)?
        };
        let declaration = super::scopes::find_binding_declaration(&defining_unit.tree.root, span)?;
        if !declaration.children.iter().any(|child| {
            child.kind == SyntaxKind::DeclarationQualifier
                && node_text(&defining_unit.source, child) == "constant"
        }) {
            return None;
        }
        let ValueType::Scalar(scalar) = defining_unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == span)?
            .value_type
        else {
            return None;
        };
        if !scalar.is_integer() {
            return None;
        }
        let name_index = declaration
            .children
            .iter()
            .position(|child| child.kind == SyntaxKind::Name)?;
        let initializer =
            crate::checked_program::stmt::binding_initializer(declaration, name_index)?;
        self.declarations.insert(span, None);
        let result = self.expression(defining_unit, initializer, scalar, depth);
        self.declarations.insert(span, result.clone());
        result
    }

    fn binary(&mut self, unit: &SemanticUnit, node: &SyntaxNode, depth: usize) -> Option<BigInt> {
        use crate::checked_program::expr::BinaryOperator as Op;
        // A named expression DAG can expand to numbers arbitrarily larger
        // than its source. Decline expensive speculative folds.
        const MAX_PROOF_BITS: u64 = 4096;

        let scalar = scalar_type_at(unit, node).filter(|ty| ty.is_integer())?;
        let BinaryExpr {
            left,
            operator,
            right,
            ..
        } = BinaryExpr::new(node, unit);
        let (token, shift) = match operator {
            Op::Add => ("+", false),
            Op::Subtract => ("-", false),
            Op::Multiply => ("*", false),
            Op::Divide => ("/", false),
            Op::Remainder => ("%", false),
            Op::BitAnd => ("&", false),
            Op::BitOr => ("|", false),
            Op::BitXor => ("^", false),
            Op::ShiftLeft => ("<<", true),
            Op::ShiftRight => (">>", true),
            _ => return None,
        };
        let left = self.expression(unit, left, scalar, depth)?;
        let width = fixed_integer_bits(scalar);
        let right_type = if shift && width.is_some() {
            scalar_type_at(unit, right).filter(|ty| ty.is_integer())?
        } else {
            scalar
        };
        let right = self.expression(unit, right, right_type, depth)?;
        if shift && width.is_some_and(|bits| right.to_u16().is_none_or(|count| count >= bits)) {
            return None;
        }
        if operator == Op::Remainder && right.to_i8() == Some(-1) && width.is_some() {
            // Checked fixed-width remainder, like division, can fail on MIN / -1.
            super::numeric::check_integer_range(&unit.source, scalar, &(-&left), node.span).ok()?;
        }
        if left.bits().max(right.bits()) > MAX_PROOF_BITS
            || (operator == Op::ShiftLeft
                && left.sign() != num_bigint::Sign::NoSign
                && right.to_u64().is_none_or(|count| count > MAX_PROOF_BITS))
        {
            return None;
        }
        let ContextualConstant::Integer(value) =
            super::numeric::fold_integer_constant(&unit.source, node.span, token, left, right)
                .ok()?
        else {
            return None;
        };
        super::numeric::check_integer_range(&unit.source, scalar, &value, node.span).ok()?;
        Some(value)
    }
}

fn shift_count_failures(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    count: &SyntaxNode,
) -> (bool, bool) {
    use terrane_int_support::MAX_MATERIALIZED_SHIFT_BITS;

    // Do not turn an infallible `uint8` shift into a throwing callback. Large
    // unsigned counts can fail on the left, but never on the right.
    if let Some(value) = contextual_int(package, unit, count) {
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

/// Storage planning needs the union of all precommit edges.
pub(crate) fn operation_may_fail_before_commit(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> bool {
    let mut conversion = false;
    precommit_failures(package, unit, node, &mut |_| conversion = true) || conversion
}

/// Report operand-local failure sites separately from the final check.
/// Authored calls can also throw after writing; flow handles those at the call.
pub(super) fn precommit_failures(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    report: &mut dyn FnMut(Span),
) -> bool {
    let errors = local_builtin_errors(package, unit, node, report);
    super::display::implicit_display_methods(package, unit, node, |operand, receiver, method| {
        if method.throws || package.trait_carrier_throws(unit, receiver, method) {
            report(operand);
        }
    });
    runtime_check(unit, node, report)
        || !errors.is_empty()
        || integer_failure(package, unit, node).is_some()
        || implicit_callbacks(unit, node).any(|callback| {
            matches!(
                unit.inferred_value_type(callback),
                Some(ValueType::Function(_, _, effects)) if effects.requires_throwing_abi()
            ) || function_contract_for_call(package, unit, callback)
                .is_some_and(|contract| contract.throws && !contract.is_async)
        })
}

pub(super) fn direct_callable_contract<'a>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    head: &SyntaxNode,
    is_unsafe: bool,
) -> Option<&'a FunctionContract> {
    if head.kind == SyntaxKind::AnonymousFunction {
        return unit
            .functions
            .iter()
            .find(|contract| contract.span == head.span);
    }
    if head.kind == SyntaxKind::Name
        && (unit.flow_binding_ids.contains_key(&span_key(head.span))
            || !is_unsafe
                && !package
                    .resolve_name_at(unit, head.span.start, node_text(&unit.source, head))
                    .is_some_and(|symbol| symbol.kind == SymbolKind::Function))
    {
        return None;
    }
    super::namespaces::function_contract_for_call_with_safety(package, unit, head, is_unsafe)
}

fn callable_bound_errors(
    unit: &SemanticUnit,
    callable: &SyntaxNode,
    deferred: Option<bool>,
) -> BTreeSet<String> {
    match infer_value_type(unit, callable, &unit.typed_bindings) {
        Ok(Some(ValueType::Function(_, _, effects))) if deferred != Some(true) => {
            effects.possible_throwables()
        }
        Ok(Some(ValueType::AsyncFunction(_, _, _, effects))) if deferred != Some(false) => {
            effects.possible_throwables()
        }
        _ => BTreeSet::new(),
    }
}

struct EffectSources<'a> {
    bodies: &'a BTreeMap<FunctionKey, BTreeSet<String>>,
    trait_slots: Option<&'a super::objects::TraitSlotEffects>,
}

impl EffectSources<'_> {
    fn body<'a>(&'a self, contract: &'a FunctionContract) -> &'a BTreeSet<String> {
        self.bodies
            .get(&key(contract.span))
            .unwrap_or(&contract.escaping_throwables)
    }

    fn member_slot<'a>(
        &'a self,
        unit: &'a SemanticUnit,
        receiver: &SyntaxNode,
        contract: &FunctionContract,
    ) -> Option<&'a BTreeSet<String>> {
        if contract.is_static
            || self
                .trait_slots
                .map_or(unit.trait_slot_effects.is_empty(), BTreeMap::is_empty)
        {
            return None;
        }
        let receiver = super::namespaces::instance_call_identity(unit, receiver)?;
        self.slot(unit, &receiver, contract)
    }

    fn slot<'a>(
        &'a self,
        unit: &'a SemanticUnit,
        receiver: &ObjectIdentity,
        contract: &FunctionContract,
    ) -> Option<&'a BTreeSet<String>> {
        if let Some(slots) = self.trait_slots {
            slots.get(&super::objects::trait_slot(unit, receiver, contract)?)
        } else {
            unit.trait_slot_errors(receiver, contract)
        }
    }
}

fn selected_body_errors(
    unit: &SemanticUnit,
    head: &SyntaxNode,
    contract: &FunctionContract,
    inferred: &EffectSources<'_>,
) -> BTreeSet<String> {
    if head.kind == SyntaxKind::MemberExpression
        && !contract.thrown_types.is_empty()
        && let Some(owner) = &contract.owner_identity
        && !owner.namespace.starts_with("/deps/")
        && super::member_inference::descriptor_contract(unit, owner)
            .is_some_and(|descriptor| descriptor.kind == ObjectKind::Interface)
        && let Ok(Some(
            ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects),
        )) = super::member_inference::infer_member_value_type(unit, head, &unit.typed_bindings)
    {
        // An opaque interface slot supplies its written bound. Specialize it
        // at the member selection, whether called there or captured first.
        return effects.possible_throwables();
    }
    let mut errors = inferred.body(contract).clone();
    if head.kind == SyntaxKind::MemberExpression
        && let Some(receiver) = head.children.first()
        && let Some(slot) = inferred.member_slot(unit, receiver, contract)
    {
        errors.extend(slot.iter().cloned());
    }
    errors
}

fn list_callable_receiver<'a>(
    unit: &SemanticUnit,
    value: &'a SyntaxNode,
) -> Option<&'a SyntaxNode> {
    let receiver = match (value.kind, value.children.as_slice()) {
        (SyntaxKind::IndexExpression, [receiver, _]) => receiver,
        (SyntaxKind::CallExpression, [callee, _]) => {
            let callee = callee.type_designator_head()?;
            let [receiver, member] = callee.children.as_slice() else {
                return None;
            };
            if callee.kind != SyntaxKind::MemberExpression
                || !matches!(node_text(&unit.source, member), "get" | "remove")
            {
                return None;
            }
            receiver
        }
        _ => return None,
    };
    matches!(
        infer_receiver_value_type(unit, receiver, &unit.typed_bindings),
        Ok(Some(ValueType::List(_)))
    )
    .then_some(receiver)
}

fn callable_expression_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    callable: &SyntaxNode,
    inferred: &EffectSources<'_>,
    deferred: Option<bool>,
) -> BTreeSet<String> {
    let mut errors = BTreeSet::new();
    let mut visited = BTreeSet::new();
    let mut pending = vec![(callable, false)];
    while let Some((callable, list_items)) = pending.pop() {
        let callable = task_transfer_source(unit, callable);
        let Some(head) = callable.type_designator_head() else {
            continue;
        };
        if list_items
            && head.kind == SyntaxKind::UnaryExpression
            && unary_operator_text(unit, head).as_deref() == Some("ref")
            && let Some(operand) = head.children.last()
        {
            pending.push((operand, true));
            continue;
        }
        if head.kind == SyntaxKind::Name {
            if let Some(origins) = unit.flow_read_bindings.get(&span_key(head.span)) {
                for &origin in origins {
                    if visited.insert((origin, list_items)) {
                        if let Some(value) = find_binding_initializer(&unit.tree.root, origin) {
                            pending.push((value, list_items));
                        } else if !list_items {
                            errors.extend(callable_bound_errors(unit, callable, deferred));
                        }
                    }
                }
                continue;
            }
            let name = node_text(&unit.source, head);
            if let Some(binding) = unit.typed_bindings.iter().rev().find(|binding| {
                binding.name == name && binding.is_visible_at(unit.source.id(), head.span.start)
            }) && let Some(initializer) = find_binding_initializer(&unit.tree.root, binding.span)
            {
                if visited.insert((binding.span, list_items)) {
                    pending.push((initializer, list_items));
                }
                continue;
            }
        }
        if list_items {
            if head.kind == SyntaxKind::CallExpression
                && super::collections::collection_constructor_identity(
                    unit,
                    head,
                    &unit.typed_bindings,
                )
                .is_some_and(|identity| matches!(identity, "list" | "/core/collections::list"))
                && let [_, arguments] = head.children.as_slice()
            {
                pending.extend(
                    arguments
                        .children
                        .iter()
                        .filter_map(|argument| argument.children.last())
                        .map(|value| (value, false)),
                );
            }
        } else if let Some(contract) = direct_callable_contract(package, unit, head, false) {
            if deferred.is_none_or(|deferred| deferred == contract.is_async) {
                errors.extend(selected_body_errors(unit, head, contract, inferred));
            }
        } else {
            errors.extend(callable_bound_errors(unit, callable, deferred));
            // The list's provisional element type predates inferred function
            // effects. Follow its reaching literals in the same fixed point.
            if let Some(receiver) = list_callable_receiver(unit, head) {
                pending.push((receiver, true));
            }
        }
    }
    errors
}

fn invocation_body_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    inferred: &EffectSources<'_>,
    deferred: bool,
) -> BTreeSet<String> {
    let Some(callee) = node.children.first() else {
        return BTreeSet::new();
    };
    let Some(head) = callee.type_designator_head() else {
        return BTreeSet::new();
    };
    let is_unsafe = crate::syntax::call_is_unsafe(node)
        || crate::syntax::call_is_unsafe(callee)
        || crate::syntax::call_is_unsafe(head);
    if let Some(contract) = direct_callable_contract(package, unit, head, is_unsafe) {
        if contract.is_async != deferred {
            return BTreeSet::new();
        }
        return selected_body_errors(unit, head, contract, inferred);
    }
    callable_expression_errors(package, unit, callee, inferred, Some(deferred))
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
    inferred: &EffectSources<'_>,
) -> BTreeSet<String> {
    fn from_binding(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        binding_span: Span,
        inferred: &EffectSources<'_>,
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
        inferred: &EffectSources<'_>,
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
        if value.kind == SyntaxKind::CallExpression {
            return invocation_body_errors(package, unit, value, inferred, true);
        }
        BTreeSet::new()
    }

    from_value(package, unit, expression, inferred, &mut BTreeSet::new())
}

pub(crate) fn task_expression_throwables(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    expression: &SyntaxNode,
) -> BTreeSet<String> {
    task_expression_throwables_with_inferred(
        package,
        unit,
        expression,
        &EffectSources {
            bodies: &BTreeMap::new(),
            trait_slots: None,
        },
    )
}

#[derive(Default)]
struct EscapingErrors {
    declared: BTreeSet<String>,
    runtime_checks: BTreeSet<&'static str>,
}

impl EscapingErrors {
    fn append(&mut self, other: Self) {
        self.declared.extend(other.declared);
        self.runtime_checks.extend(other.runtime_checks);
    }

    fn take_all(&mut self) -> BTreeSet<String> {
        let mut all = std::mem::take(&mut self.declared);
        all.extend(
            std::mem::take(&mut self.runtime_checks)
                .into_iter()
                .map(str::to_owned),
        );
        all
    }
}

enum EscapingTraversal {
    Complete(EscapingErrors),
    Children(BTreeSet<String>),
}

pub(super) fn escaping_throwables(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    inferred: &BTreeMap<FunctionKey, BTreeSet<String>>,
) -> BTreeSet<String> {
    escaping_with_caught(
        package,
        unit,
        node,
        &EffectSources {
            bodies: inferred,
            trait_slots: None,
        },
        &BTreeSet::new(),
        false,
    )
    .declared
}

fn escaping_with_caught(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    inferred: &EffectSources<'_>,
    caught: &BTreeSet<String>,
    observe_runtime_checks: bool,
) -> EscapingErrors {
    let declared = match escaping_node_errors(
        package,
        unit,
        node,
        inferred,
        caught,
        observe_runtime_checks,
    ) {
        EscapingTraversal::Complete(errors) => return errors,
        EscapingTraversal::Children(errors) => errors,
    };
    let mut errors = EscapingErrors {
        declared,
        runtime_checks: BTreeSet::new(),
    };
    if observe_runtime_checks && let Some(error) = lookup_runtime_error(unit, node, &mut |_| {}) {
        errors.runtime_checks.insert(error);
    }
    match integer_failure(package, unit, node) {
        Some(IntegerFailure::Fixed(kinds)) if observe_runtime_checks => {
            errors.runtime_checks.extend(kinds.into_iter().flatten());
        }
        Some(IntegerFailure::Division) => {
            errors.declared.insert(DIVISION_BY_ZERO.to_owned());
        }
        Some(IntegerFailure::Shift { negative, resource }) => {
            if negative {
                errors.declared.insert(NEGATIVE_SHIFT_COUNT.to_owned());
            }
            if resource {
                errors.declared.insert(RESOURCE_ERROR.to_owned());
            }
        }
        _ => {}
    }
    for (index, child) in node.children.iter().enumerate() {
        // Callee wrappers carry type arguments, not evaluated operands. The
        // normalized head can still evaluate a receiver or a computed callable.
        let child = if index == 0 && node.kind == SyntaxKind::CallExpression {
            child.type_designator_head().unwrap_or(child)
        } else {
            child
        };
        errors.append(escaping_with_caught(
            package,
            unit,
            child,
            inferred,
            caught,
            observe_runtime_checks,
        ));
    }
    errors
}

#[inline(never)]
fn escaping_node_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    inferred: &EffectSources<'_>,
    caught: &BTreeSet<String>,
    observe_runtime_checks: bool,
) -> EscapingTraversal {
    if matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    ) {
        return EscapingTraversal::Complete(EscapingErrors::default());
    }
    if node.kind == SyntaxKind::ThrowStatement {
        // Evaluate the throwable (including constructor arguments) before
        // producing the error envelope. Either can transfer control.
        return EscapingTraversal::Children(thrown_errors(package, unit, node, caught));
    }
    let mut conversion = false;
    let mut local_errors = local_builtin_errors(package, unit, node, &mut |_| conversion = true);
    if conversion {
        local_errors.insert("/core/errors::integer-conversion-overflow".to_owned());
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
        return EscapingTraversal::Children(local_errors);
    }
    for callback in implicit_callbacks(unit, node) {
        local_errors.extend(callable_expression_errors(
            package, unit, callback, inferred, None,
        ));
    }
    super::display::implicit_display_methods(package, unit, node, |_, receiver, method| {
        local_errors.extend(inferred.body(method).iter().cloned());
        let receiver = match receiver {
            ValueType::Reference(item)
            | ValueType::MutableReference(item)
            | ValueType::SharedReference(item) => item.value_type_ref(),
            receiver => receiver,
        };
        if let ValueType::Object(identity) = receiver
            && let Some(slot) = inferred.slot(unit, identity, method)
        {
            local_errors.extend(slot.iter().cloned());
        }
    });
    if node.kind == SyntaxKind::CallExpression {
        local_errors.extend(invocation_body_errors(package, unit, node, inferred, false));
    }
    if node.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, node).as_deref() == Some("await")
        && let Some(task) = node.children.last()
    {
        // The deferred body and the operand (receiver, arguments, conversions)
        // are distinct effects. The normal child walk still evaluates the latter.
        local_errors.extend(task_expression_throwables_with_inferred(
            package, unit, task, inferred,
        ));
    }
    if node.kind == SyntaxKind::TryStatement {
        return EscapingTraversal::Complete(escaping_try_errors(
            package,
            unit,
            node,
            inferred,
            caught,
            observe_runtime_checks,
        ));
    }
    EscapingTraversal::Children(local_errors)
}

fn escaping_try_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    inferred: &EffectSources<'_>,
    caught: &BTreeSet<String>,
    observe_runtime_checks: bool,
) -> EscapingErrors {
    let protected = observe_runtime_checks
        || node
            .children
            .iter()
            .any(|child| child.kind == SyntaxKind::CatchClause);
    let mut pending = EscapingErrors::default();
    let mut handlers = EscapingErrors::default();
    for child in &node.children {
        match child.kind {
            SyntaxKind::CatchClause => {
                let matched = take_caught_errors(package, unit, child, &mut pending);
                if let Some(block) = child.children.last() {
                    handlers.append(escaping_with_caught(
                        package,
                        unit,
                        block,
                        inferred,
                        &matched,
                        observe_runtime_checks,
                    ));
                }
            }
            SyntaxKind::FinallyClause => {
                if let Some(block) = child.children.last() {
                    let finally = escaping_with_caught(
                        package,
                        unit,
                        block,
                        inferred,
                        caught,
                        observe_runtime_checks,
                    );
                    if !super::scope_validation::block_may_fall_through(block) {
                        return finally;
                    }
                    handlers.append(finally);
                }
            }
            _ => pending.append(escaping_with_caught(
                package, unit, child, inferred, caught, protected,
            )),
        }
    }
    pending.append(handlers);
    pending
}

pub(super) fn throwable_fits_bound(package: &SemanticPackage, identity: &str, bound: &str) -> bool {
    bound == "/core/errors::throwable"
        || identity == bound
        || identity_implements(package, identity, bound)
}

#[expect(
    clippy::too_many_lines,
    reason = "the fixed-point call graph and its local traversals form one auditable effect analysis"
)]
pub(super) fn infer_throwing_effects(
    package: &mut SemanticPackage,
    overrides: &super::objects::OverrideEffectEdges,
) -> Result<(), SemanticFailure> {
    let mut inferred_throwables = BTreeMap::<FunctionKey, BTreeSet<String>>::new();
    let mut bodies = BTreeMap::<FunctionKey, (usize, &SyntaxNode)>::new();
    let mut written_abis = BTreeSet::new();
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
                if contract.throws {
                    written_abis.insert(contract.span);
                }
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
            bodies.insert(function_key, (unit_index, function));
            // Direct and transitive errors use the same catch and finally rules.
            inferred_throwables.insert(function_key, BTreeSet::new());
        }
    }
    let trait_slots_bottom_up = overrides.trait_slots_bottom_up();
    let mut trait_slots = super::objects::TraitSlotEffects::new();
    // Body effects are distinct from the slot reached by a call. Only
    // overriding implementations can add errors beyond the selected body.
    let mut overridden_bodies = BTreeMap::new();

    loop {
        let mut changed = false;
        for &slot in &trait_slots_bottom_up {
            let errors = overrides.traits[&slot]
                .iter()
                .flat_map(|child| {
                    trait_slots.get(child).into_iter().flatten().chain(
                        inferred_throwables
                            .get(&key(child.1))
                            .filter(|_| slot.1 != child.1)
                            .into_iter()
                            .flatten(),
                    )
                })
                .cloned()
                .collect::<BTreeSet<_>>();
            if trait_slots
                .get(&slot)
                .map_or(!errors.is_empty(), |previous| previous != &errors)
            {
                if errors.is_empty() {
                    trait_slots.remove(&slot);
                } else {
                    trait_slots.insert(slot, errors);
                }
                changed = true;
            }
        }
        for function in bodies.keys() {
            let (unit_index, body) = &bodies[function];
            let unit = &package.units[*unit_index];
            let combined_throwables = body
                .children
                .iter()
                .flat_map(|child| {
                    escaping_with_caught(
                        package,
                        unit,
                        child,
                        &EffectSources {
                            bodies: &inferred_throwables,
                            trait_slots: Some(&trait_slots),
                        },
                        &BTreeSet::new(),
                        false,
                    )
                    .declared
                })
                .collect::<BTreeSet<_>>();
            let combined_throwables =
                if let Some(overriding) = overrides.declarations.get(&body.span) {
                    let mut slot_throwables = overriding
                        .iter()
                        .flat_map(|implementation| {
                            inferred_throwables
                                .get(&key(implementation.1))
                                .into_iter()
                                .flatten()
                                .chain(trait_slots.get(implementation).into_iter().flatten())
                        })
                        .filter(|error| !combined_throwables.contains(*error))
                        .cloned()
                        .collect::<BTreeSet<_>>();
                    if slot_throwables.is_empty() {
                        overridden_bodies.remove(function);
                        combined_throwables
                    } else {
                        slot_throwables.extend(combined_throwables.iter().cloned());
                        overridden_bodies.insert(*function, combined_throwables);
                        slot_throwables
                    }
                } else {
                    combined_throwables
                };
            if combined_throwables != inferred_throwables[function] {
                inferred_throwables.insert(*function, combined_throwables);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut trait_overrides = BTreeMap::<Span, BTreeSet<_>>::new();
    for ((_, method), children) in &overrides.traits {
        for &child in children {
            if child.1 != *method {
                trait_overrides.entry(*method).or_default().insert(child);
            }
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
            let declaration = key(contract.span);
            for identity in overridden_bodies
                .get(&declaration)
                .or_else(|| inferred_throwables.get(&declaration))
                .into_iter()
                .flatten()
            {
                let actual = identity
                    .rsplit_once("::")
                    .map_or(identity.as_str(), |(_, name)| name);
                if !throwable_fits_bound(package, identity, &bound_identity) {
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
            for implementation in overrides
                .declarations
                .get(&contract.span)
                .into_iter()
                .chain(trait_overrides.get(&contract.span))
                .flatten()
            {
                let Some(incompatible) = inferred_throwables
                    .get(&key(implementation.1))
                    .into_iter()
                    .flatten()
                    .chain(trait_slots.get(implementation).into_iter().flatten())
                    .find(|identity| !throwable_fits_bound(package, identity, &bound_identity))
                else {
                    continue;
                };
                let implementation = implementation.1;
                let implementation_unit = package
                    .units
                    .iter()
                    .find(|unit| unit.source.id() == implementation.file)
                    .expect("class override source belongs to the semantic package");
                return Err(failure(
                    &implementation_unit.source,
                    "T0027",
                    format!(
                        "override of `{}` may throw `{incompatible}`, outside the base slot's `throws {bound}` contract",
                        contract.name
                    ),
                    implementation,
                ));
            }
        }
    }

    let trait_slots = std::sync::Arc::new(trait_slots);
    for unit in &mut package.units {
        unit.trait_slot_effects = trait_slots.clone();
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
                contract.throws = written_abis.contains(&contract.span)
                    || !contract.escaping_throwables.is_empty();
            }
        }
    }
    Ok(())
}
