use super::prelude::*;

/// `throws E` constrains E even without an explicit `implements throwable`.
/// Propagate that requirement back through forwarding declarations before
/// validating applications. Parameter spans identify the same binder in aliases.
pub(super) fn infer_error_bounds(package: &mut SemanticPackage) -> Result<(), SemanticFailure> {
    let mut effects = package
        .units
        .iter()
        .filter(|unit| !unit.namespace.starts_with("/deps/"))
        .flat_map(|unit| {
            unit.local_functions().filter_map(move |function| {
                let ValueType::TypeParameter(name) = function.thrown_types.first()? else {
                    return None;
                };
                Some((unit, function, name))
            })
        })
        .peekable();
    if effects.peek().is_none() {
        return Ok(());
    }

    let declarations = package.units.iter().flat_map(|unit| {
        unit.descriptors.iter().filter(move |object| {
            object.span.file == unit.source.id() && !object.generic_parameters.is_empty()
        })
    });
    let parameters = declarations
        .clone()
        .map(|object| (object.identity.nominal_key(), &object.generic_parameters))
        .collect::<BTreeMap<_, _>>();
    let throwable = ObjectIdentity::new("/core/errors", "throwable");
    let mut pending = Vec::new();
    for (unit, function, name) in effects {
        let parameter = function
            .generic_parameters
            .iter()
            .find(|p| p.name == *name)
            .or_else(|| {
                let owner = function.owner_identity.as_ref()?;
                parameters
                    .get(&owner.nominal_key())?
                    .iter()
                    .find(|p| p.name == *name)
            })
            .or_else(|| unit.type_parameter_at(function.span.start, name));
        let Some(parameter) = parameter else {
            return Err(failure(
                &unit.source,
                "T0027",
                format!("unresolved error parameter `{name}`"),
                function.span,
            ));
        };
        if let Some(bound) = &parameter.bound
            && !super::types::object_types_compatible(&unit.descriptors, &throwable, bound)
        {
            return Err(failure(
                &unit.source,
                "T0027",
                format!("`throws {name}` requires a throwable type parameter"),
                parameter.span,
            ));
        }
        pending.push(parameter.span);
    }
    let mut forwarded = BTreeMap::<Span, Vec<Span>>::new();
    for object in declarations {
        for relation in object.interfaces.iter().chain(&object.base) {
            let Some(target) = parameters.get(&relation.nominal_key()) else {
                continue;
            };
            for (slot, argument) in target.iter().zip(&relation.type_arguments) {
                if let ValueType::TypeParameter(name) = argument
                    && let Some(parameter) =
                        object.generic_parameters.iter().find(|p| p.name == *name)
                {
                    forwarded.entry(slot.span).or_default().push(parameter.span);
                }
            }
        }
    }
    let mut required = BTreeSet::new();
    while let Some(span) = pending.pop() {
        if required.insert(span)
            && let Some(dependents) = forwarded.remove(&span)
        {
            pending.extend(dependents);
        }
    }
    for unit in &mut package.units {
        let functions = unit
            .functions
            .iter_mut()
            .flat_map(|f| &mut f.generic_parameters);
        let objects = unit
            .descriptors
            .iter_mut()
            .flat_map(|d| &mut d.generic_parameters);
        for parameter in functions.chain(objects) {
            if parameter.bound.is_none() && required.contains(&parameter.span) {
                parameter.bound = Some(throwable.clone());
            }
        }
    }
    Ok(())
}

