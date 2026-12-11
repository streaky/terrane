//! Admits projected Rust function signatures and invocation-scoped results.
use terrane_ir_interop::binders::type_mentions_generic;
use terrane_ir_interop::bounds::{anonymous_argument, receiver_predicates, render_native_bound};
use terrane_ir_interop::errors::{
    OPAQUE_ERROR, Placement, compiler_container, native_error_identity,
};
use terrane_ir_interop::futures::{Awaitable, Boundary, ConcreteFuture};
use terrane_ir_interop::loans::{Reference, contains_reference, require_projected_result_lender};
use terrane_ir_interop::public_bindings::require_fixed_arity;
use terrane_ir_interop::receiver::split_self;
use terrane_ir_interop::standard::ReturnContainer;
use terrane_ir_interop::views::{LifetimeInput, LifetimeOutput, type_contains_lifetime_argument};

use super::borrowed_graph::{input_loan, shared_text_reference};
use super::expand_output_alias;
use super::types::{
    invocation_scoped_sequence_impl_trait_input, structural_impl_trait_input,
    type_contains_borrowed_ref_after_aliases,
};
use super::{
    BTreeMap, BTreeSet, ChainRole, Function, GenericBound, GenericMonomorphisations,
    GenericParamDefKind, HashMap, Id, Item, ItemEnum, ItemSummary, ProjectedExecutionRequirements,
    ProjectedFunction, ProjectedGenericParameter, ProjectedParameter, ProjectedType,
    RequirementKnowledge, Type, default_generic_instantiation, generic_bounds,
    generic_monomorphisations, instantiated_nominal_name, project_associated_binding,
    project_borrowed_graph_type, project_callable_adapter_bounds, project_interface,
    project_invocation_scoped_type, project_struct_fields, project_type,
    projectable_interface_bound, receiver_kind, render_generic_bound, render_generic_bounds,
    resolved_path_name,
};

fn concrete_future_generics(
    future: &ConcreteFuture<'_>,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    outer_generics: &BTreeMap<String, ProjectedType>,
) -> Option<BTreeMap<String, ProjectedType>> {
    let mut concrete_generics = outer_generics.clone();
    for (parameter, argument) in future.type_bindings() {
        let projected = match argument {
            Type::Generic(name) => outer_generics
                .get(name)
                .cloned()
                .unwrap_or_else(|| ProjectedType::Generic(name.clone())),
            _ => project_type(argument, index, paths, outer_generics).ok()?,
        };
        concrete_generics.insert(parameter.to_owned(), projected);
    }
    Some(concrete_generics)
}

fn projected_error_identity(
    error: &Type,
    result: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Option<String> {
    if let Type::Generic(name) = error
        && let Some(projected @ ProjectedType::Foreign { .. }) = generics.get(name)
    {
        // Visibility is decided from the complete canonical facade inventory,
        // after all defining documents and re-export providers are projected.
        return Some(projected.rust_type());
    }
    let resolve = |path: &rustdoc_types::Path| resolved_path_name(path, paths);
    if matches!(error, Type::ResolvedPath(path)
        if index.get(&path.id).is_some_and(|item| matches!(item.inner, ItemEnum::TypeAlias(_))))
    {
        let expanded = expand_output_alias(error.clone(), index, paths, generics.clone()).ok();
        native_error_identity(
            error,
            result,
            expanded.as_ref().map(|(expanded, _)| expanded),
            paths,
            resolve,
        )
    } else {
        native_error_identity(error, result, Some(error), paths, resolve)
    }
}

pub(super) fn contains_owned_callback(ty: &ProjectedType) -> bool {
    match ty {
        ProjectedType::Callback {
            carrier: Some(_), ..
        } => true,
        ProjectedType::Sequence { item, .. }
        | ProjectedType::Set { item, .. }
        | ProjectedType::AsyncIterationStep(item)
        | ProjectedType::Optional(item)
        | ProjectedType::Reference { inner: item, .. } => contains_owned_callback(item),
        ProjectedType::Mapping { key, value, .. } => {
            contains_owned_callback(key) || contains_owned_callback(value)
        }
        ProjectedType::Tuple(items) => items.iter().any(contains_owned_callback),
        ProjectedType::Foreign { arguments, .. } => arguments.iter().any(contains_owned_callback),
        ProjectedType::InvocationScoped { owned, .. } => contains_owned_callback(owned),
        ProjectedType::Callback { result, .. } => contains_owned_callback(result),
        _ => false,
    }
}

pub(super) type FunctionGenerics<'a> = (
    &'a BTreeMap<String, ProjectedType>,
    Option<&'a rustdoc_types::Generics>,
);

pub(super) fn project_function_with_generics(
    function: &Function,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    public_paths: &BTreeMap<Id, String>,
    method_name: Option<&str>,
    generics: FunctionGenerics<'_>,
    allow_lifetime_output: bool,
) -> Result<ProjectedFunction, String> {
    project_function_inner(
        function,
        index,
        paths,
        public_paths,
        method_name,
        generics,
        allow_lifetime_output,
    )
}

pub(super) fn project_function(
    function: &Function,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    public_paths: &BTreeMap<Id, String>,
    method_name: Option<&str>,
    allow_lifetime_output: bool,
) -> Result<ProjectedFunction, String> {
    project_function_inner(
        function,
        index,
        paths,
        public_paths,
        method_name,
        (&BTreeMap::new(), None),
        allow_lifetime_output,
    )
}

fn open_chain_generics(
    function: &Function,
    index: &HashMap<Id, Item>,
) -> Option<BTreeMap<String, ProjectedType>> {
    let output = function.sig.output.as_ref()?;
    if function
        .sig
        .inputs
        .first()
        .is_some_and(|(name, _)| name == "self")
    {
        return None;
    }
    if !matches!(output, Type::ResolvedPath(_)) || !type_contains_lifetime_argument(output) {
        return None;
    }
    let has_terminal_associated_shape = function.generics.params.iter().any(|parameter| {
        type_mentions_generic(output, &parameter.name)
            && generic_bounds(parameter, function).iter().any(|bound| {
                let GenericBound::TraitBound { trait_, .. } = bound else {
                    return false;
                };
                let Some(Item {
                    inner: ItemEnum::Trait(declaration),
                    ..
                }) = index.get(&trait_.id)
                else {
                    return false;
                };
                let associated = declaration
                    .items
                    .iter()
                    .filter_map(|id| index.get(id).and_then(|item| item.name.as_deref()))
                    .collect::<BTreeSet<_>>();
                ["Arguments", "QueryResult", "Row"]
                    .into_iter()
                    .all(|name| associated.contains(name))
            })
    });
    if !has_terminal_associated_shape {
        return None;
    }
    let generics = function
        .generics
        .params
        .iter()
        .filter(|parameter| matches!(parameter.kind, GenericParamDefKind::Type { .. }))
        .map(|parameter| {
            (
                parameter.name.clone(),
                ProjectedType::Generic(parameter.name.clone()),
            )
        })
        .collect::<BTreeMap<_, _>>();
    (!generics.is_empty()).then_some(generics)
}

