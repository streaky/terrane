use super::native_cache as cache;

use super::model::{ObjectIdentity, SemanticPackage, ValueType};
use super::objects::closed_projected_value_type;
use crate::Span;
use std::collections::{BTreeMap, BTreeSet};

/// Implicit native records use their projected source field names and types.
/// Share this contract with argument checking, ownership and lowering rather
/// than letting the emitter independently interpret unchecked field arguments.
pub(super) fn implicit_record_constructor(
    package: &SemanticPackage,
    unit: &super::model::SemanticUnit,
    call: &crate::syntax::SyntaxNode,
) -> Option<super::model::FunctionContract> {
    use super::model::{FunctionContract, ParameterContract, TaskTransferability};
    use crate::InvocationMode;
    use crate::rust_interop::projection::ProjectedType;
    use crate::syntax::SyntaxKind;

    if call.kind != SyntaxKind::CallExpression {
        return None;
    }
    let mut callee = call.children.first()?;
    while matches!(
        callee.kind,
        SyntaxKind::GroupExpression | SyntaxKind::TypeExpression
    ) {
        callee = callee.children.first()?;
    }
    if callee.kind == SyntaxKind::AppliedType {
        callee = callee.children.first()?;
    }
    if callee.kind != SyntaxKind::ConstructionExpression || call.children.len() != 2 {
        return None;
    }
    let identity = super::namespaces::class_designator_identity(unit, callee.children.first()?)?;
    let record = package
        .projection
        .native_record(&identity.namespace, &identity.name)?;
    let fields = record.fields;
    let object = package
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .find(|object| {
            object.identity.namespace == identity.namespace
                && object.identity.name == identity.name
                && object.identity.is_unsafe == identity.is_unsafe
        })?;
    let substitutions = object
        .generic_parameters
        .iter()
        .zip(&identity.type_arguments)
        .map(|(parameter, actual)| (parameter.name.clone(), actual.clone()))
        .collect();
    let parameters = fields
        .iter()
        .map(|projected| {
            let field = object
                .fields
                .iter()
                .find(|field| field.name == projected.name)?;
            // Plain records store native fields directly, so their constructor
            // parameters retain native tuple arity just like ordinary native inputs.
            // Descriptor views instead accept owned source backing and validate its
            // shape through their existing fallible conversion boundary.
            let native_type = (record.storage
                == crate::rust_interop::projection::native_nominals::RecordStorage::Native)
                .then(|| closed_projected_value_type(package, &projected.ty))
                .flatten();
            Some(ParameterContract {
                name: field.name.clone(),
                span: field.span,
                value_type: Some(super::generics::substitute_value_type(
                    native_type.as_ref().unwrap_or(&field.value_type),
                    &substitutions,
                )),
                optional: matches!(projected.ty, ProjectedType::Optional(_)),
                mutable: false,
                variadic: false,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let mut contract = FunctionContract {
        name: "construct".to_owned(),
        span: call.span,
        owner: Some(identity.name.clone()),
        owner_identity: Some(identity.clone()),
        is_anonymous: false,
        projected_provided: false,
        captures: Vec::new(),
        generic_parameters: Vec::new(),
        parameters,
        return_type: Some(ValueType::Object(identity)),
        exported: false,
        thrown_types: Vec::new(),
        escaping_throwables: BTreeSet::new(),
        throws: false,
        is_async: false,
        is_unsafe: false,
        task_transferability: TaskTransferability::Transferable,
        async_result_lenders: None,
        async_writer_lenders: Vec::new(),
        is_static: true,
        static_class_result: super::model::StaticClassResult::Declared,
        written_invocation_mode: InvocationMode::Shared,
        exact_invocation_mode: InvocationMode::Shared,
        execution_requirements: crate::execution::ExecutionRequirements::default(),
    };
    set_native_constructor_effects(unit, call, fields, &mut contract);
    Some(contract)
}

fn set_native_constructor_effects(
    unit: &super::model::SemanticUnit,
    call: &crate::syntax::SyntaxNode,
    fields: &[crate::rust_interop::projection::ProjectedField],
    contract: &mut super::model::FunctionContract,
) {
    use crate::syntax::SyntaxKind;
    let mut errors = BTreeSet::new();
    let mut positional = 0;
    let mut named_seen = false;
    for argument in &call.children[1].children {
        let name = argument
            .children
            .first()
            .filter(|child| child.kind == SyntaxKind::Name && argument.children.len() > 1);
        let Ok((_, parameter)) = super::calls::resolve_call_parameter(
            unit,
            argument,
            name,
            contract,
            &mut positional,
            &mut named_seen,
        ) else {
            continue;
        };
        let Some(field) = fields.iter().find(|field| field.name == parameter.name) else {
            continue;
        };
        let value = argument.children.last().unwrap_or(argument);
        let actual = super::expressions::infer_value_type(unit, value, &unit.typed_bindings)
            .ok()
            .flatten();
        native_value_conversion_errors(unit, value, &field.ty, actual.as_ref(), &mut errors);
    }
    contract.throws = !errors.is_empty();
    contract.thrown_types = errors
        .iter()
        .filter_map(|identity| {
            let (namespace, name) = identity.rsplit_once("::")?;
            Some(ValueType::Object(ObjectIdentity::new(namespace, name)))
        })
        .collect();
    contract.escaping_throwables = errors;
}

/// Refine conversion effects only with proofs about this exact source value.
/// Container element types alone do not prove their runtime payloads fit.
pub(super) fn native_value_conversion_errors(
    unit: &super::model::SemanticUnit,
    mut value: &crate::syntax::SyntaxNode,
    ty: &crate::rust_interop::projection::ProjectedType,
    actual: Option<&ValueType>,
    errors: &mut BTreeSet<String>,
) {
    use crate::rust_interop::projection::ProjectedType;
    use crate::syntax::SyntaxKind;
    while value.kind == SyntaxKind::GroupExpression {
        let [inner] = value.children.as_slice() else {
            break;
        };
        value = inner;
    }
    if let ProjectedType::Optional(inner) = ty {
        match actual {
            Some(ValueType::Scalar(crate::ScalarType::None)) => return,
            Some(ValueType::Optional(_)) => {}
            _ => {
                native_value_conversion_errors(unit, value, inner, actual, errors);
                return;
            }
        }
    }
    let destination = match ty {
        ProjectedType::Int => Some(crate::ScalarType::Int64),
        ProjectedType::RustInt(name) => crate::ScalarType::ALL
            .into_iter()
            .find(|scalar| scalar.rust_type() == Some(name.as_str())),
        _ => None,
    };
    if destination.is_some_and(|destination| {
        matches!(
            super::numeric::contextual_constant(&unit.source, value, destination),
            Some(Ok(_))
        )
    }) {
        return;
    }
    if *ty == ProjectedType::Char && value.kind == SyntaxKind::Literal {
        let text = super::diagnostics::node_text(&unit.source, value);
        if text.starts_with(['\'', '"']) {
            let decoded = terrane_lexer::string_literal_value(text);
            let mut scalars = decoded.chars();
            if scalars.next().is_some() && scalars.next().is_none() {
                return;
            }
        }
    }
    native_conversion_errors(ty, actual, errors);
}

pub(super) fn native_conversion_errors(
    ty: &crate::rust_interop::projection::ProjectedType,
    actual: Option<&ValueType>,
    errors: &mut BTreeSet<String>,
) {
    use crate::rust_interop::projection::ProjectedType;
    match ty {
        ProjectedType::Char => {
            errors.insert("/core/errors::coercion-error".to_owned());
        }
        ProjectedType::Int | ProjectedType::RustInt(_) => {
            errors.insert("/core/errors::integer-conversion-overflow".to_owned());
        }
        ProjectedType::Optional(inner) => match actual {
            Some(ValueType::Scalar(crate::ScalarType::None)) => {}
            Some(ValueType::Optional(present)) => {
                native_conversion_errors(inner, Some(present), errors);
            }
            _ => native_conversion_errors(inner, actual, errors),
        },
        ProjectedType::Tuple(items) => {
            let (element, length) = match actual {
                Some(ValueType::Tuple(element, length)) => {
                    (Some(element.value_type_ref()), *length)
                }
                _ => (None, None),
            };
            if length != Some(items.len()) {
                errors.insert("/core/errors::dependency-error".to_owned());
            }
            for item in items {
                native_conversion_errors(item, element, errors);
            }
        }
        ProjectedType::Sequence { item, .. } | ProjectedType::Set { item, .. } => {
            let element = match actual {
                Some(
                    ValueType::List(element)
                    | ValueType::Tuple(element, _)
                    | ValueType::Set(element)
                    | ValueType::UnorderedSet(element),
                ) => Some(element.value_type_ref()),
                _ => None,
            };
            native_conversion_errors(item, element, errors);
        }
        ProjectedType::Mapping { key, value, .. } => {
            let (actual_key, actual_value) = match actual {
                Some(ValueType::Map(key, value) | ValueType::UnorderedMap(key, value)) => {
                    (Some(key.value_type_ref()), Some(value.value_type_ref()))
                }
                _ => (None, None),
            };
            native_conversion_errors(key, actual_key, errors);
            native_conversion_errors(value, actual_value, errors);
        }
        _ => {}
    }
}

fn projected_contract<'a>(
    projection: &'a crate::rust_interop::projection::Projection,
    namespace: &str,
    function: &super::model::FunctionContract,
) -> Option<&'a crate::rust_interop::projection::NativeOperation> {
    use crate::rust_interop::projection::bound_operation;
    if let Some(owner) = &function.owner_identity {
        if function.name == "construct" {
            bound_operation(projection.bind_native_constructor(&owner.namespace, &owner.name))
        } else {
            bound_operation(projection.bind_native_method(
                &owner.namespace,
                &owner.name,
                owner.native_projection.as_deref(),
                &function.name,
                function.is_static,
                function.is_unsafe,
            ))
        }
    } else {
        bound_operation(projection.bind_native_function(namespace, &function.name))
    }
}

pub(super) fn source_abi_nominal(package: &SemanticPackage, identity: &ObjectIdentity) -> bool {
    if !identity.type_arguments.is_empty()
        || identity.application.is_some()
        || !identity.native_arguments.is_empty()
    {
        return false;
    }
    let Some(item) = package.projection.item(&identity.namespace, &identity.name) else {
        return false;
    };
    let (crate::rust_interop::projection::ProjectedKind::Enum {
        generic_parameters, ..
    }
    | crate::rust_interop::projection::ProjectedKind::ForeignType {
        generic_parameters, ..
    }) = &item.kind
    else {
        return false;
    };
    if !generic_parameters.is_empty() {
        return false;
    }
    let projected = package
        .projection
        .projected_type(&identity.namespace, &identity.name);
    !projected.is_some_and(|projected| {
        package
            .projection
            .canonical_native_alias(&projected)
            .is_some()
    })
}

pub(super) fn canonical_source_nominal(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
) -> ObjectIdentity {
    let mut identity = identity.clone();
    if let Some(mut projected) = package
        .projection
        .projected_type(&identity.namespace, &identity.name)
        && let crate::rust_interop::projection::ProjectedType::Foreign {
            rust_path,
            base_rust_path,
            ..
        } = &mut projected
    {
        *rust_path = package
            .projection
            .canonical_native_type(rust_path)
            .into_owned();
        *base_rust_path = package
            .projection
            .canonical_native_type(base_rust_path)
            .into_owned();
        if let Some((namespace, name)) = package.projection.owner_for_projected_type(&projected) {
            identity.namespace = namespace;
            identity.name = name;
        }
    }
    identity.native_projection = None;
    identity
}

/// Concrete signature aliases retain the ordinary projected class identity and its payload contract.
#[expect(
    clippy::too_many_lines,
    reason = "Contract normalization is one ordered semantic pass; splitting it would obscure its shared selection and async metadata state."
)]
pub(super) fn normalize_contracts(
    package: &mut SemanticPackage,
) -> Result<(), super::model::SemanticFailure> {
    fn annotations<'a>(
        node: &'a crate::syntax::SyntaxNode,
        initializer: Option<&'a crate::syntax::SyntaxNode>,
        found: &mut Vec<(
            &'a crate::syntax::SyntaxNode,
            Option<&'a crate::syntax::SyntaxNode>,
        )>,
    ) {
        use crate::syntax::SyntaxKind;
        if node.kind == SyntaxKind::TypeExpression {
            found.push((node, initializer));
        } else {
            let initializer = matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
                .then(|| super::ownership::binding_initializer(node))
                .flatten();
            // The right operand is a descriptor query, not a value-type annotation.
            for (index, child) in node.children.iter().enumerate() {
                if node.kind == SyntaxKind::TypeMembershipExpression && index == 1 {
                    continue;
                }
                annotations(child, initializer, found);
            }
        }
    }
    let target = crate::compilation_progress::owned_target(package.root.display());
    let context = if crate::cache_scope::enabled() {
        cache::query_key(&(
            &package.projection.cache_identity,
            &package.projection.content_hash,
            package.projection.containment,
            &package.projection.bound_dependencies,
            &package.projection.removed,
        ))
    } else {
        String::new()
    };
    let mut native_cache = cache::NativeCache::load(&package.root, context);
    let selection_gathering =
        crate::compilation_progress::start("native selection gathering", &target);
    // Projected runtime descriptors are copied into every semantic unit. These
    // lookups depend only on canonical identity and immutable projection facts,
    // not on the descriptor's unit, so resolve each identity once per pass.
    let identities = package
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .map(|descriptor| &descriptor.identity)
        .collect::<BTreeSet<_>>();
    let mut selections = BTreeMap::new();
    for identity in identities {
        if source_abi_nominal(package, identity) {
            continue;
        }
        let Some(projected) = package
            .projection
            .projected_type(&identity.namespace, &identity.name)
        else {
            continue;
        };
        let Some((namespace, name)) = package.projection.owner_for_projected_type(&projected)
        else {
            continue;
        };
        if package
            .projection
            .projected_constructor(&namespace, &name)
            .is_none()
            && package
                .projection
                .canonical_native_alias(&projected)
                .is_none()
        {
            continue;
        }
        let Some(ValueType::Object(selected)) =
            cached_closed_projected_value_type(&mut native_cache, package, &projected)
        else {
            continue;
        };
        selections.insert(identity.clone(), selected);
    }
    let mut sites = Vec::new();
    let mut written_types = Vec::new();
    for (unit_index, unit) in package.units.iter().enumerate() {
        // Generated native signatures are closed from projection metadata below,
        // not from their intentionally erased source declaration spelling.
        if unit.role == crate::SourceRole::Bundled {
            continue;
        }
        let mut nodes = Vec::new();
        annotations(&unit.tree.root, None, &mut nodes);
        // A class header is outside every function scope. Unlike source types,
        // compiler-owned errors have no declaration span for populate_object_aliases
        // to materialize, so keep their namespace aliases when rereading the type.
        let error_aliases = package
            .namespaces
            .get(&unit.namespace)
            .into_iter()
            .flat_map(|namespace| &namespace.symbols)
            .filter(|(name, symbol)| symbol.namespace == "/core/errors" && **name != symbol.name)
            .map(|(name, symbol)| {
                (
                    name.clone(),
                    ObjectIdentity::new(&symbol.namespace, &symbol.name),
                )
            })
            .collect();
        for (node, initializer) in nodes {
            let aliases = super::prelude::visible_descriptor_aliases(
                &unit.descriptor_aliases,
                unit.source.id(),
                node.span.start,
            );
            let value_type = super::types::declared_value_type_with_visible_objects(
                unit,
                node,
                &aliases,
                &error_aliases,
            )?;
            // A bare constructor-family destination leaves representation selection
            // to the payload; explicitly applied destinations are validated here.
            if let ValueType::Object(identity) = &value_type
                && identity.type_arguments.is_empty()
                && identity.application.is_none()
                && initializer.is_some_and(|initializer| {
                    initializer.kind == crate::syntax::SyntaxKind::CallExpression
                        && initializer.children.first().is_some_and(|callee| {
                            callee.kind == crate::syntax::SyntaxKind::ConstructionExpression
                        })
                })
            {
                continue;
            }
            collect_written_native_selections(
                package,
                &value_type,
                unit_index,
                node.span,
                &mut selections,
                &mut sites,
            )?;
            written_types.push((unit_index, node.span, value_type));
        }
        for descriptor in unit
            .descriptors
            .iter()
            .filter(|descriptor| descriptor.span.file == unit.source.id())
        {
            for field in &descriptor.fields {
                collect_written_native_selections(
                    package,
                    &field.value_type,
                    unit_index,
                    field.span,
                    &mut selections,
                    &mut sites,
                )?;
            }
        }
        for function in unit
            .functions
            .iter()
            .filter(|function| function.span.file == unit.source.id())
        {
            for parameter in &function.parameters {
                if let Some(value_type) = &parameter.value_type {
                    collect_written_native_selections(
                        package,
                        value_type,
                        unit_index,
                        parameter.span,
                        &mut selections,
                        &mut sites,
                    )?;
                }
            }
            if let Some(value_type) = &function.return_type {
                collect_written_native_selections(
                    package,
                    value_type,
                    unit_index,
                    function.span,
                    &mut selections,
                    &mut sites,
                )?;
            }
        }
    }
    for unit in &package.units {
        for descriptor in &unit.descriptors {
            collect_inferred_native_selections(
                package,
                &ValueType::Object(descriptor.identity.clone()),
                &mut selections,
            );
        }
    }
    for unit in &package.units {
        for value_type in unit.selected_expression_types.values() {
            collect_inferred_native_selections(package, value_type, &mut selections);
        }
    }

    selection_gathering.finish();
    let bounds_validation = crate::compilation_progress::start("native bound validation", &target);
    validate_native_nominal_bounds(package, &selections, &sites)?;
    bounds_validation.finish();
    for (unit_index, span, mut value_type) in written_types {
        normalize_type(&mut value_type, &selections);
        package.units[unit_index]
            .selected_expression_types
            .insert((span.file, span.start, span.end), value_type);
    }
    let mut signatures = Vec::new();
    let projected_signature_reconciliation =
        crate::compilation_progress::start("projected signature reconciliation", &target);
    for (unit_index, unit) in package.units.iter().enumerate() {
        for (function_index, function) in unit.functions.iter().enumerate() {
            let projected = projected_contract(&package.projection, &unit.namespace, function);
            let Some(projected) = projected else {
                continue;
            };
            for (parameter_index, (parameter, native)) in function
                .parameters
                .iter()
                .zip(&projected.parameters)
                .enumerate()
            {
                if let Some(current) = &parameter.value_type
                    && let Some(mut selected) = selected_signature_type(
                        &mut native_cache,
                        package,
                        current,
                        &native.ty,
                        native
                            .associated_type
                            .as_ref()
                            .map(|associated| associated.ty.as_ref()),
                    )
                {
                    normalize_type(&mut selected, &selections);
                    signatures.push((unit_index, function_index, Some(parameter_index), selected));
                }
            }
            if let Some(current) = &function.return_type
                && let Some(mut selected) = selected_signature_type(
                    &mut native_cache,
                    package,
                    current,
                    &projected.result,
                    None,
                )
            {
                normalize_type(&mut selected, &selections);
                signatures.push((unit_index, function_index, None, selected));
            }
        }
    }
    projected_signature_reconciliation.finish();
    let contract_propagation =
        crate::compilation_progress::start("native contract propagation", &target);
    // Fields are initially parsed before imported generic declarations are available.
    // Publish their final written types to both declarations and imported descriptor copies.
    let field_types = package
        .units
        .iter()
        .flat_map(|unit| {
            unit.descriptors
                .iter()
                .filter(|descriptor| descriptor.span.file == unit.source.id())
                .flat_map(|descriptor| &descriptor.fields)
                .filter_map(|field| {
                    let declaration =
                        super::ownership::find_node_by_span(&unit.tree.root, field.span)?;
                    let annotation = declaration
                        .children
                        .iter()
                        .find(|child| child.kind == crate::syntax::SyntaxKind::TypeExpression)?;
                    let selected = unit.selected_expression_types.get(&(
                        annotation.span.file,
                        annotation.span.start,
                        annotation.span.end,
                    ))?;
                    (selected != &field.value_type).then(|| (field.span, selected.clone()))
                })
        })
        .collect::<BTreeMap<_, _>>();
    let mut nominal_keys_changed = false;
    for unit in &mut package.units {
        for descriptor in &mut unit.descriptors {
            if let Some(selected) = selections.get(&descriptor.identity) {
                nominal_keys_changed |= descriptor.identity.nominal_key() != selected.nominal_key();
                descriptor.identity.clone_from(selected);
            }
            for field in &mut descriptor.fields {
                if let Some(selected) = field_types.get(&field.span) {
                    field.value_type.clone_from(selected);
                }
                normalize_type(&mut field.value_type, &selections);
            }
        }
        for function in &mut unit.functions {
            if let Some(owner_identity) = &mut function.owner_identity
                && let Some(selected) = selections.get(owner_identity)
            {
                owner_identity.clone_from(selected);
            }
            for parameter in &mut function.parameters {
                if let Some(value_type) = &mut parameter.value_type {
                    normalize_type(value_type, &selections);
                }
            }
            if let Some(value_type) = &mut function.return_type {
                normalize_type(value_type, &selections);
            }
        }
        for value_type in unit.selected_expression_types.values_mut() {
            normalize_type(value_type, &selections);
        }
        for binding in &mut unit.typed_bindings {
            normalize_type(&mut binding.value_type, &selections);
        }
    }
    if nominal_keys_changed && package.descriptor_index.is_some() {
        package.index_descriptors();
    }
    for (unit_index, function_index, parameter_index, selected) in signatures {
        let function = &mut package.units[unit_index].functions[function_index];
        if let Some(parameter_index) = parameter_index {
            function.parameters[parameter_index].value_type = Some(selected);
        } else {
            function.return_type = Some(selected);
        }
    }
    super::analysis::populate_function_aliases(package);
    super::analysis::populate_object_aliases(package);
    contract_propagation.finish();
    let applied_signature_reconciliation =
        crate::compilation_progress::start("applied native signatures", &target);
    populate_applied_native_signatures(package, &mut native_cache)?;
    applied_signature_reconciliation.finish();
    let capability_proofs = crate::compilation_progress::start("native capability proofs", &target);
    super::capabilities::populate_native_capabilities(package)?;
    capability_proofs.finish();
    native_cache.finish();
    Ok(())
}