fn enclosing_parameters(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    declaration: &SyntaxNode,
    names: &mut BTreeSet<String>,
) {
    if node.span.start > declaration.span.start || node.span.end < declaration.span.end {
        return;
    }
    if (node.kind != declaration.kind || node.span != declaration.span)
        && matches!(
            node.kind,
            SyntaxKind::ClassDeclaration
                | SyntaxKind::InterfaceDeclaration
                | SyntaxKind::TraitDeclaration
                | SyntaxKind::EnumDeclaration
        )
        && let Some(list) = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::TypeParameterList)
    {
        names.extend(
            list.children
                .iter()
                .filter_map(|parameter| {
                    parameter
                        .children
                        .iter()
                        .find(|part| part.kind == SyntaxKind::Name)
                })
                .map(|name| node_text(&unit.source, name).to_owned()),
        );
    }
    for child in &node.children {
        enclosing_parameters(unit, child, declaration, names);
    }
}
pub(super) fn generic_parameters(
    unit: &SemanticUnit,
    declaration: &SyntaxNode,
    aliases: &BTreeMap<String, ScalarType>,
    visible_objects: &BTreeMap<String, ObjectIdentity>,
) -> Result<Vec<GenericParameterContract>, SemanticFailure> {
    let Some(list) = declaration
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::TypeParameterList)
    else {
        return Ok(Vec::new());
    };
    let mut enclosing_names = BTreeSet::new();
    enclosing_parameters(unit, &unit.tree.root, declaration, &mut enclosing_names);
    let mut names = BTreeSet::new();
    list.children
        .iter()
        .map(|parameter| {
            let name_node = parameter
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::Name)
                .ok_or_else(|| {
                    failure(
                        &unit.source,
                        "T0001",
                        "type parameter requires a name",
                        parameter.span,
                    )
                })?;
            let name = node_text(&unit.source, name_node).to_owned();
            if enclosing_names.contains(&name) {
                return Err(failure(
                    &unit.source,
                    "T0001",
                    format!("type parameter `{name}` cannot shadow an enclosing type parameter"),
                    name_node.span,
                ));
            }
            if !names.insert(name.clone()) {
                return Err(failure(
                    &unit.source,
                    "T0001",
                    format!("type parameter `{name}` is declared more than once"),
                    name_node.span,
                ));
            }
            let bound = if let Some(node) = parameter
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::TypeExpression)
            {
                match super::types::declared_value_type_with_visible_objects(
                    unit,
                    node,
                    aliases,
                    visible_objects,
                )? {
                    ValueType::Object(identity) => {
                        if !identity.type_arguments.is_empty() || identity.application.is_some() {
                            return Err(failure(
                                &unit.source,
                                "T0001",
                                "type parameter bounds must name an unapplied nominal interface",
                                node.span,
                            ));
                        }
                        Some(identity)
                    }
                    _ => {
                        return Err(failure(
                            &unit.source,
                            "T0001",
                            "type parameter bound must name an interface",
                            node.span,
                        ));
                    }
                }
            } else {
                None
            };
            Ok(GenericParameterContract {
                name,
                span: name_node.span,
                bound,
            })
        })
        .collect()
}

pub(super) fn lexical_type_parameter(unit: &SemanticUnit, position: usize, name: &str) -> bool {
    fn visit(unit: &SemanticUnit, node: &SyntaxNode, position: usize, name: &str) -> bool {
        if node.span.start <= position
            && position <= node.span.end
            && matches!(
                node.kind,
                SyntaxKind::FunctionDeclaration
                    | SyntaxKind::ClassDeclaration
                    | SyntaxKind::InterfaceDeclaration
                    | SyntaxKind::TraitDeclaration
                    | SyntaxKind::EnumDeclaration
            )
            && node.children.iter().any(|child| {
                child.kind == SyntaxKind::TypeParameterList
                    && child.children.iter().any(|parameter| {
                        parameter
                            .children
                            .iter()
                            .find(|part| part.kind == SyntaxKind::Name)
                            .is_some_and(|part| node_text(&unit.source, part) == name)
                    })
            })
        {
            return true;
        }
        node.children.iter().any(|child| {
            child.span.start <= position
                && position <= child.span.end
                && visit(unit, child, position, name)
        })
    }
    if unit.type_parameter_at(position, name).is_some() {
        return true;
    }
    visit(unit, &unit.tree.root, position, name)
}

pub(super) fn type_parameter_bound_at<'a>(
    unit: &'a SemanticUnit,
    position: usize,
    name: &str,
) -> Option<&'a ObjectIdentity> {
    unit.type_parameter_at(position, name)?.bound.as_ref()
}

#[derive(Debug)]
pub(super) enum GenericSelectionFailure {
    InvalidArguments,
    Argument(String),
    Unselected(Vec<String>),
    Bound {
        parameter: String,
        actual: String,
        bound: String,
    },
}

pub(crate) fn select_unit_callable_contract(
    package: Option<&SemanticPackage>,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    contract: &FunctionContract,
    bindings: &[TypedBinding],
) -> Option<(FunctionContract, BTreeMap<String, ValueType>)> {
    select_unit_callable_contract_result(package, unit, call, contract, bindings).ok()
}