fn open_chain_result(
    output: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Option<ProjectedType> {
    let Type::ResolvedPath(path) = output else {
        return None;
    };
    let Item {
        inner: ItemEnum::Struct(structure),
        ..
    } = index.get(&path.id)?
    else {
        return None;
    };
    if !structure
        .generics
        .params
        .iter()
        .any(|parameter| matches!(parameter.kind, GenericParamDefKind::Lifetime { .. }))
    {
        return None;
    }
    let base_rust_path = resolved_path_name(path, paths);
    let arguments = structure
        .generics
        .params
        .iter()
        .filter_map(|parameter| match parameter.kind {
            GenericParamDefKind::Type { .. } => generics.get(&parameter.name).cloned(),
            _ => None,
        })
        .collect::<Vec<_>>();
    let rust_identity = format!(
        "{}<{}>",
        base_rust_path,
        arguments
            .iter()
            .map(ProjectedType::rust_type)
            .collect::<Vec<_>>()
            .join(", ")
    );
    Some(ProjectedType::Foreign {
        rust_path: base_rust_path.clone(),
        name: instantiated_nominal_name(
            base_rust_path.rsplit("::").next().unwrap_or("chain"),
            &rust_identity,
            &arguments,
        ),
        base_rust_path,
        arguments,
    })
}

fn input_has_owned_borrowed_view(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
) -> Result<bool, &'static str> {
    let resolved = match ty {
        Type::BorrowedRef { type_, .. } => type_.as_ref(),
        other => other,
    };
    let Type::ResolvedPath(path) = resolved else {
        return Ok(false);
    };
    let Some(Item {
        inner: ItemEnum::Struct(structure),
        attrs,
        ..
    }) = index.get(&path.id)
    else {
        return Ok(false);
    };
    if attrs
        .iter()
        .any(|attribute| matches!(attribute, rustdoc_types::Attribute::NonExhaustive))
    {
        return Ok(false);
    }
    let Ok((fields, borrowed_view)) = default_generic_instantiation(structure, index, paths)
        .and_then(|generics| project_struct_fields(structure, index, paths, &generics))
    else {
        return Ok(false);
    };
    if !borrowed_view {
        return Ok(false);
    }
    if matches!(
        ty,
        Type::BorrowedRef {
            is_mutable: true,
            ..
        }
    ) {
        return Err("owned descriptor views do not provide write-back for mutable native inputs");
    }
    if matches!(ty, Type::BorrowedRef { .. })
        && !fields
            .iter()
            .all(|field| field.conversion.supports_shared_view())
    {
        return Err("shared descriptor view requires Clone for independent owned native fields");
    }
    Ok(true)
}