fn populate_applied_native_signatures(
    package: &mut SemanticPackage,
    native_cache: &mut cache::NativeCache,
) -> Result<(), super::model::SemanticFailure> {
    use crate::syntax::{SyntaxKind, SyntaxNode};

    fn applications<'a>(node: &'a SyntaxNode, found: &mut Vec<&'a SyntaxNode>) {
        if node.kind == SyntaxKind::AppliedType {
            found.push(node);
        }
        for child in &node.children {
            applications(child, found);
        }
    }

    let mut candidates = BTreeMap::<&str, Vec<_>>::new();
    for unit in &package.units {
        for contract in &unit.functions {
            if let Some(native) = projected_contract(&package.projection, &unit.namespace, contract)
            {
                candidates
                    .entry(&contract.name)
                    .or_default()
                    .push((contract, native));
            }
        }
    }
    let mut selections = Vec::new();
    for (unit_index, unit) in package.units.iter().enumerate() {
        if unit.role == crate::SourceRole::Bundled {
            continue;
        }
        let mut nodes = Vec::new();
        applications(&unit.tree.root, &mut nodes);
        for node in nodes {
            let Some(mut base) = node.children.first() else {
                continue;
            };
            while matches!(
                base.kind,
                SyntaxKind::GroupExpression | SyntaxKind::TypeExpression
            ) && let Some(inner) = base.children.first()
            {
                base = inner;
            }
            let name_node = match base.kind {
                SyntaxKind::Name => base,
                SyntaxKind::MemberExpression | SyntaxKind::StaticMemberExpression => {
                    let Some(member) = base.children.last() else {
                        continue;
                    };
                    member
                }
                _ => continue,
            };
            let name = &unit.source.text()[name_node.span.start..name_node.span.end];
            let Some(contracts) = candidates.get(name) else {
                continue;
            };
            let Some(resolved) = super::namespaces::function_contract_for_call_with_safety(
                package,
                unit,
                node,
                crate::syntax::call_is_unsafe(node),
            ) else {
                continue;
            };
            let owner = super::objects::projected_call_owner_substitutions(package, unit, node)
                .map_err(|reason| {
                    super::diagnostics::failure(&unit.source, "T0118", reason, node.span)
                })?;
            for &(contract, native) in contracts {
                if resolved.span != contract.span {
                    continue;
                }
                if let Some(selected) = applied_native_signature(
                    native_cache,
                    package,
                    unit,
                    node,
                    contract,
                    native,
                    &owner,
                )? {
                    selections.push((unit_index, node.span, contract.span, selected));
                }
            }
        }
    }
    for (unit, application, contract, selected) in selections {
        package.units[unit]
            .projected_callable_applications
            .entry((application.file, application.start, application.end))
            .or_default()
            .insert((contract.file, contract.start, contract.end), selected);
    }
    Ok(())
}