#[expect(
    clippy::too_many_lines,
    reason = "argument selection keeps explicit, callback, and borrowing constraints together"
)]
pub(super) fn select_unit_callable_contract_result(
    package: Option<&SemanticPackage>,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    contract: &FunctionContract,
    bindings: &[TypedBinding],
) -> Result<(FunctionContract, BTreeMap<String, ValueType>), GenericSelectionFailure> {
    if contract.generic_parameters.is_empty() {
        return Ok((contract.clone(), BTreeMap::new()));
    }
    let closed_member = call
        .children
        .first()
        .and_then(super::expressions::call_base_designator)
        .filter(|callee| callee.kind == SyntaxKind::MemberExpression)
        .and_then(|callee| {
            let receiver = callee.children.first()?;
            let ValueType::Object(identity) = infer_receiver_value_type(unit, receiver, bindings)
                .ok()
                .flatten()?
            else {
                return None;
            };
            if identity.type_arguments.is_empty() {
                return None;
            }
            let (ValueType::Function(parameters, result, _)
            | ValueType::AsyncFunction(parameters, result, _, _)) =
                infer_member_value_type(unit, callee, bindings)
                    .ok()
                    .flatten()?
            else {
                return None;
            };
            let mut selected = contract.clone();
            for (parameter, callable) in selected.parameters.iter_mut().zip(parameters) {
                parameter.value_type = Some(callable.value_type());
            }
            selected.return_type = Some(result.value_type());
            Some(selected)
        });
    let contract = closed_member.as_ref().unwrap_or(contract);
    let arguments = call
        .children
        .get(1)
        .ok_or(GenericSelectionFailure::InvalidArguments)?;
    let callee = call
        .children
        .first()
        .ok_or(GenericSelectionFailure::InvalidArguments)?;
    let mut substitutions = explicit_callable_arguments(unit, callee, contract)
        .ok_or(GenericSelectionFailure::InvalidArguments)?;
    let explicitly_selected = !substitutions.is_empty();
    let explicit_substitutions = substitutions.clone();
    let mut positional = 0;
    let mut named_seen = false;
    let mut bound_parameters = BTreeSet::new();
    for argument in &arguments.children {
        let named = argument
            .children
            .first()
            .filter(|name| name.kind == SyntaxKind::Name && argument.children.len() > 1);
        let (_, parameter) = super::calls::resolve_call_parameter(
            unit,
            argument,
            named,
            contract,
            &mut positional,
            &mut named_seen,
        )
        .map_err(|_| GenericSelectionFailure::InvalidArguments)?;
        if !parameter.variadic && !bound_parameters.insert(parameter.name.as_str()) {
            return Err(GenericSelectionFailure::InvalidArguments);
        }
        let Some(expected) = parameter.element_value_type() else {
            continue;
        };
        let value = argument.children.last().unwrap_or(argument);
        if let Some(mut actual) =
            super::expressions::infer_boundary_value_type(unit, value, bindings)
                .ok()
                .flatten()
        {
            if value.kind == SyntaxKind::Name {
                let callback = package
                    .and_then(|package| function_contract_for_call(package, unit, value))
                    .or_else(|| {
                        resolved_function_contract(
                            unit,
                            node_text(&unit.source, value),
                            value.span.start,
                        )
                    });
                if let Some(callback) = callback
                    && !callback.generic_parameters.is_empty()
                {
                    match close_generic_callable_value(
                        unit,
                        callback,
                        &actual,
                        &substitute_value_type(&expected, &substitutions),
                        value.span.start,
                    ) {
                        Ok(Some(closed)) => actual = closed,
                        Err(()) => {
                            return Err(GenericSelectionFailure::Argument(
                                "generic callback type arguments do not satisfy their bounds"
                                    .to_owned(),
                            ));
                        }
                        Ok(None) => {}
                    }
                }
            }
            let expected = match expected {
                ValueType::Reference(inner) | ValueType::MutableReference(inner)
                    if !matches!(
                        actual,
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_)
                    ) =>
                {
                    inner.value_type()
                }
                expected => expected,
            };
            let selected_expected = substitute_value_type(&expected, &substitutions);
            if explicitly_selected
                && let ValueType::Object(expected_identity) = &selected_expected
                && let ValueType::Object(actual_identity) = &actual
                && super::types::object_types_compatible(
                    &unit.descriptors,
                    expected_identity,
                    actual_identity,
                )
            {
                continue;
            }
            bind_explicit_generic_type(
                &expected,
                &actual,
                &mut substitutions,
                &explicit_substitutions,
            )
            .map_err(GenericSelectionFailure::Argument)?;
        }
    }
    let expected = package
        .and_then(|package| expected_type_at(package, unit, &unit.tree.root, call.span))
        .or_else(|| expected_destination_in_unit(unit, &unit.tree.root, call.span));
    if contract
        .generic_parameters
        .iter()
        .any(|parameter| !substitutions.contains_key(&parameter.name))
        && let (Some(expected), Some(result)) = (expected, contract.return_type.as_ref())
    {
        bind_generic_type(result, &expected, &mut substitutions)
            .map_err(GenericSelectionFailure::Argument)?;
    }
    validate_generic_substitutions(unit, contract, &substitutions, call.span.start)?;
    Ok((
        substitute_function_contract(contract, &substitutions),
        substitutions,
    ))
}