#[expect(
    clippy::too_many_lines,
    reason = "function projection keeps generic selection and exact parameter contracts together"
)]
pub(super) fn project_function_inner(
    function: &Function,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    public_paths: &BTreeMap<Id, String>,
    method_name: Option<&str>,
    (supplied_generics, enclosing_generics): FunctionGenerics<'_>,
    allow_lifetime_output: bool,
) -> Result<ProjectedFunction, String> {
    require_fixed_arity(&function.sig)?;
    let open_chain = open_chain_generics(function, index);
    let GenericMonomorphisations {
        types: generic_types,
        destination_result,
        adapter_result_bounds,
    } = if let Some(types) = open_chain.clone() {
        GenericMonomorphisations {
            types,
            destination_result: None,
            adapter_result_bounds: BTreeMap::new(),
        }
    } else {
        generic_monomorphisations(function, index, paths, supplied_generics)
            .map_err(|reason| format!("generic selection: {reason}"))?
    };
    require_projected_result_lender(&function.sig)?;
    let (self_type, inputs) = split_self(&function.sig.inputs);
    let (receiver, receiver_lifetime) = if let Some(ty) = self_type {
        let (lifetime, _) = input_loan(
            ty,
            Reference::direct(ty),
            index,
            paths,
            &generic_types,
            "self",
        )?;
        (Some(receiver_kind(ty, paths)?), lifetime)
    } else {
        (None, None)
    };
    let mut parameters: Vec<ProjectedParameter> = Vec::new();
    for (parameter_index, (name, ty)) in inputs.iter().enumerate() {
        let parameter_index = parameter_index + usize::from(self_type.is_some());
        let reference = Reference::direct(ty);
        let (borrow_lifetime, static_str_reference) =
            input_loan(ty, reference, index, paths, &generic_types, name)?;
        if reference.is_none() && contains_reference(ty) {
            return Err("nested borrowed parameter cannot cross a projected boundary".to_owned());
        }
        let view_input =
            LifetimeInput::classify(ty, function.sig.output.as_ref(), allow_lifetime_output);
        if view_input == LifetimeInput::RequiresOwnedView
            && !input_has_owned_borrowed_view(ty, index, paths).map_err(str::to_owned)?
        {
            return Err(
                "input contains a lifetime-bearing foreign value with no non-escaping Terrane call representation"
                    .to_owned(),
            );
        }
        let (projected_type, impl_trait_parameter, inline_adapter_bounds) =
            if let Some(bounds) = anonymous_argument(ty) {
                let generic = format!("TerraneImpl{parameter_index}");
                if let Some((callback, result_bounds, _)) = project_callable_adapter_bounds(
                    &generic,
                    bounds,
                    index,
                    paths,
                    &generic_types,
                    false,
                )? {
                    (callback, Some(generic), Some(result_bounds))
                } else if let Some(projected) = invocation_scoped_sequence_impl_trait_input(
                    bounds,
                    index,
                    paths,
                    public_paths,
                    &generic_types,
                )? {
                    (projected, None, None)
                } else if let Some(projected) = structural_impl_trait_input(bounds, paths) {
                    (projected, Some(generic), None)
                } else if let Ok(projectable) = projectable_interface_bound(bounds, index, paths) {
                    let Some(Item {
                        inner: ItemEnum::Trait(declaration),
                        ..
                    }) = index.get(&projectable.id)
                    else {
                        return Err("`impl Trait` input has an unresolved trait bound".to_owned());
                    };
                    if project_interface(declaration, index, paths, &projectable.path).is_err() {
                        return Err(
                            "`impl Trait` input bound is not a projectable interface".to_owned()
                        );
                    }
                    (ProjectedType::Generic(generic.clone()), Some(generic), None)
                } else {
                    (ProjectedType::Generic(generic.clone()), Some(generic), None)
                }
            } else if let Some(element) = reference.and_then(Reference::shared_slice) {
                let item = project_type(element, index, paths, &generic_types)
                    .map_err(|reason| format!("parameter `{name}` slice element: {reason}"))?;
                (
                    ProjectedType::Sequence {
                        rust_path: format!("std::vec::Vec<{}>", item.rust_type()),
                        item: Box::new(item),
                    },
                    None,
                    None,
                )
            } else if view_input == LifetimeInput::ScopedResult {
                (
                    project_invocation_scoped_type(ty, index, paths, &generic_types)?,
                    None,
                    None,
                )
            } else {
                (
                    project_type(ty, index, paths, &generic_types)
                        .map_err(|reason| format!("parameter `{name}`: {reason}"))?,
                    None,
                    None,
                )
            };
        let mutable_borrow = reference.is_some_and(|reference| reference.loan.mutable);
        let borrowed = reference.is_some() || static_str_reference;
        if mutable_borrow
            && !matches!(projected_type, ProjectedType::Foreign { .. })
            && !(matches!(projected_type, ProjectedType::Generic(_))
                && function.generics.params.iter().any(|parameter| {
                    type_mentions_generic(ty, &parameter.name)
                        && projectable_interface_bound(
                            &generic_bounds(parameter, function),
                            index,
                            paths,
                        )
                        .is_ok()
                }))
        {
            return Err("mutable borrowed primitive parameters are not representable".to_owned());
        }
        let boxed_adapter = match &projected_type {
            ProjectedType::OwnedInterface {
                trait_path,
                auto_traits,
                associated_type,
                ..
            } => {
                let principal = associated_type.as_ref().map_or_else(
                    || trait_path.clone(),
                    |associated| {
                        format!(
                            "{trait_path}<{} = {}>",
                            associated.name,
                            associated.ty.rust_type()
                        )
                    },
                );
                Some((
                    format!("TerraneBoxed{parameter_index}"),
                    std::iter::once(principal)
                        .chain(auto_traits.iter().cloned())
                        .chain(std::iter::once("'static".to_owned()))
                        .collect::<Vec<_>>(),
                ))
            }
            _ => None,
        };
        let callable_adapter = inline_adapter_bounds
            .as_ref()
            .and_then(|bounds| match &projected_type {
                ProjectedType::Callback { result, .. } => match result.as_ref() {
                    ProjectedType::Generic(result) => Some((result.clone(), bounds.clone())),
                    _ => None,
                },
                _ => None,
            })
            .or_else(|| match (ty, &projected_type) {
                (Type::Generic(parameter), ProjectedType::Callback { result, .. }) => {
                    adapter_result_bounds
                        .get(parameter)
                        .and_then(|bounds| match result.as_ref() {
                            ProjectedType::Generic(result) => {
                                Some((result.clone(), bounds.clone()))
                            }
                            _ => None,
                        })
                }
                _ => None,
            });
        let generic_parameter = callable_adapter
            .as_ref()
            .map(|(name, _)| name.clone())
            .or(impl_trait_parameter)
            .or_else(|| boxed_adapter.as_ref().map(|(name, _)| name.clone()))
            .or_else(|| {
                function.generics.params.iter().find_map(|parameter| {
                    generic_types.get(&parameter.name).and_then(|projected| {
                        let exact_scoped_callback = matches!(
                            projected,
                            ProjectedType::Callback { result, .. }
                                if matches!(
                                    result.as_ref(),
                                    ProjectedType::InvocationScoped { .. }
                                )
                        );
                        ((matches!(projected, ProjectedType::Foreign { .. })
                            || exact_scoped_callback
                            || matches!(projected, ProjectedType::Generic(_))
                                && matches!(projected_type, ProjectedType::Generic(_)))
                            && type_mentions_generic(ty, &parameter.name))
                        .then(|| parameter.name.clone())
                    })
                })
            });
        let rendered_generic_bounds = if let Some((_, bounds)) = &callable_adapter {
            bounds.clone()
        } else if let Some((_, bounds)) = &boxed_adapter {
            bounds.clone()
        } else if let Some(name) = &generic_parameter {
            if name.starts_with("TerraneImpl") {
                anonymous_argument(ty)
                    .map(|bounds| {
                        bounds
                            .iter()
                            .map(|bound| {
                                render_generic_bound(
                                    bound,
                                    &function.generics.params,
                                    index,
                                    paths,
                                    &generic_types,
                                )
                            })
                            .collect()
                    })
                    .transpose()?
                    .unwrap_or_default()
            } else {
                let parameter = function
                    .generics
                    .params
                    .iter()
                    .find(|parameter| parameter.name == *name)
                    .expect("selected generic parameter must be declared");
                render_generic_bounds(parameter, function, index, paths, &generic_types)?
            }
        } else {
            Vec::new()
        };
        let associated_type = if let ProjectedType::OwnedInterface {
            associated_type, ..
        } = &projected_type
        {
            associated_type.clone()
        } else if let Some(name) = &generic_parameter {
            let bounds = if name.starts_with("TerraneImpl") {
                anonymous_argument(ty).map(<[_]>::to_vec)
            } else {
                function
                    .generics
                    .params
                    .iter()
                    .find(|parameter| parameter.name == *name)
                    .map(|parameter| generic_bounds(parameter, function))
            };
            bounds
                .as_deref()
                .and_then(|bounds| projectable_interface_bound(bounds, index, paths).ok())
                .map(|trait_| project_associated_binding(trait_, index, paths, &generic_types))
                .transpose()?
                .flatten()
        } else {
            None
        };
        let generic_interface = if let Some(name) = &generic_parameter {
            let bounds = if name.starts_with("TerraneImpl") {
                anonymous_argument(ty).map(<[_]>::to_vec)
            } else {
                function
                    .generics
                    .params
                    .iter()
                    .find(|parameter| parameter.name == *name)
                    .map(|parameter| generic_bounds(parameter, function))
            };
            bounds
                .as_deref()
                .and_then(|bounds| projectable_interface_bound(bounds, index, paths).ok())
                .and_then(|trait_| {
                    let Item {
                        inner: ItemEnum::Trait(declaration),
                        ..
                    } = index.get(&trait_.id)?
                    else {
                        return None;
                    };
                    project_interface(declaration, index, paths, &trait_.path)
                        .is_ok()
                        .then(|| paths.get(&trait_.id).map(|summary| summary.path.join("::")))
                        .flatten()
                })
        } else {
            None
        };
        let borrowed = borrowed
            || (generic_parameter
                .as_ref()
                .is_some_and(|name| name.starts_with("TerraneImpl"))
                && generic_interface.is_none()
                && matches!(projected_type, ProjectedType::String | ProjectedType::Bytes));
        let mut parameter_name = safe_parameter_name(name);
        if method_name.is_some_and(|function_name| function_name == parameter_name)
            || parameters
                .iter()
                .any(|parameter| parameter.name == parameter_name)
        {
            parameter_name = format!("{parameter_name}-value");
        }
        parameters.push(ProjectedParameter {
            borrowed_str: matches!(projected_type, ProjectedType::String)
                && (static_str_reference
                    || reference.is_some_and(|reference| shared_text_reference(reference, index))
                    || borrowed && generic_parameter.is_some() && reference.is_none()),
            name: parameter_name,
            ty: projected_type,
            borrowed,
            mutable_borrow,
            borrow_lifetime,
            generic_parameter,
            generic_interface,
            generic_bounds: rendered_generic_bounds,
            associated_type,
        });
    }
    let boundary = Boundary::classify(function, index, paths, enclosing_generics);
    let (effective_output, output_generic_types) = match &boundary.awaitable {
        Some(Awaitable::Boxed(output)) => (output.cloned(), generic_types.clone()),
        Some(Awaitable::Opaque(output)) => (Some((*output).clone()), generic_types.clone()),
        Some(Awaitable::Unproven(path)) => {
            return Err(format!(
                "cannot prove Rust future implementation applies to return type `{}`",
                resolved_path_name(path, paths)
            ));
        }
        Some(Awaitable::Concrete(future)) => {
            let generics = concrete_future_generics(future, index, paths, &generic_types)
                .ok_or_else(|| "cannot project Rust future Output type arguments".to_owned())?;
            (Some(future.output.clone()), generics)
        }
        None => (function.sig.output.clone(), generic_types.clone()),
    };
    let imported_alias_output = effective_output.as_ref().filter(|output| {
        matches!(output, Type::ResolvedPath(path)
            if index.get(&path.id).is_some_and(|item| item.crate_id != 0 && matches!(item.inner, ItemEnum::TypeAlias(_))))
    }).map(|output| (output.clone(), output_generic_types.clone()));
    let (effective_output, output_generic_types) = match effective_output {
        Some(output) => {
            let (output, generics) =
                expand_output_alias(output, index, paths, output_generic_types)?;
            (Some(output), generics)
        }
        None => (None, output_generic_types),
    };
    let output_contains_borrowed_ref = match effective_output.as_ref() {
        Some(output) => {
            type_contains_borrowed_ref_after_aliases(output, index, paths, &output_generic_types)?
        }
        None => false,
    };
    boundary.validate_completion(output_contains_borrowed_ref)?;
    if function
        .sig
        .inputs
        .iter()
        .any(|(_, ty)| input_has_owned_borrowed_view(ty, index, paths).unwrap_or(false))
        && effective_output
            .as_ref()
            .is_some_and(|ty| type_contains_lifetime_argument(ty) || output_contains_borrowed_ref)
        && !effective_output
            .as_ref()
            .and_then(Reference::direct)
            .is_some_and(|reference| shared_text_reference(reference, index))
    {
        return Err("a temporary descriptor native view cannot escape its call; return an independent owned result".to_owned());
    }
    let mut error = None;
    let mut error_optional_depth = 0;
    let project_output = |ty: &Type, generics: &BTreeMap<String, ProjectedType>| {
        let original = (ty, generics);
        let expanded = if matches!(ty, Type::ResolvedPath(path)
            if index.get(&path.id).is_some_and(|item| matches!(item.inner, ItemEnum::TypeAlias(_))))
        {
            Some(expand_output_alias(
                ty.clone(),
                index,
                paths,
                generics.clone(),
            )?)
        } else {
            None
        };
        let (ty, generics) = expanded
            .as_ref()
            .map_or(original, |(ty, generics)| (ty, generics));
        if type_contains_borrowed_ref_after_aliases(ty, index, paths, generics)? {
            return project_borrowed_graph_type(ty, index, paths, generics);
        }
        let lifetime = LifetimeOutput::classify(ty, paths);
        if allow_lifetime_output && lifetime.needs_scope() {
            project_invocation_scoped_type(ty, index, paths, generics)
        } else {
            let projected = project_type(ty, index, paths, generics)?;
            if lifetime.needs_scope() {
                return Err(
                    "lifetime-bearing native output requires a scoped owner/lender representation"
                        .to_owned(),
                );
            }
            super::types::retain_imported_nominal_identity(
                original.0, projected, index, paths, original.1,
            )
        }
    };
    let result = if let Some(output) = effective_output.as_ref() {
        let container = compiler_container(output, paths);
        if let Some((ReturnContainer::Result, arguments)) = container {
            let parts = Placement::Direct.compiler_parts(arguments)?;
            let projected = project_output(parts.success, &output_generic_types)
                .map_err(|reason| format!("projected result value: {reason}"))?;
            if projected.rust_type().contains('&')
                && !matches!(
                    projected,
                    ProjectedType::InvocationScoped {
                        expression_scoped: true,
                        ..
                    }
                )
                && !projected.needs_borrowed_leaf_conversion()
            {
                return Err("borrowed result values cannot cross a projected boundary".to_owned());
            }
            error = parts
                .error
                .and_then(|ty| {
                    projected_error_identity(ty, output, index, paths, &output_generic_types)
                })
                .or_else(|| Some(OPAQUE_ERROR.to_owned()));
            projected
        } else if output_contains_borrowed_ref {
            project_output(output, &output_generic_types)?
        } else if let Some((ReturnContainer::Option, arguments)) = container {
            let value = arguments
                .optional_value()
                .ok_or_else(|| "Option has no value type".to_owned())?;
            let expansion = if matches!(value, Type::ResolvedPath(path)
                if index.get(&path.id).is_some_and(|item| matches!(item.inner, ItemEnum::TypeAlias(_))))
            {
                Some(expand_output_alias(
                    value.clone(),
                    index,
                    paths,
                    output_generic_types.clone(),
                )?)
            } else {
                None
            };
            let (value, optional_generics) = expansion
                .as_ref()
                .map_or((value, &output_generic_types), |(value, generics)| {
                    (value, generics)
                });
            if let Some((ReturnContainer::Result, arguments)) = compiler_container(value, paths) {
                let placement = Placement::InsideOption;
                let parts = placement.compiler_parts(arguments)?;
                let projected = project_output(parts.success, optional_generics)
                    .map_err(|reason| format!("projected nested result value: {reason}"))?;
                if projected.rust_type().contains('&') {
                    return Err(
                        "borrowed nested result values cannot cross a projected boundary"
                            .to_owned(),
                    );
                }
                error = parts
                    .error
                    .and_then(|ty| {
                        projected_error_identity(ty, value, index, paths, optional_generics)
                    })
                    .or_else(|| Some(OPAQUE_ERROR.to_owned()));
                error_optional_depth = placement.optional_depth();
                ProjectedType::Optional(Box::new(projected))
            } else {
                ProjectedType::Optional(Box::new(
                    project_output(value, optional_generics)
                        .map_err(|reason| format!("projected optional value: {reason}"))?,
                ))
            }
        } else {
            let (source_output, source_generics) = imported_alias_output
                .as_ref()
                .map_or((output, &output_generic_types), |(output, generics)| {
                    (output, generics)
                });
            project_output(source_output, source_generics).or_else(|reason| {
                // An open nominal fallback must not erase a lifetime contract
                // rejected by the scoped-output classifier above.
                if type_contains_lifetime_argument(output) {
                    return Err(reason);
                }
                open_chain_result(output, index, paths, &output_generic_types)
                    .ok_or_else(|| format!("projected output: {reason}"))
            })?
        }
    } else {
        ProjectedType::None
    };
    if result.contains_opaque()
        && !matches!(result, ProjectedType::Foreign { .. })
        && !matches!(
            result,
            ProjectedType::Opaque {
                anonymous_chain: true,
                ..
            }
        )
    {
        return Err("producer-selected opaque result requires a named foreign owner".to_owned());
    }
    if open_chain.is_none()
        && allow_lifetime_output
        && let Some(Type::ResolvedPath(path)) = effective_output.as_ref()
        && let Some(Item {
            inner: ItemEnum::Struct(structure),
            ..
        }) = index.get(&path.id)
        && structure
            .generics
            .params
            .iter()
            .any(|parameter| matches!(parameter.kind, GenericParamDefKind::Lifetime { .. }))
        && let ProjectedType::Foreign { arguments, .. } = &result
        && arguments.len()
            != structure
                .generics
                .params
                .iter()
                .filter(|parameter| matches!(parameter.kind, GenericParamDefKind::Type { .. }))
                .count()
    {
        return Err("lifetime-bearing chain result has unresolved generic state".to_owned());
    }
    if matches!(result, ProjectedType::OwnedInterface { .. }) {
        return Err(
            "owning trait-object carrier results cannot cross a projected boundary".to_owned(),
        );
    }
    if contains_owned_callback(&result) {
        return Err("owned callback results cannot cross a projected boundary".to_owned());
    }
    let mut generic_parameters = function
        .generics
        .params
        .iter()
        .filter(|parameter| {
            matches!(
                generic_types.get(&parameter.name),
                Some(ProjectedType::Generic(_))
            )
        })
        .map(|parameter| {
            Ok(ProjectedGenericParameter {
                name: parameter.name.clone(),
                input_selected: parameters
                    .iter()
                    .any(|input| input.ty.contains_generic(&parameter.name)),
                rust_bounds: render_generic_bounds(
                    parameter,
                    function,
                    index,
                    paths,
                    &generic_types,
                )?,
                default: None,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    generic_parameters.extend(parameters.iter().filter_map(|parameter| {
        let name = match &parameter.ty {
            ProjectedType::Generic(name) if name.starts_with("TerraneImpl") => name,
            ProjectedType::Callback { result, .. }
                if parameter.generic_parameter.as_ref().is_some_and(|name| {
                    result.as_ref() == &ProjectedType::Generic(name.clone())
                }) =>
            {
                parameter.generic_parameter.as_ref().expect("checked above")
            }
            _ => return None,
        };
        Some(ProjectedGenericParameter {
            name: name.clone(),
            input_selected: true,
            rust_bounds: parameter.generic_bounds.clone(),
            default: None,
        })
    }));
    let mut merged_generic_parameters: Vec<ProjectedGenericParameter> = Vec::new();
    for generic in generic_parameters {
        if let Some(existing) = merged_generic_parameters
            .iter_mut()
            .find(|existing| existing.name == generic.name)
        {
            existing.input_selected |= generic.input_selected;
            existing.rust_bounds.extend(generic.rust_bounds);
            existing.rust_bounds.sort();
            existing.rust_bounds.dedup();
        } else {
            merged_generic_parameters.push(generic);
        }
    }
    let generic_parameters = merged_generic_parameters;
    let rust_generic_arguments = terrane_ir_interop::binders::type_parameters(&function.generics)
        .filter(|parameter| !parameter.is_synthetic)
        .map(|parameter| {
            generic_types
                .get(parameter.name)
                .cloned()
                .unwrap_or_else(|| ProjectedType::Generic(parameter.name.to_owned()))
        })
        .collect();
    let chain_role = matches!(
        &result,
        ProjectedType::InvocationScoped {
            expression_scoped: true,
            ..
        }
    )
    .then_some(ChainRole::Root);
    let mut receiver_bounds = Vec::new();
    if receiver.is_some() {
        for (local, bound) in receiver_predicates(&function.generics) {
            let bound = render_native_bound(bound, &function.generics.params, local, |trait_| {
                super::render_resolved_path(trait_, index, paths, &generic_types)
            })?;
            if generic_parameters.iter().any(|parameter| {
                parameter.input_selected
                    && bound
                        .split(|character: char| {
                            !character.is_ascii_alphanumeric() && character != '_'
                        })
                        .any(|token| token == parameter.name)
            }) {
                receiver_bounds.push(bound);
            }
        }
        receiver_bounds.sort_unstable();
        receiver_bounds.dedup();
    }
    Ok(ProjectedFunction {
        receiver_bounds,
        operation_owner_generics: Vec::new(),
        name: method_name.unwrap_or_default().to_owned(),
        native_owner: None,
        native_path: None,
        parameters,
        result,
        generic_parameters,
        rust_generic_arguments,
        destination_result,
        error,
        is_async: boundary.awaits_completion(),
        is_unsafe: function.header.is_unsafe,
        into_future: matches!(boundary.awaitable, Some(Awaitable::Concrete(_))),
        execution_requirements: boundary.awaits_completion().then_some(
            ProjectedExecutionRequirements {
                runtime_context: RequirementKnowledge::Unknown,
                wake_support: RequirementKnowledge::Required,
                transfer: RequirementKnowledge::Unknown,
            },
        ),
        enum_operation: None,
        error_optional_depth,
        chain_role,
        receiver_lifetime,
        receiver,
    })
}

pub(super) fn promote_async_endpoint_methods(methods: &mut [ProjectedFunction]) {
    use terrane_ir_interop::protocols::{
        EndpointPromotion, EndpointResult, endpoint_promotion, is_endpoint_close,
    };

    if !methods.iter().any(|method| {
        is_endpoint_close(
            &method.name,
            method.receiver.map(Into::into),
            method.parameters.len(),
        )
    }) {
        return;
    }
    for method in methods {
        let result = match &method.result {
            ProjectedType::Optional(_) => EndpointResult::Optional,
            ProjectedType::Bool => EndpointResult::Boolean,
            _ => EndpointResult::Other,
        };
        match endpoint_promotion(
            &method.name,
            method.receiver.map(Into::into),
            method.is_async,
            method.error.is_some(),
            method.parameters.len(),
            result,
        ) {
            Some(EndpointPromotion::IterationStep) => {
                let ProjectedType::Optional(item) =
                    std::mem::replace(&mut method.result, ProjectedType::None)
                else {
                    unreachable!("iteration promotion requires an optional result");
                };
                method.result = ProjectedType::AsyncIterationStep(item);
            }
            Some(EndpointPromotion::SendOutcome) => method.result = ProjectedType::AsyncSinkOutcome,
            None => {}
        }
    }
}
fn safe_parameter_name(name: &str) -> String {
    if matches!(
        name,
        "as" | "await"
            | "case"
            | "catch"
            | "class"
            | "else"
            | "finally"
            | "for"
            | "function"
            | "goto"
            | "if"
            | "import"
            | "is"
            | "label"
            | "linear"
            | "match"
            | "move"
            | "namespace"
            | "ref"
            | "return"
            | "rust"
            | "throw"
            | "unsafe"
            | "use"
            | "when"
            | "select"
            | "yield"
    ) {
        format!("{name}_")
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustdoc_types::GenericArg;

    fn output_function(output: Type) -> Function {
        Function {
            sig: rustdoc_types::FunctionSignature {
                inputs: Vec::new(),
                output: Some(output),
                is_c_variadic: false,
            },
            generics: rustdoc_types::Generics {
                params: Vec::new(),
                where_predicates: Vec::new(),
            },
            header: rustdoc_types::FunctionHeader {
                is_const: false,
                is_unsafe: false,
                is_async: false,
                abi: rustdoc_types::Abi::Rust,
            },
            has_body: true,
            default_unstable: None,
        }
    }

    #[test]
    fn boxed_completion_uses_defining_alias() {
        use terrane_ir_interop::futures::BOX_FUTURE_PATH;

        let summary = |crate_id, path: &str| ItemSummary {
            crate_id,
            path: path.split("::").map(str::to_owned).collect(),
            kind: rustdoc_types::ItemKind::TypeAlias,
        };
        let actual = Id(1);
        let lookalike = Id(2);
        let paths = super::super::rustdoc_support::facade_projection_paths(
            &HashMap::from([
                (actual, summary(1, BOX_FUTURE_PATH)),
                (lookalike, summary(0, "fixture::Immediate")),
            ]),
            &BTreeMap::from([
                (BOX_FUTURE_PATH.to_owned(), "facade::Task".to_owned()),
                ("fixture::Immediate".to_owned(), BOX_FUTURE_PATH.to_owned()),
            ]),
        );
        let output = Type::Primitive("bool".into());
        let boxed = output_function(Type::ResolvedPath(rustdoc_types::Path {
            id: actual,
            path: "facade::Task".into(),
            args: Some(Box::new(rustdoc_types::GenericArgs::AngleBracketed {
                args: vec![
                    GenericArg::Lifetime("'static".into()),
                    GenericArg::Type(output.clone()),
                ],
                constraints: Vec::new(),
            })),
        }));
        let ordinary = output_function(Type::ResolvedPath(rustdoc_types::Path {
            id: lookalike,
            path: BOX_FUTURE_PATH.into(),
            args: None,
        }));
        let index = HashMap::from([(
            lookalike,
            Item {
                id: lookalike,
                crate_id: 0,
                name: Some("Immediate".into()),
                span: None,
                visibility: rustdoc_types::Visibility::Public,
                docs: None,
                links: HashMap::new(),
                attrs: Vec::new(),
                deprecation: None,
                const_stability: None,
                stability: None,
                inner: ItemEnum::TypeAlias(rustdoc_types::TypeAlias {
                    type_: output,
                    generics: ordinary.generics.clone(),
                }),
            },
        )]);
        let project = |function| {
            project_function(function, &index, &paths, &BTreeMap::new(), None, false).unwrap()
        };
        let genuine = project(&boxed);
        assert!(genuine.is_async);
        assert_eq!(genuine.result, ProjectedType::Bool);
        let spoofed = project(&ordinary);
        assert!(!spoofed.is_async);
        assert_eq!(spoofed.result, ProjectedType::Bool);
    }

    fn item(id: u32, name: Option<&str>, inner: ItemEnum) -> (Id, Item) {
        let id = Id(id);
        (
            id,
            Item {
                id,
                crate_id: 0,
                name: name.map(str::to_owned),
                span: None,
                visibility: rustdoc_types::Visibility::Public,
                docs: None,
                links: HashMap::new(),
                attrs: vec![],
                deprecation: None,
                const_stability: None,
                stability: None,
                inner,
            },
        )
    }

    #[test]
    fn unproven_future_reports_gap() {
        use rustdoc_types::{
            GenericArgs, GenericParamDef, Impl, ItemKind, Path, Struct, StructKind,
        };

        let owner = |argument| Path {
            id: Id(1),
            path: "fixture::Value".into(),
            args: Some(Box::new(GenericArgs::AngleBracketed {
                args: vec![GenericArg::Type(argument)],
                constraints: vec![],
            })),
        };
        let trait_path = |id, path: &str| Path {
            id: Id(id),
            path: path.to_owned(),
            args: None,
        };
        let summary = |kind, path: &str| ItemSummary {
            kind,
            crate_id: 1,
            path: path.split("::").map(str::to_owned).collect(),
        };
        let function = output_function(Type::ResolvedPath(owner(Type::Primitive("i64".into()))));
        let mut generics = function.generics.clone();
        generics.params.push(GenericParamDef {
            name: "T".into(),
            kind: GenericParamDefKind::Type {
                bounds: vec![GenericBound::TraitBound {
                    trait_: trait_path(5, "dependency::Condition"),
                    generic_params: vec![],
                    modifier: rustdoc_types::TraitBoundModifier::None,
                }],
                default: None,
                is_synthetic: false,
            },
        });
        let index = HashMap::from([
            item(
                1,
                Some("Value"),
                ItemEnum::Struct(Struct {
                    kind: StructKind::Unit,
                    generics: generics.clone(),
                    impls: vec![Id(2)],
                }),
            ),
            item(
                2,
                None,
                ItemEnum::Impl(Impl {
                    is_unsafe: false,
                    generics,
                    provided_trait_methods: vec![],
                    trait_: Some(trait_path(4, "IntoFuture")),
                    for_: Type::ResolvedPath(owner(Type::Generic("T".into()))),
                    items: vec![Id(3)],
                    is_negative: false,
                    is_synthetic: false,
                    blanket_impl: None,
                }),
            ),
            item(
                3,
                Some("Output"),
                ItemEnum::AssocType {
                    generics: function.generics.clone(),
                    bounds: vec![],
                    type_: Some(Type::Primitive("bool".into())),
                    default_unstable: None,
                },
            ),
        ]);
        let paths = HashMap::from([
            (Id(1), summary(ItemKind::Struct, "fixture::Value")),
            (
                Id(4),
                summary(ItemKind::Trait, "core::future::into_future::IntoFuture"),
            ),
            (Id(5), summary(ItemKind::Trait, "dependency::Condition")),
        ]);
        assert_eq!(
            project_function(&function, &index, &paths, &BTreeMap::new(), None, false).unwrap_err(),
            "cannot prove Rust future implementation applies to return type `fixture::Value`"
        );
    }

    #[test]
    fn destination_keeps_all_rust_bounds() {
        let parameter = Type::Generic("T".to_owned());
        let mut function = output_function(parameter.clone());
        let bound = |id, spelling: &str| GenericBound::TraitBound {
            trait_: rustdoc_types::Path {
                id: Id(id),
                path: spelling.to_owned(),
                args: None,
            },
            generic_params: Vec::new(),
            modifier: rustdoc_types::TraitBoundModifier::None,
        };
        function
            .generics
            .params
            .push(rustdoc_types::GenericParamDef {
                name: "T".to_owned(),
                kind: GenericParamDefKind::Type {
                    bounds: vec![bound(1, "Default")],
                    default: None,
                    is_synthetic: false,
                },
            });
        function
            .generics
            .where_predicates
            .push(rustdoc_types::WherePredicate::BoundPredicate {
                type_: parameter,
                bounds: vec![bound(2, "Copy")],
                generic_params: Vec::new(),
            });
        let paths = HashMap::from([
            (Id(1), "core::default::Default"),
            (Id(2), "core::marker::Copy"),
        ])
        .into_iter()
        .map(|(id, path)| {
            (
                id,
                ItemSummary {
                    crate_id: 1,
                    path: path.split("::").map(str::to_owned).collect(),
                    kind: rustdoc_types::ItemKind::Trait,
                },
            )
        })
        .collect();
        let projected = project_function(
            &function,
            &HashMap::new(),
            &paths,
            &BTreeMap::new(),
            None,
            false,
        )
        .unwrap();
        let destination = projected.destination_result.unwrap();
        let [selected] = destination.parameters.as_slice() else {
            panic!("the result has exactly one destination-selected parameter");
        };
        assert_eq!(selected.name, "T");
        assert_eq!(
            selected.rust_bounds,
            ["core::default::Default", "core::marker::Copy"]
        );
    }

    #[test]
    fn missing_output_alias() {
        let output = Type::ResolvedPath(rustdoc_types::Path {
            path: "Value".to_owned(),
            id: Id(1),
            args: None,
        });
        let paths = HashMap::from([(
            Id(1),
            ItemSummary {
                crate_id: 1,
                path: vec!["owner".to_owned(), "Value".to_owned()],
                kind: rustdoc_types::ItemKind::TypeAlias,
            },
        )]);
        let reason = project_function(
            &output_function(output),
            &HashMap::new(),
            &paths,
            &BTreeMap::new(),
            Some("read"),
            false,
        )
        .unwrap_err();
        assert!(
            reason.contains("output type alias `owner::Value`"),
            "{reason}"
        );
        assert!(reason.contains("defining Rustdoc document"), "{reason}");
    }

    fn container(name: &str, id: u32, arguments: Vec<Type>) -> Type {
        Type::ResolvedPath(rustdoc_types::Path {
            path: name.to_owned(),
            id: Id(id),
            args: Some(Box::new(rustdoc_types::GenericArgs::AngleBracketed {
                args: arguments.into_iter().map(GenericArg::Type).collect(),
                constraints: Vec::new(),
            })),
        })
    }

    fn output_paths(result_owner: &str, option_owner: &str) -> HashMap<Id, ItemSummary> {
        use rustdoc_types::ItemKind::{Enum, Struct, TypeAlias};

        let result_kind = if result_owner.contains("::io::") {
            TypeAlias
        } else {
            Enum
        };
        [
            (Id(1), result_owner, result_kind),
            (Id(2), "std::io::Error", Struct),
            (Id(3), option_owner, Enum),
            (Id(4), "owner::Either", Enum),
        ]
        .into_iter()
        .map(|(id, owner, kind)| {
            (
                id,
                ItemSummary {
                    crate_id: 1,
                    path: owner.split("::").map(str::to_owned).collect(),
                    kind,
                },
            )
        })
        .collect()
    }

    #[test]
    fn output_alias_boundaries() {
        let value = Type::Primitive("i64".to_owned());
        let error = Type::ResolvedPath(rustdoc_types::Path {
            path: "std::io::Error".to_owned(),
            id: Id(2),
            args: None,
        });
        for (renamed, result_owner, option_owner) in [
            (false, "core::result::Result", "core::option::Option"),
            (true, "std::result::Result", "std::option::Option"),
            (true, "std::io::error::Result", "core::option::Option"),
        ] {
            let paths = output_paths(result_owner, option_owner);
            let optional =
                |value| container(if renamed { "Maybe" } else { "Option" }, 3, vec![value]);
            let fallible = container(
                if renamed { "Outcome" } else { "Result" },
                1,
                vec![value.clone(), error.clone()],
            );
            for (case, output, result, error) in [
                (
                    "result",
                    fallible.clone(),
                    ProjectedType::Int,
                    Some("std::io::Error"),
                ),
                (
                    "option",
                    optional(value.clone()),
                    ProjectedType::Optional(Box::new(ProjectedType::Int)),
                    None,
                ),
                (
                    "optional-result",
                    optional(fallible),
                    ProjectedType::Optional(Box::new(ProjectedType::Int)),
                    Some("std::io::Error"),
                ),
                (
                    "result-optional",
                    container("Outcome", 1, vec![optional(value.clone()), error.clone()]),
                    ProjectedType::Optional(Box::new(ProjectedType::Int)),
                    Some("std::io::Error"),
                ),
            ] {
                let function = output_function(output);
                let projected = project_function(
                    &function,
                    &HashMap::new(),
                    &paths,
                    &BTreeMap::new(),
                    Some("read"),
                    false,
                )
                .unwrap();
                assert_eq!(projected.result, result, "{case}, renamed={renamed}");
                assert_eq!(
                    projected.error.as_deref(),
                    error,
                    "{case}, renamed={renamed}"
                );
                assert_eq!(
                    projected.error_optional_depth,
                    usize::from(case == "optional-result"),
                    "{case}, renamed={renamed}",
                );
            }
        }
    }

    #[test]
    fn custom_result_is_not_fallible() {
        let result_owner = "core::result::Result";
        let fallible = container(
            "Result",
            1,
            vec![
                Type::Primitive("i64".to_owned()),
                Type::ResolvedPath(rustdoc_types::Path {
                    path: "std::io::Error".to_owned(),
                    id: Id(2),
                    args: None,
                }),
            ],
        );
        let nested = container(
            "Result",
            4,
            vec![fallible, Type::Primitive("bool".to_owned())],
        );
        let projected = project_function(
            &output_function(nested),
            &HashMap::new(),
            &output_paths(result_owner, "core::option::Option"),
            &BTreeMap::new(),
            Some("read"),
            false,
        )
        .unwrap();
        assert!(matches!(
            projected.result,
            ProjectedType::Foreign { base_rust_path, arguments, .. }
                if base_rust_path == "owner::Either"
                    && matches!(
                        arguments.as_slice(),
                        [ProjectedType::Foreign { base_rust_path, .. }, ProjectedType::Bool]
                            if base_rust_path == result_owner
                    )
        ));
        assert_eq!(projected.error, None);
        assert_eq!(projected.error_optional_depth, 0);
    }

    #[test]
    fn c_variadic_tail_is_not_fixed_arity() {
        let mut function = Function {
            sig: rustdoc_types::FunctionSignature {
                inputs: vec![("count".to_owned(), Type::Primitive("i32".to_owned()))],
                output: Some(Type::Primitive("i32".to_owned())),
                is_c_variadic: true,
            },
            generics: rustdoc_types::Generics {
                params: Vec::new(),
                where_predicates: Vec::new(),
            },
            header: rustdoc_types::FunctionHeader {
                is_const: false,
                is_unsafe: true,
                is_async: false,
                abi: rustdoc_types::Abi::C { unwind: false },
            },
            has_body: true,
            default_unstable: None,
        };
        let project = |function: &Function| {
            project_function(
                function,
                &HashMap::new(),
                &HashMap::new(),
                &BTreeMap::new(),
                Some("sum"),
                false,
            )
        };
        assert!(project(&function).unwrap_err().contains("C-variadic"));
        let item = Item {
            id: Id(1),
            crate_id: 0,
            name: Some("sum".to_owned()),
            span: None,
            visibility: rustdoc_types::Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            stability: None,
            const_stability: None,
            inner: ItemEnum::Function(function.clone()),
        };
        assert!(
            super::super::partial::partial_projection(&item, &HashMap::new(), &HashMap::new())
                .is_none()
        );
        function.sig.is_c_variadic = false;
        let fixed = project(&function).unwrap();
        assert_eq!(fixed.parameters[0].name, "count");
        assert_eq!(
            fixed.parameters[0].ty,
            ProjectedType::RustInt("i32".to_owned())
        );
        assert_eq!(fixed.result, ProjectedType::RustInt("i32".to_owned()));
        assert!(fixed.is_unsafe);
    }

    #[test]
    fn boxed_dyn_error_alias_keeps_generic() {
        let alias_id = Id(1);
        let box_id = Id(2);
        let error_id = Id(3);
        let boxed_dynamic_error = Type::ResolvedPath(rustdoc_types::Path {
            path: "alloc::boxed::Box".to_owned(),
            id: box_id,
            args: Some(Box::new(rustdoc_types::GenericArgs::AngleBracketed {
                args: vec![rustdoc_types::GenericArg::Type(Type::DynTrait(
                    rustdoc_types::DynTrait {
                        traits: vec![rustdoc_types::PolyTrait {
                            trait_: rustdoc_types::Path {
                                path: "core::error::Error".to_owned(),
                                id: error_id,
                                args: None,
                            },
                            generic_params: Vec::new(),
                        }],
                        lifetime: Some("'static".to_owned()),
                    },
                ))],
                constraints: Vec::new(),
            })),
        });
        let alias = Item {
            id: alias_id,
            crate_id: 0,
            name: Some("BoxDynError".to_owned()),
            span: None,
            visibility: rustdoc_types::Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            stability: None,
            const_stability: None,
            inner: ItemEnum::TypeAlias(rustdoc_types::TypeAlias {
                type_: boxed_dynamic_error,
                generics: rustdoc_types::Generics {
                    params: Vec::new(),
                    where_predicates: Vec::new(),
                },
            }),
        };
        let error = Type::ResolvedPath(rustdoc_types::Path {
            path: "sqlx_core::error::BoxDynError".to_owned(),
            id: alias_id,
            args: None,
        });
        let paths = HashMap::from([
            (
                alias_id,
                ItemSummary {
                    crate_id: 0,
                    path: vec![
                        "sqlx_core".to_owned(),
                        "error".to_owned(),
                        "BoxDynError".to_owned(),
                    ],
                    kind: rustdoc_types::ItemKind::TypeAlias,
                },
            ),
            (
                box_id,
                ItemSummary {
                    crate_id: 1,
                    path: vec!["alloc".to_owned(), "boxed".to_owned(), "Box".to_owned()],
                    kind: rustdoc_types::ItemKind::Struct,
                },
            ),
            (
                error_id,
                ItemSummary {
                    crate_id: 2,
                    path: vec!["core".to_owned(), "error".to_owned(), "Error".to_owned()],
                    kind: rustdoc_types::ItemKind::Trait,
                },
            ),
        ]);
        assert_eq!(
            projected_error_identity(
                &error,
                &Type::Primitive("()".to_owned()),
                &HashMap::from([(alias_id, alias)]),
                &paths,
                &BTreeMap::new(),
            ),
            None
        );
    }
}