fn applied_native_signature(
    native_cache: &mut cache::NativeCache,
    package: &SemanticPackage,
    unit: &super::model::SemanticUnit,
    application: &crate::syntax::SyntaxNode,
    contract: &super::model::FunctionContract,
    native: &crate::rust_interop::projection::NativeOperation,
    owner: &BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
) -> Result<Option<ValueType>, super::model::SemanticFailure> {
    use super::model::{CallableEffects, ElementType};
    use super::objects::{destination_projected_type, substitute_projected_generic};

    let binders = native
        .generic_parameters
        .iter()
        .filter(|parameter| {
            parameter.input_selected
                || native.destination_result.as_ref().is_some_and(|result| {
                    result
                        .parameters
                        .iter()
                        .any(|binder| binder.name == parameter.name)
                })
        })
        .collect::<Vec<_>>();
    let arguments = &application.children[1..];
    if binders.len() != arguments.len() {
        return Ok(None);
    }
    let mut substitutions = owner.clone();
    for (binder, argument) in binders.into_iter().zip(arguments) {
        let value = super::types::declared_value_type(
            unit,
            argument,
            &super::prelude::visible_descriptor_aliases(
                &unit.descriptor_aliases,
                argument.span.file,
                argument.span.start,
            ),
        )?;
        let projected = destination_projected_type(package, &value).map_err(|reason| {
            super::diagnostics::failure(&unit.source, "T0129", reason, argument.span)
        })?;
        substitutions.insert(binder.name.clone(), projected);
    }
    let specialize = |template: &crate::rust_interop::projection::ProjectedType| {
        substitutions
            .iter()
            .fold(template.clone(), |ty, (name, selected)| {
                substitute_projected_generic(&ty, name, selected)
            })
    };
    let result = specialize(&native.result);
    if result.contains_open_generic() {
        return Ok(None);
    }
    let Some(result) = cached_closed_projected_value_type(native_cache, package, &result) else {
        return Ok(None);
    };
    let parameters = contract
        .parameters
        .iter()
        .zip(&native.parameters)
        .map(|(parameter, native)| {
            let current = parameter.element_value_type()?;
            let associated = native
                .associated_type
                .as_ref()
                .map(|associated| specialize(&associated.ty));
            let selected = selected_signature_type(
                native_cache,
                package,
                &current,
                &specialize(&native.ty),
                associated.as_ref(),
            )?;
            parameter
                .callable_type()
                .map(|parameter| parameter.with_element_type(ElementType::new(selected)))
        })
        .collect::<Option<Vec<_>>>();
    let Some(parameters) = parameters else {
        return Ok(None);
    };
    let result = ElementType::new(result);
    let effects = CallableEffects::from_contract(contract);
    Ok(Some(if native.is_async() {
        ValueType::AsyncFunction(parameters, result, contract.task_transferability, effects)
    } else {
        ValueType::Function(parameters, result, effects)
    }))
}