fn validate_generic_substitutions(
    unit: &SemanticUnit,
    contract: &FunctionContract,
    substitutions: &BTreeMap<String, ValueType>,
    position: usize,
) -> Result<(), GenericSelectionFailure> {
    let unselected = contract
        .generic_parameters
        .iter()
        .filter(|parameter| !substitutions.contains_key(&parameter.name))
        .map(|parameter| parameter.name.clone())
        .collect::<Vec<_>>();
    if !unselected.is_empty() {
        return Err(GenericSelectionFailure::Unselected(unselected));
    }
    for parameter in &contract.generic_parameters {
        if let Some(bound) = &parameter.bound
            && !generic_bounds_satisfied(
                unit,
                std::slice::from_ref(parameter),
                substitutions,
                position,
            )
        {
            return Err(GenericSelectionFailure::Bound {
                parameter: parameter.name.clone(),
                actual: substitutions[&parameter.name].to_string(),
                bound: bound.qualified(),
            });
        }
    }
    Ok(())
}

pub(crate) fn explicit_callable_arguments(
    unit: &SemanticUnit,
    callee: &SyntaxNode,
    contract: &FunctionContract,
) -> Option<BTreeMap<String, ValueType>> {
    if matches!(
        callee.kind,
        SyntaxKind::GroupExpression | SyntaxKind::TypeExpression
    ) {
        return explicit_callable_arguments(unit, callee.children.first()?, contract);
    }
    let mut substitutions = BTreeMap::new();
    if callee.kind != SyntaxKind::AppliedType {
        return Some(substitutions);
    }
    let (_, arguments) = callee.children.split_first()?;
    if arguments.len() != contract.generic_parameters.len() {
        return None;
    }
    let aliases = visible_descriptor_aliases(
        &unit.descriptor_aliases,
        callee.span.file,
        callee.span.start,
    );
    for (parameter, node) in contract.generic_parameters.iter().zip(arguments) {
        substitutions.insert(
            parameter.name.clone(),
            super::types::declared_value_type(unit, node, &aliases).ok()?,
        );
    }
    Some(substitutions)
}

fn substitute_function_contract(
    contract: &FunctionContract,
    substitutions: &BTreeMap<String, ValueType>,
) -> FunctionContract {
    let mut selected = contract.clone();
    selected.generic_parameters.clear();
    for parameter in &mut selected.parameters {
        parameter.value_type = parameter
            .value_type
            .as_ref()
            .map(|ty| substitute_value_type(ty, substitutions));
    }
    selected.return_type = selected
        .return_type
        .as_ref()
        .map(|ty| substitute_value_type(ty, substitutions));
    selected.thrown_types = selected
        .thrown_types
        .iter()
        .map(|ty| substitute_value_type(ty, substitutions))
        .collect();
    selected
}

pub(super) fn expected_destination_in_unit(
    unit: &SemanticUnit,
    root: &SyntaxNode,
    span: Span,
) -> Option<ValueType> {
    if root.kind == SyntaxKind::Binding
        && root
            .children
            .iter()
            .any(|child| child.span.start <= span.start && child.span.end >= span.end)
    {
        return root
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::TypeExpression)
            .and_then(|ty| {
                super::types::declared_value_type(
                    unit,
                    ty,
                    &visible_descriptor_aliases(
                        &unit.descriptor_aliases,
                        ty.span.file,
                        ty.span.start,
                    ),
                )
                .ok()
            });
    }
    if root.kind == SyntaxKind::ReturnStatement
        && root.span.start <= span.start
        && root.span.end >= span.end
    {
        return unit
            .containing_function(root.span)
            .and_then(|function| function.return_type.clone());
    }
    root.children
        .iter()
        .find_map(|child| expected_destination_in_unit(unit, child, span))
}