fn cacheable_native_selection_input(value_type: &ValueType) -> bool {
    fn identity(value: &ObjectIdentity) -> bool {
        value
            .application
            .as_deref()
            .is_none_or(cacheable_native_selection_input)
            && value
                .type_arguments
                .iter()
                .all(cacheable_native_selection_input)
            && value
                .additional_native_arguments()
                .all(cacheable_native_selection_input)
    }
    match value_type {
        ValueType::InvocationScopedNative { region, family, .. } => {
            region.is_none() && identity(family)
        }
        ValueType::Object(value) => identity(value),
        ValueType::Union(values) => values.iter().all(cacheable_native_selection_input),
        ValueType::Optional(value) => cacheable_native_selection_input(value),
        ValueType::Reference(value)
        | ValueType::MutableReference(value)
        | ValueType::SharedReference(value)
        | ValueType::List(value)
        | ValueType::Set(value)
        | ValueType::UnorderedSet(value)
        | ValueType::Iterator(value)
        | ValueType::IterationStep(value)
        | ValueType::AsyncIterationStep(value)
        | ValueType::ChannelPair(value)
        | ValueType::ChannelSender(value)
        | ValueType::ChannelReceiver(value)
        | ValueType::ChannelSendOutcome(value)
        | ValueType::ChannelReceiveOutcome(value)
        | ValueType::DocumentDecodeOutcome(value)
        | ValueType::Task(value, _)
        | ValueType::ScopedTask(value, _)
        | ValueType::TaskOutcome(value)
        | ValueType::TaskGroup(value)
        | ValueType::Tuple(value, _) => cacheable_native_selection_input(value.value_type_ref()),
        ValueType::Map(key, value)
        | ValueType::UnorderedMap(key, value)
        | ValueType::Entry(key, value) => {
            cacheable_native_selection_input(key.value_type_ref())
                && cacheable_native_selection_input(value.value_type_ref())
        }
        ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) => {
            parameters
                .iter()
                .all(|parameter| cacheable_native_selection_input(parameter.value_type_ref()))
                && cacheable_native_selection_input(result.value_type_ref())
        }
        _ => true,
    }
}

fn cached_closed_projected_value_type(
    native_cache: &mut cache::NativeCache,
    package: &SemanticPackage,
    projected: &crate::rust_interop::projection::ProjectedType,
) -> Option<ValueType> {
    if !crate::cache_scope::enabled() {
        return closed_projected_value_type(package, projected);
    }
    let key = cache::query_key(&(1_u32, projected));
    if let Some(answer) = native_cache.get(&key) {
        return match answer {
            cache::CachedAnswer::Selected(value) => Some(value),
            cache::CachedAnswer::Unavailable => None,
        };
    }
    let value = closed_projected_value_type(package, projected);
    native_cache.insert(
        key,
        value.clone().map_or(
            cache::CachedAnswer::Unavailable,
            cache::CachedAnswer::Selected,
        ),
    );
    value
}

fn selected_signature_type(
    native_cache: &mut cache::NativeCache,
    package: &SemanticPackage,
    current: &ValueType,
    projected: &crate::rust_interop::projection::ProjectedType,
    associated: Option<&crate::rust_interop::projection::ProjectedType>,
) -> Option<ValueType> {
    if !crate::cache_scope::enabled() || !cacheable_native_selection_input(current) {
        return selected_signature_type_uncached(
            native_cache,
            package,
            current,
            projected,
            associated,
        );
    }
    let key = cache::query_key(&(2_u32, current, projected, associated));
    if let Some(answer) = native_cache.get(&key) {
        return match answer {
            cache::CachedAnswer::Selected(value) => Some(value),
            cache::CachedAnswer::Unavailable => None,
        };
    }
    let value =
        selected_signature_type_uncached(native_cache, package, current, projected, associated);
    native_cache.insert(
        key,
        value.clone().map_or(
            cache::CachedAnswer::Unavailable,
            cache::CachedAnswer::Selected,
        ),
    );
    value
}