pub(crate) fn expected_type_at(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    root: &SyntaxNode,
    span: Span,
) -> Option<ValueType> {
    if root.kind == SyntaxKind::Binding
        && root.children.iter().any(|initializer| {
            initializer.span.start <= span.start && initializer.span.end >= span.end
        })
    {
        return root
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::TypeExpression)
            .and_then(|node| {
                super::types::declared_value_type(
                    unit,
                    node,
                    &visible_descriptor_aliases(
                        &unit.descriptor_aliases,
                        node.span.file,
                        node.span.start,
                    ),
                )
                .ok()
            });
    }
    if root.kind == SyntaxKind::ReturnStatement
        && root.span.start <= span.start
        && root.span.end >= span.end
    {
        return unit
            .containing_function(root.span)
            .and_then(|contract| contract.return_type.clone());
    }
    if root.kind == SyntaxKind::CallExpression
        && let Some(arguments) = root.children.get(1)
        && let Some((index, argument)) =
            arguments.children.iter().enumerate().find(|(_, argument)| {
                argument.span.start <= span.start && argument.span.end >= span.end
            })
        && let Some(callee) = root.children.first()
        && let Some(contract) = super::namespaces::function_contract_for_call(package, unit, callee)
    {
        let named = argument
            .children
            .first()
            .filter(|_| argument.children.len() > 1)
            .map(|name| node_text(&unit.source, name));
        return named
            .and_then(|name| {
                contract
                    .parameters
                    .iter()
                    .find(|parameter| parameter.name == name)
            })
            .or_else(|| contract.parameters.get(index))
            .and_then(ParameterContract::element_value_type);
    }
    root.children
        .iter()
        .find_map(|child| expected_type_at(package, unit, child, span))
}

pub(crate) fn close_generic_callable_value(
    unit: &SemanticUnit,
    contract: &FunctionContract,
    actual: &ValueType,
    expected: &ValueType,
    position: usize,
) -> Result<Option<ValueType>, ()> {
    if contract.generic_parameters.is_empty() {
        return Ok(None);
    }
    let mut substitutions = BTreeMap::new();
    let (ValueType::Function(actual_parameters, actual_result, _)
    | ValueType::AsyncFunction(actual_parameters, actual_result, _, _)) = actual
    else {
        return Ok(None);
    };
    let (ValueType::Function(expected_parameters, expected_result, _)
    | ValueType::AsyncFunction(expected_parameters, expected_result, _, _)) = expected
    else {
        return Ok(None);
    };
    if actual_parameters.len() != expected_parameters.len() {
        return Ok(None);
    }
    for (actual, expected) in actual_parameters.iter().zip(expected_parameters) {
        if bind_generic_type(
            actual.value_type_ref(),
            expected.value_type_ref(),
            &mut substitutions,
        )
        .is_err()
        {
            return Ok(None);
        }
    }
    if bind_generic_type(
        actual_result.value_type_ref(),
        expected_result.value_type_ref(),
        &mut substitutions,
    )
    .is_err()
    {
        return Ok(None);
    }
    if contract
        .generic_parameters
        .iter()
        .any(|parameter| !substitutions.contains_key(&parameter.name))
    {
        return Ok(None);
    }
    if !generic_bounds_satisfied(unit, &contract.generic_parameters, &substitutions, position) {
        return Err(());
    }
    Ok(Some(substitute_value_type(actual, &substitutions)))
}

pub(crate) fn generic_bounds_satisfied(
    unit: &SemanticUnit,
    parameters: &[GenericParameterContract],
    substitutions: &BTreeMap<String, ValueType>,
    position: usize,
) -> bool {
    parameters.iter().all(|parameter| {
        let Some(bound) = &parameter.bound else {
            return true;
        };
        let Some(actual) = substitutions.get(&parameter.name) else {
            return false;
        };
        if let ValueType::TypeParameter(actual_name) = actual {
            return unit
                .type_parameter_at(position, actual_name)
                .and_then(|actual_parameter| actual_parameter.bound.as_ref())
                .is_some_and(|actual_bound| {
                    super::types::object_types_compatible(&unit.descriptors, bound, actual_bound)
                });
        }
        if super::interpolatable::is_protocol(bound) {
            return super::interpolatable::generic_conforms(unit, actual, position);
        }
        let ValueType::Object(actual) = actual else {
            return false;
        };
        // Built-in and projected errors can be known without a local descriptor.
        if bound.nominal_key() == ("/core/errors", "throwable", false) {
            return unit.projected_error_objects.contains(&actual.base())
                || super::types::object_types_compatible(&unit.descriptors, bound, actual);
        }
        if !unit
            .descriptors
            .iter()
            .any(|d| d.identity.nominal_key() == actual.nominal_key())
        {
            return false;
        }
        super::types::object_types_compatible(&unit.descriptors, bound, actual)
    })
}