fn selected_signature_type_uncached(
    native_cache: &mut cache::NativeCache,
    package: &SemanticPackage,
    current: &ValueType,
    projected: &crate::rust_interop::projection::ProjectedType,
    associated: Option<&crate::rust_interop::projection::ProjectedType>,
) -> Option<ValueType> {
    use crate::rust_interop::projection::{ProjectedKind, ProjectedType};
    // A native type refines the referent, never the caller's access to it.
    let mut refine = |inner: &super::model::ElementType| {
        selected_signature_type(
            native_cache,
            package,
            inner.value_type_ref(),
            projected,
            associated,
        )
        .map(super::model::ElementType::new)
    };
    match current {
        ValueType::Reference(inner) => return refine(inner).map(ValueType::Reference),
        ValueType::MutableReference(inner) => {
            return refine(inner).map(ValueType::MutableReference);
        }
        ValueType::SharedReference(inner) => return refine(inner).map(ValueType::SharedReference),
        _ => {}
    }
    if let (ValueType::Object(identity), Some(associated)) = (current, associated)
        && package
            .projection
            .item(&identity.namespace, &identity.name)
            .is_some_and(|item| matches!(item.kind, ProjectedKind::Interface(_)))
    {
        return Some(ValueType::Object(identity.clone().with_application(
            cached_closed_projected_value_type(native_cache, package, associated)?,
        )));
    }
    if matches!(current, ValueType::InvocationScopedNative { .. }) {
        // Scoped families retain their lifetime graph rather than becoming owned nominal values.
        return None;
    }
    if let ProjectedType::Foreign { .. } = projected
        && let Some(item) = package
            .projection
            .owner_for_projected_type(projected)
            .and_then(|(namespace, name)| package.projection.item(&namespace, &name))
        && matches!(
            item.kind,
            ProjectedKind::ForeignType {
                borrowed_view: true,
                ..
            }
        )
    {
        return None;
    }
    if matches!(
        projected,
        ProjectedType::OwnedInterface {
            associated_type: None,
            ..
        }
    ) && associated.is_none()
        && matches!(current, ValueType::Object(identity) if identity.application.is_some())
    {
        // Missing native slot metadata does not erase a written associated application.
        return Some(current.clone());
    }
    if let ProjectedType::OwnedInterface { .. } = projected
        && let Some(normalized) =
            cached_closed_projected_value_type(native_cache, package, projected)
    {
        return match (normalized, associated) {
            (ValueType::Object(identity), Some(associated)) => {
                Some(ValueType::Object(identity.with_application(
                    cached_closed_projected_value_type(native_cache, package, associated)?,
                )))
            }
            (normalized, _) => Some(normalized),
        };
    }
    if let ValueType::Object(identity) = current
        && !contains_open_value_type(current)
        && source_abi_nominal(package, identity)
    {
        return Some(ValueType::Object(canonical_source_nominal(
            package, identity,
        )));
    }
    if let ValueType::Object(identity) = current
        && !contains_open_value_type(current)
        && package
            .projection
            .item(&identity.namespace, &identity.name)
            .is_some_and(|item| matches!(item.kind, ProjectedKind::Interface(_)))
    {
        // Preserve authored nominal contracts; projected interface applications are normalized above.
        return Some(current.clone());
    }
    cached_closed_projected_value_type(native_cache, package, projected)
}

fn collect_written_native_selections(
    package: &SemanticPackage,
    value_type: &ValueType,
    unit_index: usize,
    span: Span,
    selections: &mut BTreeMap<ObjectIdentity, ObjectIdentity>,
    sites: &mut Vec<(ObjectIdentity, usize, Span)>,
) -> Result<(), super::model::SemanticFailure> {
    visit_native_objects(value_type, &mut |identity| {
        if package
            .projection
            .item(&identity.namespace, &identity.name)
            .is_none()
        {
            return Ok(());
        }
        if let Some(problem) = native_application_problem(package, identity) {
            return Err(super::diagnostics::failure(
                &package.units[unit_index].source,
                "T0117",
                problem,
                span,
            ));
        }
        sites.push((identity.clone(), unit_index, span));
        if let Some(selected) = super::objects::close_written_native_nominal(package, identity) {
            selections.insert(identity.clone(), selected);
        }
        Ok(())
    })
}
fn collect_inferred_native_selections(
    package: &SemanticPackage,
    value_type: &ValueType,
    selections: &mut BTreeMap<ObjectIdentity, ObjectIdentity>,
) {
    let _: Result<(), std::convert::Infallible> =
        visit_native_objects(value_type, &mut |identity| {
            if identity.native_projection.is_none()
                && !source_abi_nominal(package, identity)
                && !selections.contains_key(identity)
                && let Some(selected) =
                    super::objects::close_written_native_nominal(package, identity)
            {
                selections.insert(identity.clone(), selected);
            }
            Ok(())
        });
}

fn visit_native_objects<E>(
    value_type: &ValueType,
    visit: &mut impl FnMut(&ObjectIdentity) -> Result<(), E>,
) -> Result<(), E> {
    match value_type {
        ValueType::Object(identity) => {
            for argument in identity
                .type_arguments
                .iter()
                .chain(identity.application.iter().map(std::convert::AsRef::as_ref))
                .chain(identity.additional_native_arguments())
            {
                visit_native_objects(argument, visit)?;
            }
            visit(identity)?;
        }
        ValueType::Optional(inner) => visit_native_objects(inner, visit)?,
        ValueType::Reference(inner)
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
        | ValueType::ChannelReceiveOutcome(inner)
        | ValueType::ChannelSendOutcome(inner)
        | ValueType::DocumentDecodeOutcome(inner) => {
            visit_native_objects(inner.value_type_ref(), visit)?;
        }
        ValueType::Map(key, value)
        | ValueType::UnorderedMap(key, value)
        | ValueType::Entry(key, value) => {
            visit_native_objects(key.value_type_ref(), visit)?;
            visit_native_objects(value.value_type_ref(), visit)?;
        }
        ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) => {
            for parameter in parameters {
                visit_native_objects(parameter.value_type_ref(), visit)?;
            }
            visit_native_objects(result.value_type_ref(), visit)?;
        }
        _ => {}
    }
    Ok(())
}

fn native_application_problem(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
) -> Option<String> {
    let item = package
        .projection
        .item(&identity.namespace, &identity.name)?;
    let (crate::rust_interop::projection::ProjectedKind::ForeignType {
        generic_parameters: parameters,
        ..
    }
    | crate::rust_interop::projection::ProjectedKind::Enum {
        generic_parameters: parameters,
        ..
    }) = &item.kind
    else {
        return None;
    };
    let actual = if identity.type_arguments.is_empty() {
        usize::from(identity.application.is_some())
    } else {
        identity.type_arguments.len()
    };
    if actual > parameters.len() {
        return Some(format!(
            "native type `{}` accepts at most {} type arguments, found {actual}",
            identity.name,
            parameters.len()
        ));
    }
    if let Some(missing) = parameters
        .iter()
        .skip(actual)
        .find(|parameter| parameter.default.is_none())
    {
        return Some(format!(
            "native type `{}` requires type argument `{}`",
            identity.name, missing.name
        ));
    }
    None
}