fn bind_explicit_generic_type(
    expected: &ValueType,
    actual: &ValueType,
    bindings: &mut BTreeMap<String, ValueType>,
    explicit_substitutions: &BTreeMap<String, ValueType>,
) -> Result<(), String> {
    bind_generic_type_inner(expected, actual, bindings, Some(explicit_substitutions))
}

fn bind_generic_native_arguments(
    expected: &ObjectIdentity,
    actual: &ObjectIdentity,
    bindings: &mut BTreeMap<String, ValueType>,
    explicit_substitutions: Option<&BTreeMap<String, ValueType>>,
) -> Result<(), String> {
    let mut bind = |name: &str, expected: &ValueType, actual: &ValueType| {
        bind_generic_type_inner(expected, actual, bindings, explicit_substitutions)?;
        if substitute_value_type(expected, bindings) != *actual {
            return Err(format!("generic argument `{name}` is invariant"));
        }
        Ok(())
    };
    for (name, expected_argument) in &expected.native_arguments {
        let actual_argument = expected
            .corresponding_native_argument(actual, name)
            .ok_or_else(|| format!("missing native generic argument `{name}`"))?;
        bind(name, expected_argument, actual_argument)?;
    }
    for (name, actual_argument) in &actual.native_arguments {
        if !expected.native_arguments.contains_key(name) {
            let expected_argument = actual
                .corresponding_native_argument(expected, name)
                .ok_or_else(|| format!("missing native generic argument `{name}`"))?;
            bind(name, expected_argument, actual_argument)?;
        }
    }
    Ok(())
}

pub(crate) fn bind_generic_type(
    expected: &ValueType,
    actual: &ValueType,
    bindings: &mut BTreeMap<String, ValueType>,
) -> Result<(), String> {
    bind_generic_type_inner(expected, actual, bindings, None)
}