#[expect(
    clippy::too_many_lines,
    reason = "Nominal-bound validation builds and discharges one proof set so evidence and source sites remain aligned."
)]
fn validate_native_nominal_bounds(
    package: &mut SemanticPackage,
    selections: &BTreeMap<ObjectIdentity, ObjectIdentity>,
    sites: &[(ObjectIdentity, usize, Span)],
) -> Result<(), super::model::SemanticFailure> {
    let mut questions = BTreeMap::new();
    for (identity, unit_index, span) in sites {
        if package
            .projection
            .item(&identity.namespace, &identity.name)
            .is_some_and(|item| {
                !matches!(
                    item.kind,
                    crate::rust_interop::projection::ProjectedKind::ForeignType { .. }
                        | crate::rust_interop::projection::ProjectedKind::Enum { .. }
                )
            })
        {
            continue;
        }
        let Some(selected) = selections.get(identity) else {
            if (!identity.type_arguments.is_empty() || identity.application.is_some())
                && !contains_open_type_argument(identity)
            {
                return Err(super::diagnostics::failure(
                    &package.units[*unit_index].source,
                    "T0117",
                    format!(
                        "native type application `{}` has no closed conversion",
                        identity.name
                    ),
                    *span,
                ));
            }
            continue;
        };
        let Some(item) = package.projection.item(&selected.namespace, &selected.name) else {
            continue;
        };
        let (crate::rust_interop::projection::ProjectedKind::ForeignType {
            generic_parameters,
            ..
        }
        | crate::rust_interop::projection::ProjectedKind::Enum {
            generic_parameters, ..
        }) = &item.kind
        else {
            continue;
        };
        let rust_arguments = generic_parameters
            .iter()
            .filter_map(|parameter| {
                let argument = selected.native_arguments.get(&parameter.name)?;
                Some((
                    parameter.name.clone(),
                    super::objects::destination_projected_type(package, argument)
                        .ok()?
                        .rust_type(),
                ))
            })
            .collect::<BTreeMap<_, _>>();
        for parameter in generic_parameters {
            let Some(rust_type) = rust_arguments.get(&parameter.name) else {
                continue;
            };
            for rust_bound in &parameter.rust_bounds {
                let question = crate::rust_interop::BoundQuestion {
                    rust_type: rust_type.clone(),
                    rust_bound: crate::rust_ir::instantiate_rust_generics(
                        rust_bound,
                        &rust_arguments,
                    ),
                    inferred_parameters: Vec::new(),
                };
                questions.entry(question).or_insert((*unit_index, *span));
            }
        }
    }
    if questions.is_empty() {
        return Ok(());
    }
    let projected_names = questions
        .keys()
        .flat_map(|question| [&question.rust_type, &question.rust_bound])
        .flat_map(|rust| {
            rust.split(|character: char| !character.is_alphanumeric() && character != '_')
        })
        .filter(|name| name.chars().next().is_some_and(char::is_uppercase))
        .filter_map(|name| {
            package
                .projection
                .item_named(name)
                .map(|item| (name.to_owned(), item.rust_path.clone()))
        })
        .collect::<BTreeMap<_, _>>();
    let questions = questions
        .into_iter()
        .map(|(mut question, site)| {
            question.rust_type =
                super::objects::qualify_projected_rust_names(&question.rust_type, &projected_names);
            question.rust_bound = super::objects::qualify_projected_rust_names(
                &question.rust_bound,
                &projected_names,
            );
            (question, site)
        })
        .collect::<BTreeMap<_, _>>();
    let workspace = package.root.join(".trn/dependencies");
    let report = crate::rust_interop::ProjectionOracle::for_program(
        &workspace,
        &package.projection.native_proof_identity(),
        package.projection.containment,
    )
    .prove_bounds(&questions.keys().cloned().collect::<Vec<_>>())
    .map_err(|error| {
        let (unit_index, span) = *questions.values().next().expect("questions are nonempty");
        super::diagnostics::failure(
            &package.units[unit_index].source,
            "T0119",
            format!(
                "native nominal bounds could not be validated: {}",
                error.message
            ),
            span,
        )
    })?;
    for evidence in &report.evidence {
        if evidence.answer != crate::rust_interop::ProbeAnswer::Yes {
            let (unit_index, span) = questions[&evidence.question];
            return Err(super::diagnostics::failure(
                &package.units[unit_index].source,
                "T0119",
                format!(
                    "native type argument `{}` does not satisfy `{}`",
                    evidence.question.rust_type, evidence.question.rust_bound
                ),
                span,
            ));
        }
    }
    package.native_probe_telemetry.record_bounds(report);
    Ok(())
}

fn contains_open_type_argument(identity: &ObjectIdentity) -> bool {
    identity.type_arguments.iter().any(contains_open_value_type)
        || identity
            .application
            .as_deref()
            .is_some_and(contains_open_value_type)
}

fn contains_open_value_type(value_type: &ValueType) -> bool {
    match value_type {
        ValueType::TypeParameter(_) | ValueType::ProjectedGeneric(_) => true,
        ValueType::Object(identity) => contains_open_type_argument(identity),
        ValueType::Optional(inner) => contains_open_value_type(inner),
        ValueType::Reference(inner)
        | ValueType::SharedReference(inner)
        | ValueType::List(inner)
        | ValueType::Set(inner)
        | ValueType::UnorderedSet(inner)
        | ValueType::Tuple(inner, _)
        | ValueType::Iterator(inner)
        | ValueType::IterationStep(inner)
        | ValueType::AsyncIterationStep(inner)
        | ValueType::Task(inner, _)
        | ValueType::ScopedTask(inner, _)
        | ValueType::TaskOutcome(inner)
        | ValueType::TaskGroup(inner)
        | ValueType::ChannelPair(inner)
        | ValueType::ChannelSender(inner)
        | ValueType::ChannelReceiver(inner)
        | ValueType::ChannelReceiveOutcome(inner)
        | ValueType::ChannelSendOutcome(inner)
        | ValueType::DocumentDecodeOutcome(inner) => {
            contains_open_value_type(inner.value_type_ref())
        }
        ValueType::Map(key, value)
        | ValueType::UnorderedMap(key, value)
        | ValueType::Entry(key, value) => {
            contains_open_value_type(key.value_type_ref())
                || contains_open_value_type(value.value_type_ref())
        }
        _ => false,
    }
}

fn normalize_type(
    value_type: &mut ValueType,
    selections: &BTreeMap<ObjectIdentity, ObjectIdentity>,
) {
    match value_type {
        ValueType::Object(identity) => {
            if let Some(selected) = selections.get(identity) {
                identity.clone_from(selected);
            }
        }
        ValueType::Optional(inner) => normalize_type(inner, selections),
        ValueType::Reference(inner)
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
        | ValueType::ChannelReceiveOutcome(inner)
        | ValueType::ChannelSendOutcome(inner)
        | ValueType::DocumentDecodeOutcome(inner) => {
            normalize_type(inner.value_type_mut(), selections);
        }
        ValueType::Map(key, value)
        | ValueType::UnorderedMap(key, value)
        | ValueType::Entry(key, value) => {
            normalize_type(key.value_type_mut(), selections);
            normalize_type(value.value_type_mut(), selections);
        }
        ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) => {
            for parameter in parameters {
                normalize_type(parameter.value_type_mut(), selections);
            }
            normalize_type(result.value_type_mut(), selections);
        }
        _ => {}
    }
}