#[expect(
    clippy::too_many_lines,
    reason = "Recursive type-shape binding keeps explicit-selection provenance aligned across all value shapes"
)]
fn bind_generic_type_inner(
    expected: &ValueType,
    actual: &ValueType,
    bindings: &mut BTreeMap<String, ValueType>,
    explicit_substitutions: Option<&BTreeMap<String, ValueType>>,
) -> Result<(), String> {
    if let ValueType::TypeParameter(name) | ValueType::ProjectedGeneric(name) = expected {
        let mut contains_union = false;
        super::capabilities::walk_value_type(actual, &mut |value_type| {
            contains_union |= matches!(value_type, ValueType::Union(_));
        });
        if contains_union {
            return Err("a local union cannot select a generic argument representation".to_owned());
        }
        return match bindings.get(name) {
            Some(previous) if previous != actual => {
                if let Some(selected) = explicit_substitutions.and_then(|map| map.get(name)) {
                    Err(format!(
                        "argument `{actual}` does not match explicit type argument `{selected}` for `{name}`"
                    ))
                } else {
                    Err(format!(
                        "type parameter `{name}` must have one invariant type, found `{previous}` and `{actual}`"
                    ))
                }
            }
            Some(_) => Ok(()),
            None => {
                bindings.insert(name.clone(), actual.clone());
                Ok(())
            }
        };
    }
    match (expected, actual) {
        (ValueType::Object(left), ValueType::Object(right))
            if left.namespace == right.namespace
                && left.name == right.name
                && left.is_unsafe == right.is_unsafe
                && match (&left.native_projection, &right.native_projection) {
                    (Some(left), Some(right)) => left == right,
                    _ => true,
                }
                && left.application.is_some() == right.application.is_some()
                && left.type_arguments.len() == right.type_arguments.len() =>
        {
            if let (Some(left), Some(right)) = (&left.application, &right.application) {
                bind_generic_type_inner(left, right, bindings, explicit_substitutions)?;
                if substitute_value_type(left, bindings) != **right {
                    return Err(format!(
                        "generic arguments `{left}` and `{right}` are invariant"
                    ));
                }
            }
            for (left, right) in left.type_arguments.iter().zip(&right.type_arguments) {
                bind_generic_type_inner(left, right, bindings, explicit_substitutions)?;
                if substitute_value_type(left, bindings) != *right {
                    return Err(format!(
                        "generic arguments `{left}` and `{right}` are invariant"
                    ));
                }
            }
            bind_generic_native_arguments(left, right, bindings, explicit_substitutions)
        }
        (ValueType::Optional(_), ValueType::Scalar(ScalarType::None)) => Ok(()),
        (ValueType::Optional(l), ValueType::Optional(r)) => {
            bind_generic_type_inner(l, r, bindings, explicit_substitutions)
        }
        (ValueType::Optional(inner), actual) => {
            bind_generic_type_inner(inner, actual, bindings, explicit_substitutions)
        }
        (ValueType::List(l), ValueType::List(r))
        | (ValueType::Set(l), ValueType::Set(r))
        | (ValueType::UnorderedSet(l), ValueType::UnorderedSet(r))
        | (ValueType::Reference(l), ValueType::Reference(r))
        | (ValueType::MutableReference(l), ValueType::MutableReference(r))
        | (ValueType::SharedReference(l), ValueType::SharedReference(r))
        | (ValueType::IterationStep(l), ValueType::IterationStep(r))
        | (ValueType::AsyncIterationStep(l), ValueType::AsyncIterationStep(r))
        | (ValueType::ChannelPair(l), ValueType::ChannelPair(r))
        | (ValueType::ChannelSender(l), ValueType::ChannelSender(r))
        | (ValueType::ChannelReceiver(l), ValueType::ChannelReceiver(r))
        | (ValueType::ChannelSendOutcome(l), ValueType::ChannelSendOutcome(r))
        | (ValueType::ChannelReceiveOutcome(l), ValueType::ChannelReceiveOutcome(r))
        | (ValueType::DocumentDecodeOutcome(l), ValueType::DocumentDecodeOutcome(r))
        | (ValueType::Task(l, _), ValueType::Task(r, _))
        | (ValueType::ScopedTask(l, _), ValueType::ScopedTask(r, _))
        | (ValueType::TaskOutcome(l), ValueType::TaskOutcome(r))
        | (ValueType::TaskGroup(l), ValueType::TaskGroup(r)) => bind_generic_type_inner(
            l.value_type_ref(),
            r.value_type_ref(),
            bindings,
            explicit_substitutions,
        ),
        (ValueType::Tuple(l, left_count), ValueType::Tuple(r, right_count))
            if left_count == right_count =>
        {
            bind_generic_type_inner(
                l.value_type_ref(),
                r.value_type_ref(),
                bindings,
                explicit_substitutions,
            )
        }
        (ValueType::Map(lk, lv), ValueType::Map(rk, rv))
        | (ValueType::Entry(lk, lv), ValueType::Entry(rk, rv))
        | (ValueType::UnorderedMap(lk, lv), ValueType::UnorderedMap(rk, rv)) => {
            bind_generic_type_inner(
                lk.value_type_ref(),
                rk.value_type_ref(),
                bindings,
                explicit_substitutions,
            )?;
            bind_generic_type_inner(
                lv.value_type_ref(),
                rv.value_type_ref(),
                bindings,
                explicit_substitutions,
            )
        }
        (ValueType::Function(lp, lr, _), ValueType::Function(rp, rr, _))
            if lp.len() == rp.len() =>
        {
            for (l, r) in lp.iter().zip(rp) {
                bind_generic_type_inner(
                    l.value_type_ref(),
                    r.value_type_ref(),
                    bindings,
                    explicit_substitutions,
                )?;
            }
            bind_generic_type_inner(
                lr.value_type_ref(),
                rr.value_type_ref(),
                bindings,
                explicit_substitutions,
            )
        }
        _ if expected == actual => Ok(()),
        _ => Err(format!("type `{actual}` does not match `{expected}`")),
    }
}

fn substitute_object_identity(
    identity: &ObjectIdentity,
    substitutions: &BTreeMap<String, ValueType>,
) -> ObjectIdentity {
    let mut result = identity.clone();
    result.application = identity
        .application
        .as_ref()
        .map(|argument| Box::new(substitute_value_type(argument, substitutions)));
    result.application_key = result
        .application
        .as_deref()
        .map(|argument| format!("{argument:?}"));
    result.type_arguments = identity
        .type_arguments
        .iter()
        .map(|argument| substitute_value_type(argument, substitutions))
        .collect();
    result.type_arguments_key =
        (!result.type_arguments.is_empty()).then(|| format!("{:?}", result.type_arguments));
    result.native_arguments = identity
        .native_arguments
        .iter()
        .map(|(name, argument)| (name.clone(), substitute_value_type(argument, substitutions)))
        .collect();
    let native_arguments_changed = result.native_arguments != identity.native_arguments;
    result.native_arguments_key =
        (!result.native_arguments.is_empty()).then(|| format!("{:?}", result.native_arguments));
    // The physical projection string embeds its concrete Rust generic arguments.
    // Without a projection context those arguments cannot be safely re-rendered;
    // retaining it after changing semantic bindings would make the identity stale.
    if native_arguments_changed {
        result.native_projection = None;
    }
    result
}

pub(crate) fn substitute_value_type(
    value: &ValueType,
    substitutions: &BTreeMap<String, ValueType>,
) -> ValueType {
    fn element(value: &ElementType, substitutions: &BTreeMap<String, ValueType>) -> ElementType {
        ElementType::new(substitute_value_type(value.value_type_ref(), substitutions))
    }
    match value {
        ValueType::TypeParameter(name) | ValueType::ProjectedGeneric(name) => substitutions
            .get(name)
            .cloned()
            .unwrap_or_else(|| value.clone()),
        ValueType::Optional(inner) => {
            ValueType::Optional(Box::new(substitute_value_type(inner, substitutions)))
        }
        ValueType::Object(identity) => {
            ValueType::Object(substitute_object_identity(identity, substitutions))
        }
        ValueType::List(item) => ValueType::List(element(item, substitutions)),
        ValueType::Set(item) => ValueType::Set(element(item, substitutions)),
        ValueType::UnorderedSet(item) => ValueType::UnorderedSet(element(item, substitutions)),
        ValueType::Map(key, item) => {
            ValueType::Map(element(key, substitutions), element(item, substitutions))
        }
        ValueType::Entry(key, item) => {
            ValueType::Entry(element(key, substitutions), element(item, substitutions))
        }
        ValueType::UnorderedMap(key, item) => {
            ValueType::UnorderedMap(element(key, substitutions), element(item, substitutions))
        }
        ValueType::Tuple(item, count) => ValueType::Tuple(element(item, substitutions), *count),
        ValueType::Reference(item) => ValueType::Reference(element(item, substitutions)),
        ValueType::MutableReference(item) => {
            ValueType::MutableReference(element(item, substitutions))
        }
        ValueType::SharedReference(item) => {
            ValueType::SharedReference(element(item, substitutions))
        }
        ValueType::Iterator(item) => ValueType::Iterator(element(item, substitutions)),
        ValueType::IterationStep(item) => ValueType::IterationStep(element(item, substitutions)),
        ValueType::AsyncIterationStep(item) => {
            ValueType::AsyncIterationStep(element(item, substitutions))
        }
        ValueType::ChannelPair(item) => ValueType::ChannelPair(element(item, substitutions)),
        ValueType::ChannelSender(item) => ValueType::ChannelSender(element(item, substitutions)),
        ValueType::ChannelReceiver(item) => {
            ValueType::ChannelReceiver(element(item, substitutions))
        }
        ValueType::ChannelSendOutcome(item) => {
            ValueType::ChannelSendOutcome(element(item, substitutions))
        }
        ValueType::ChannelReceiveOutcome(item) => {
            ValueType::ChannelReceiveOutcome(element(item, substitutions))
        }
        ValueType::DocumentDecodeOutcome(item) => {
            ValueType::DocumentDecodeOutcome(element(item, substitutions))
        }
        ValueType::Task(item, transferable) => {
            ValueType::Task(element(item, substitutions), *transferable)
        }
        ValueType::ScopedTask(item, transferable) => {
            ValueType::ScopedTask(element(item, substitutions), *transferable)
        }
        ValueType::TaskOutcome(item) => ValueType::TaskOutcome(element(item, substitutions)),
        ValueType::TaskGroup(item) => ValueType::TaskGroup(element(item, substitutions)),
        ValueType::Function(parameters, result, effects) => ValueType::Function(
            parameters
                .iter()
                .map(|parameter| {
                    parameter.with_element_type(element(&parameter.element_type(), substitutions))
                })
                .collect(),
            element(result, substitutions),
            effects.clone(),
        ),
        ValueType::AsyncFunction(parameters, result, transferability, effects) => {
            ValueType::AsyncFunction(
                parameters
                    .iter()
                    .map(|parameter| {
                        parameter
                            .with_element_type(element(&parameter.element_type(), substitutions))
                    })
                    .collect(),
                element(result, substitutions),
                *transferability,
                effects.clone(),
            )
        }
        _ => value.clone(),
    }
}
