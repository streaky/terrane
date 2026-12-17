//! Admits projected Rust function signatures and invocation-scoped results.
use std::sync::Arc;

use terrane_interface_ir::native::requirements::Converter;
use terrane_ir_interop::binders::type_mentions_generic;
use terrane_ir_interop::bounds::{anonymous_argument, receiver_predicates, render_native_bound};
use terrane_ir_interop::errors::{
    OPAQUE_ERROR, Placement, compiler_container, native_error_identity,
};
use terrane_ir_interop::futures::{Awaitable, Boundary, ConcreteFuture, NativeApplication};
use terrane_ir_interop::loans::{Reference, contains_reference, require_projected_result_lender};
use terrane_ir_interop::public_bindings::require_fixed_arity;
use terrane_ir_interop::receiver::split_self;
use terrane_ir_interop::standard::ReturnContainer;
use terrane_ir_interop::views::{LifetimeInput, LifetimeOutput, type_contains_lifetime_argument};

use super::borrowed_graph::{input_loan, shared_text_reference};
use super::callable::render_generic_bound_with_proofs;
use super::expand_output_alias;
use super::future_probes::DocumentProofs;
use super::scoped_await::InherentMethod;
use super::type_rendering::render_path_with_proofs;
use super::types::{
    invocation_scoped_sequence_impl_trait_input, project_type_with_proofs,
    structural_impl_trait_input, type_contains_borrowed_ref_after_aliases,
};
use super::{
    BTreeMap, BTreeSet, ChainRole, Function, GenericBound, GenericMonomorphisations,
    GenericParamDefKind, HashMap, Id, Item, ItemEnum, ItemSummary, ProjectedAwaitCandidate,
    ProjectedConditionalFactory, ProjectedExecutionRequirements, ProjectedFunction,
    ProjectedGenericParameter, ProjectedParameter, ProjectedType, RequirementKnowledge, Type,
    default_generic_instantiation, generic_bounds, generic_monomorphisations,
    instantiated_nominal_name, project_associated_binding, project_borrowed_graph_type,
    project_callable_adapter_bounds, project_invocation_scoped_type, project_struct_fields,
    project_type, projectable_interface_bound, receiver_kind, render_generic_bounds,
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

#[cfg(test)]
pub(super) fn project_function(
    function: &Function,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    public_paths: &BTreeMap<Id, String>,
    method_name: Option<&str>,
    allow_lifetime_output: bool,
) -> Result<ProjectedFunction, String> {
    project_function_with_generics(
        function,
        index,
        paths,
        public_paths,
        method_name,
        (&BTreeMap::new(), None),
        allow_lifetime_output,
        None,
    )
}

fn require_mutable_interface(
    function: &Function,
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<(), String> {
    let mut decline = None;
    for parameter in &function.generics.params {
        if type_mentions_generic(ty, &parameter.name) {
            let bounds = generic_bounds(parameter, function);
            match projectable_interface_bound(&bounds, index, paths, future_proofs) {
                Ok(_) => return Ok(()),
                Err(reason) => decline = Some(reason),
            }
        }
    }
    Err(decline.unwrap_or_else(|| "mutable generic input requires an interface bound".to_owned()))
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

pub(super) fn project_free_function(
    function: &Function,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    public_paths: &BTreeMap<Id, String>,
    rust_path: &[String],
    name: &str,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<ProjectedFunction, String> {
    project_signature(
        function,
        index,
        paths,
        public_paths,
        Some(name),
        (&BTreeMap::new(), None),
        true,
        future_proofs,
        Some(rust_path),
        None,
    )
}

#[expect(clippy::too_many_arguments, reason = "signature projection context")]
pub(super) fn project_function_with_generics(
    function: &Function,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    public_paths: &BTreeMap<Id, String>,
    method_name: Option<&str>,
    generics: FunctionGenerics<'_>,
    allow_lifetime_output: bool,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<ProjectedFunction, String> {
    project_signature(
        function,
        index,
        paths,
        public_paths,
        method_name,
        generics,
        allow_lifetime_output,
        future_proofs,
        None,
        None,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "method signature projection context"
)]
pub(super) fn project_inherent_method(
    function: &Function,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    public_paths: &BTreeMap<Id, String>,
    generics: FunctionGenerics<'_>,
    allow_lifetime_output: bool,
    future_proofs: Option<&DocumentProofs<'_>>,
    method: InherentMethod<'_>,
) -> Result<ProjectedFunction, String> {
    project_signature(
        function,
        index,
        paths,
        public_paths,
        Some(method.name),
        generics,
        allow_lifetime_output,
        future_proofs,
        None,
        Some(method),
    )
}
#[expect(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    reason = "function projection keeps generic selection and exact parameter contracts together"
)]
fn project_signature<'a>(
    function: &'a Function,
    index: &'a HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    public_paths: &BTreeMap<Id, String>,
    method_name: Option<&str>,
    (supplied_generics, enclosing_generics): FunctionGenerics<'a>,
    allow_lifetime_output: bool,
    future_proofs: Option<&DocumentProofs<'_>>,
    free_rust_path: Option<&[String]>,
    inherent_method: Option<InherentMethod<'_>>,
) -> Result<ProjectedFunction, String> {
    require_fixed_arity(&function.sig)?;
    let (self_type, inputs) = split_self(&function.sig.inputs);
    let inherent_method = inherent_method.filter(|_| {
        Converter::new(paths)
            .borrowed_future_return(function)
            .is_ok()
    });
    let free_factory_path = free_rust_path.filter(|_| {
        self_type.is_none()
            && terrane_ir_interop::binders::type_parameters(&function.generics)
                .any(|parameter| !parameter.is_synthetic)
    });
    let classify = |documented: &mut Vec<ConcreteFuture<'a>>| {
        Boundary::classify_with(
            function,
            index,
            paths,
            enclosing_generics,
            |path, expected| {
                let application = if inherent_method.is_some() {
                    // A closed-owner probe cannot prove a receiver-local loan.
                    // Keep this candidate unproven until the exact native call.
                    NativeApplication::Unknown
                } else {
                    future_proofs.map_or(NativeApplication::Unknown, |proofs| {
                        proofs.prove(path, expected)
                    })
                };
                if matches!(application, NativeApplication::Unknown)
                    && (free_factory_path.is_some() || inherent_method.is_some())
                    && let Some(future) = expected
                {
                    documented.push(future.clone());
                }
                application
            },
        )
    };
    let mut documented = Vec::new();
    let boundary = (free_factory_path.is_some() || inherent_method.is_some())
        .then(|| classify(&mut documented));
    let scoped = if let Some(method) = inherent_method
        && matches!(
            boundary
                .as_ref()
                .and_then(|boundary| boundary.awaitable.as_ref()),
            Some(Awaitable::Unproven(_))
        )
        && let [future] = documented.as_slice()
    {
        method
            .evidence(function, future, index, paths, future_proofs)
            .map(|evidence| (Arc::new(evidence), future.clone()))
    } else {
        None
    };
    let conditional_factory = match boundary
        .as_ref()
        .and_then(|boundary| boundary.awaitable.as_ref())
    {
        Some(Awaitable::Unproven(path)) if free_factory_path.is_some() => free_factory_path
            .and_then(|rust_path| {
                conditional_factory(
                    function,
                    rust_path,
                    &documented,
                    index,
                    paths,
                    future_proofs,
                )
            })
            .map(Some)
            .ok_or_else(|| {
                format!(
                    "cannot prove Rust future implementation applies to return type `{}`",
                    resolved_path_name(path, paths)
                )
            })?,
        _ => None,
    };
    let conditional = conditional_factory.is_some();
    let checked_open = conditional || scoped.is_some();
    let open_chain = open_chain_generics(function, index);
    let GenericMonomorphisations {
        types: generic_types,
        destination_result,
        adapter_result_bounds,
    } = if checked_open {
        // The checked call proves the typed predicates for these native arguments.
        // Source-interface bounds cannot represent the binder/equality relationship.
        let mut types = supplied_generics.clone();
        types.extend(open_native_generics(function));
        GenericMonomorphisations {
            types,
            destination_result: None,
            adapter_result_bounds: BTreeMap::new(),
        }
    } else if let Some(types) = open_chain.clone() {
        GenericMonomorphisations {
            types,
            destination_result: None,
            adapter_result_bounds: BTreeMap::new(),
        }
    } else {
        generic_monomorphisations(function, index, paths, supplied_generics, future_proofs)
            .map_err(|reason| format!("generic selection: {reason}"))?
    };
    require_projected_result_lender(&function.sig)?;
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
        let mutable_borrow = reference.is_some_and(|reference| reference.loan.mutable);
        let (borrow_lifetime, static_str_reference) =
            input_loan(ty, reference, index, paths, &generic_types, name)?;
        if scoped.is_some()
            && (borrow_lifetime.is_some()
                || type_contains_borrowed_ref_after_aliases(ty, index, paths, &generic_types)?)
        {
            return Err("receiver-scoped native future has a non-receiver loan".to_owned());
        }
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
        let (projected_type, impl_trait_parameter, inline_adapter_bounds) = if let Some(bounds) =
            anonymous_argument(ty)
        {
            let generic = format!("TerraneImpl{parameter_index}");
            if let Some((callback, result_bounds, _)) = project_callable_adapter_bounds(
                &generic,
                bounds,
                index,
                paths,
                &generic_types,
                false,
                future_proofs,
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
            } else {
                (ProjectedType::Generic(generic.clone()), Some(generic), None)
            }
        } else if let Some(Type::Slice(element)) = reference.map(|reference| reference.target) {
            let item =
                project_type_with_proofs(element, index, paths, &generic_types, future_proofs)
                    .map_err(|reason| format!("parameter `{name}` slice element: {reason}"))?;
            let ty = if mutable_borrow && super::types::is_byte_vector_item(&item) {
                ProjectedType::Bytes
            } else {
                ProjectedType::vector(item)
            };
            (ty, None, None)
        } else if view_input == LifetimeInput::ScopedResult {
            (
                project_invocation_scoped_type(ty, index, paths, &generic_types, future_proofs)?,
                None,
                None,
            )
        } else {
            (
                project_type_with_proofs(ty, index, paths, &generic_types, future_proofs)
                    .map_err(|reason| format!("parameter `{name}`: {reason}"))?,
                None,
                None,
            )
        };
        if let Some(reference) = reference
            && matches!(
                projected_type,
                ProjectedType::Sequence { .. } | ProjectedType::Bytes
            )
            && type_contains_borrowed_ref_after_aliases(
                reference.target,
                index,
                paths,
                &generic_types,
            )?
        {
            return Err(format!(
                "parameter `{name}`: a native sequence cannot borrow its elements through a Terrane list"
            ));
        }
        let borrowed = reference.is_some() || static_str_reference;
        if mutable_borrow
            && !matches!(
                projected_type,
                ProjectedType::Foreign { .. } | ProjectedType::Bytes
            )
            && (projected_type.compatible_vector_item().is_none()
                || projected_type.contains_open_generic())
        {
            if matches!(projected_type, ProjectedType::Sequence { .. }) {
                return Err(format!(
                    "parameter `{name}`: mutable native sequences require the same element storage as a Terrane list"
                ));
            }
            if !matches!(projected_type, ProjectedType::Generic(_)) {
                return Err(
                    "mutable borrowed primitive parameters are not representable".to_owned(),
                );
            }
            // Unlike the optional adapter for an owned native input, this
            // crossing requires an interface. Report why it was declined.
            require_mutable_interface(function, ty, index, paths, future_proofs)
                .map_err(|reason| format!("parameter `{name}`: {reason}"))?;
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
        let rendered_generic_bounds = if checked_open {
            Vec::new()
        } else if let Some((_, bounds)) = &callable_adapter {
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
                                render_generic_bound_with_proofs(
                                    bound,
                                    &function.generics.params,
                                    index,
                                    paths,
                                    &generic_types,
                                    future_proofs,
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
                render_generic_bounds(
                    parameter,
                    function,
                    index,
                    paths,
                    &generic_types,
                    future_proofs,
                )?
            }
        } else {
            Vec::new()
        };
        let generic_interface_bounds = generic_parameter
            .as_ref()
            .filter(|_| !checked_open)
            .and_then(|name| {
                if name.starts_with("TerraneImpl") {
                    anonymous_argument(ty).map(<[_]>::to_vec)
                } else {
                    function
                        .generics
                        .params
                        .iter()
                        .find(|parameter| parameter.name == *name)
                        .map(|parameter| generic_bounds(parameter, function))
                }
            });
        let generic_principal = generic_interface_bounds.as_deref().and_then(|bounds| {
            projectable_interface_bound(bounds, index, paths, future_proofs).ok()
        });
        let associated_type = if let ProjectedType::OwnedInterface {
            associated_type, ..
        } = &projected_type
        {
            associated_type.clone()
        } else {
            generic_principal
                .map(|trait_| {
                    project_associated_binding(trait_, index, paths, &generic_types, future_proofs)
                })
                .transpose()?
                .flatten()
        };
        let generic_interface = generic_principal
            .and_then(|trait_| paths.get(&trait_.id))
            .map(|summary| summary.path.join("::"));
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
    let boundary = boundary.unwrap_or_else(|| classify(&mut documented));
    let (scoped_await, documented_completion) = match scoped {
        Some((evidence, future)) => (
            Some(evidence),
            Some(Boundary {
                declared_async: false,
                awaitable: Some(Awaitable::Concrete(future)),
            }),
        ),
        None => (None, None),
    };
    let completion = documented_completion.as_ref().unwrap_or(&boundary);
    let (effective_output, output_generic_types) = match &completion.awaitable {
        Some(Awaitable::Boxed(output)) => (output.cloned(), generic_types.clone()),
        Some(Awaitable::Opaque(output)) => (Some((*output).clone()), generic_types.clone()),
        Some(Awaitable::Concrete(future)) => {
            let generics = concrete_future_generics(future, index, paths, &generic_types)
                .ok_or_else(|| "cannot project Rust future Output type arguments".to_owned())?;
            (Some(future.output.clone()), generics)
        }
        Some(Awaitable::Unproven(path)) if !conditional => {
            return Err(format!(
                "cannot prove Rust future implementation applies to return type `{}`",
                resolved_path_name(path, paths)
            ));
        }
        None | Some(Awaitable::Unproven(_)) => (function.sig.output.clone(), generic_types.clone()),
    };
    let (result, error, error_optional_depth) = OutputProjection {
        function,
        index,
        paths,
        allow_lifetime_output: allow_lifetime_output && scoped_await.is_none(),
        future_proofs,
        open_chain: open_chain.is_some(),
    }
    .project(completion, effective_output, output_generic_types)?;
    if conditional && !matches!(result, ProjectedType::Foreign { .. }) {
        return Err("conditional native factory must return an owned nominal value".to_owned());
    }
    if scoped_await.is_some()
        && function.generics.params.iter().any(|parameter| {
            result.contains_generic(&parameter.name)
                && !parameters
                    .iter()
                    .any(|input| input.ty.contains_generic(&parameter.name))
        })
    {
        return Err("native method completion uses an unselected generic parameter".to_owned());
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
        .filter(|parameter| {
            scoped_await.is_none()
                || parameters
                    .iter()
                    .any(|input| input.ty.contains_generic(&parameter.name))
        })
        .map(|parameter| {
            Ok(ProjectedGenericParameter {
                name: parameter.name.clone(),
                input_selected: parameters
                    .iter()
                    .any(|input| input.ty.contains_generic(&parameter.name)),
                rust_bounds: if checked_open {
                    Vec::new()
                } else {
                    render_generic_bounds(
                        parameter,
                        function,
                        index,
                        paths,
                        &generic_types,
                        future_proofs,
                    )?
                },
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
    if receiver.is_some() && scoped_await.is_none() {
        for (local, bound) in receiver_predicates(&function.generics) {
            let bound = render_native_bound(bound, &function.generics.params, local, |trait_| {
                render_path_with_proofs(trait_, index, paths, &generic_types, future_proofs)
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
        checked_native: false,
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
        is_async: completion.awaits_completion(),
        is_unsafe: function.header.is_unsafe,
        into_future: matches!(boundary.awaitable, Some(Awaitable::Concrete(_))),
        conditional_factory,
        scoped_await,
        execution_requirements: completion.awaits_completion().then_some(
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

fn open_native_generics(function: &Function) -> BTreeMap<String, ProjectedType> {
    terrane_ir_interop::binders::type_parameters(&function.generics)
        .map(|parameter| {
            (
                parameter.name.to_owned(),
                ProjectedType::Generic(parameter.name.to_owned()),
            )
        })
        .collect()
}

fn conditional_factory(
    function: &Function,
    rust_path: &[String],
    documented: &[ConcreteFuture<'_>],
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Option<Arc<ProjectedConditionalFactory>> {
    if documented.is_empty() {
        return None;
    }
    let public_path = |path: &rustdoc_types::Path| {
        let name = future_proofs?.name(path)?;
        Some(
            name.trim_start_matches("::")
                .split("::")
                .map(str::to_owned)
                .collect(),
        )
    };
    let converter = Converter::with_public_paths(paths, &public_path);
    let construction = converter.callable(rust_path, function).ok()?;
    let native_generics = open_native_generics(function);
    let output = OutputProjection {
        function,
        index,
        paths,
        allow_lifetime_output: false,
        future_proofs,
        open_chain: false,
    };
    let mut awaitability = Vec::new();
    for future in documented {
        let Ok(candidate) = converter.await_candidate(future.implementation(), future.output)
        else {
            continue;
        };
        let Ok(exact_output) = converter.type_with_parameters(future.output, |name| {
            future
                .type_bindings()
                .find_map(|(parameter, argument)| (parameter == name).then_some(argument))
        }) else {
            continue;
        };
        let Some(generics) = concrete_future_generics(future, index, paths, &native_generics)
        else {
            continue;
        };
        let completion = Boundary {
            declared_async: false,
            awaitable: Some(Awaitable::Concrete(future.clone())),
        };
        if let Ok((result, error, error_optional_depth)) =
            output.project(&completion, Some(future.output.clone()), generics)
        {
            let projected = ProjectedAwaitCandidate {
                candidate,
                exact_output,
                result,
                error: error.as_deref().map(super::canonicalize_rust_path),
                error_optional_depth,
            };
            if !awaitability.contains(&projected) {
                awaitability.push(projected);
            }
        }
    }
    Some(Arc::new(ProjectedConditionalFactory {
        construction,
        awaitability,
    }))
}

#[derive(Clone, Copy)]
struct OutputProjection<'a, 'doc> {
    function: &'a Function,
    index: &'a HashMap<Id, Item>,
    paths: &'a HashMap<Id, ItemSummary>,
    allow_lifetime_output: bool,
    future_proofs: Option<&'a DocumentProofs<'doc>>,
    open_chain: bool,
}

impl OutputProjection<'_, '_> {
    #[expect(
        clippy::too_many_lines,
        reason = "native return container and ownership validation"
    )]
    fn project(
        self,
        boundary: &Boundary<'_>,
        effective_output: Option<Type>,
        output_generic_types: BTreeMap<String, ProjectedType>,
    ) -> Result<(ProjectedType, Option<String>, usize), String> {
        let Self {
            function,
            index,
            paths,
            allow_lifetime_output,
            future_proofs,
            open_chain,
        } = self;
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
            Some(output) => type_contains_borrowed_ref_after_aliases(
                output,
                index,
                paths,
                &output_generic_types,
            )?,
            None => false,
        };
        boundary.validate_completion(output_contains_borrowed_ref)?;
        if function
            .sig
            .inputs
            .iter()
            .any(|(_, ty)| input_has_owned_borrowed_view(ty, index, paths).unwrap_or(false))
            && effective_output.as_ref().is_some_and(|ty| {
                type_contains_lifetime_argument(ty) || output_contains_borrowed_ref
            })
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
                project_invocation_scoped_type(ty, index, paths, generics, future_proofs)
            } else {
                let projected =
                    project_type_with_proofs(ty, index, paths, generics, future_proofs)?;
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
                    return Err(
                        "borrowed result values cannot cross a projected boundary".to_owned()
                    );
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
                if let Some((ReturnContainer::Result, arguments)) = compiler_container(value, paths)
                {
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
            return Err(
                "producer-selected opaque result requires a named foreign owner".to_owned(),
            );
        }
        if !open_chain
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
        Ok((result, error, error_optional_depth))
    }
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
    fn callback_loan_excludes_retention() {
        let paths = HashMap::from([(
            Id(1),
            ItemSummary {
                crate_id: 1,
                path: "core::ops::function::Fn"
                    .split("::")
                    .map(str::to_owned)
                    .collect(),
                kind: rustdoc_types::ItemKind::Trait,
            },
        )]);
        let call = GenericBound::TraitBound {
            trait_: rustdoc_types::Path {
                id: Id(1),
                path: "Fn".into(),
                args: Some(Box::new(rustdoc_types::GenericArgs::Parenthesized {
                    inputs: vec![],
                    output: None,
                })),
            },
            generic_params: vec![],
            modifier: rustdoc_types::TraitBoundModifier::None,
        };
        let callback = Type::Generic("F".into());
        let mut function = output_function(Type::Tuple(vec![]));
        function
            .sig
            .inputs
            .push(("callback".into(), callback.clone()));
        let permits_loan = |function: &Function, bounds: &[GenericBound]| {
            let selected = super::super::callable::project_callback_bounds(
                "F",
                bounds,
                Some(function),
                &HashMap::new(),
                &paths,
                &BTreeMap::new(),
                false,
                None,
            )
            .unwrap();
            let Some(ProjectedType::Callback {
                invocation_local, ..
            }) = selected
            else {
                panic!("the shared Fn must remain callable with an owned environment");
            };
            invocation_local
        };
        let direct = std::slice::from_ref(&call);
        assert!(permits_loan(&function, direct));
        assert!(!permits_loan(
            &function,
            &[call.clone(), GenericBound::Outlives("'store".into())],
        ));
        function.sig.output = Some(callback.clone());
        assert!(!permits_loan(&function, direct));
        function.sig.output = Some(Type::ImplTrait(vec![call.clone()]));
        assert!(!permits_loan(&function, direct));
        function.sig.output = None;
        function.sig.inputs.push((
            "slot".into(),
            Type::BorrowedRef {
                lifetime: None,
                is_mutable: true,
                type_: Box::new(callback),
            },
        ));
        assert!(!permits_loan(&function, direct));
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

    fn unproven_future_fixture() -> (Function, HashMap<Id, Item>, HashMap<Id, ItemSummary>) {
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
        (function, index, paths)
    }

    #[test]
    fn unproven_future_reports_gap() {
        let (function, index, paths) = unproven_future_fixture();
        assert_eq!(
            project_function(&function, &index, &paths, &BTreeMap::new(), None, false).unwrap_err(),
            "cannot prove Rust future implementation applies to return type `fixture::Value`"
        );
    }

    fn conditional_factory_fixture() -> (Function, HashMap<Id, Item>, HashMap<Id, ItemSummary>) {
        use rustdoc_types::{
            GenericParamDef, GenericParamDefKind, TraitBoundModifier, WherePredicate,
        };

        let (mut function, mut index, mut paths) = unproven_future_fixture();
        let parameter = Type::Generic("Input".into());
        function
            .sig
            .inputs
            .push(("input".into(), parameter.clone()));
        function.sig.output = Some(container("fixture::Value", 1, vec![parameter.clone()]));
        function.generics.params.push(GenericParamDef {
            name: "Input".into(),
            kind: GenericParamDefKind::Type {
                bounds: vec![],
                default: None,
                is_synthetic: false,
            },
        });
        let mut other_trait = paths[&Id(5)].clone();
        "Construct".clone_into(&mut other_trait.path[1]);
        paths.insert(Id(6), other_trait);
        function
            .generics
            .where_predicates
            .push(WherePredicate::BoundPredicate {
                type_: parameter,
                bounds: vec![GenericBound::TraitBound {
                    trait_: rustdoc_types::Path {
                        id: Id(6),
                        path: "Construct".into(),
                        args: Some(Box::new(rustdoc_types::GenericArgs::AngleBracketed {
                            args: vec![GenericArg::Lifetime("'borrow".into())],
                            constraints: vec![],
                        })),
                    },
                    generic_params: vec![GenericParamDef {
                        name: "'borrow".into(),
                        kind: GenericParamDefKind::Lifetime { outlives: vec![] },
                    }],
                    modifier: TraitBoundModifier::None,
                }],
                generic_params: vec![],
            });
        let ItemEnum::AssocType { type_, .. } = &mut index.get_mut(&Id(3)).unwrap().inner else {
            unreachable!();
        };
        *type_ = Some(Type::Generic("T".into()));
        (function, index, paths)
    }

    #[test]
    fn conditional_factory_preserves_owner() {
        use terrane_interface_ir::native::requirements::{Bound, Execution, NativeType, Predicate};

        let (function, mut index, paths) = conditional_factory_fixture();
        let rust_path = ["fixture".into(), "prepare".into()];
        let project = |index: &HashMap<Id, Item>| {
            project_free_function(
                &function,
                index,
                &paths,
                &BTreeMap::new(),
                &rust_path,
                "prepare",
                None,
            )
        };
        let projected = project(&index).unwrap();
        let ProjectedType::Foreign { arguments, .. } = &projected.result else {
            panic!("construction must return the owned native carrier");
        };
        assert_eq!(arguments, &[ProjectedType::Generic("Input".into())]);
        assert_eq!(
            projected.native_execution(),
            super::super::native_binding::NativeExecution::Immediate
        );
        assert!(projected.error.is_none());
        let factory = projected.conditional_factory.unwrap();
        assert_eq!(factory.construction.execution, Execution::Sync);
        let [Predicate::Bound { bounds, .. }] = factory.construction.generics.predicates.as_slice()
        else {
            panic!("construction must retain its independent quantified obligation");
        };
        assert!(
            matches!(bounds.as_slice(), [Bound::Trait { for_lifetimes, trait_, .. }]
            if for_lifetimes[0].name == "'borrow" && trait_.path[1] == "Construct")
        );
        let [candidate] = factory.awaitability.as_slice() else {
            panic!("expected the documented conditional IntoFuture implementation");
        };
        assert_eq!(candidate.result, ProjectedType::Generic("Input".into()));
        assert_eq!(
            candidate.candidate.output,
            NativeType::Parameter { name: "T".into() }
        );
        assert_eq!(
            candidate.exact_output,
            NativeType::Parameter {
                name: "Input".into()
            }
        );
        assert_ne!(candidate.candidate.generics, factory.construction.generics);

        let ItemEnum::AssocType { type_, .. } = &mut index.get_mut(&Id(3)).unwrap().inner else {
            unreachable!();
        };
        *type_ = Some(Type::BorrowedRef {
            lifetime: Some("'static".into()),
            is_mutable: false,
            type_: Box::new(Type::Primitive("str".into())),
        });
        let construction_only = project(&index).unwrap();
        assert_eq!(construction_only.result, projected.result);
        assert!(matches!(
            construction_only.conditional_factory.as_deref(),
            Some(factory) if factory.awaitability.is_empty()
        ));
    }

    #[test]
    fn bound_free_factory_keeps_owner() {
        use terrane_interface_ir::native::requirements::{Bound, GenericParameter};

        let (mut function, index, paths) = conditional_factory_fixture();
        function.generics.where_predicates.clear();
        let projected = project_free_function(
            &function,
            &index,
            &paths,
            &BTreeMap::new(),
            &["fixture".into(), "start".into()],
            "start",
            None,
        )
        .unwrap();
        assert!(matches!(
            &projected.result,
            ProjectedType::Foreign { arguments, .. }
                if matches!(arguments.as_slice(), [ProjectedType::Generic(name)] if name == "Input")
        ));
        assert_eq!(
            projected.native_execution(),
            super::super::native_binding::NativeExecution::Immediate
        );
        let factory = projected.conditional_factory.unwrap();
        assert_eq!(factory.construction.generics.predicates, []);
        let [await_] = factory.awaitability.as_slice() else {
            panic!("construction must retain the distinct conditional IntoFuture candidate");
        };
        assert!(matches!(&await_.result, ProjectedType::Generic(name) if name == "Input"));
        assert!(matches!(
            await_.candidate.generics.parameters.as_slice(),
            [GenericParameter::Type { bounds, .. }]
                if matches!(bounds.as_slice(), [Bound::Trait { trait_, .. }]
                    if trait_.path == ["dependency", "Condition"])
        ));
    }

    fn scoped_method_fixture() -> (
        Function,
        HashMap<Id, Item>,
        HashMap<Id, ItemSummary>,
        rustdoc_types::Impl,
    ) {
        use rustdoc_types::{GenericParamDef, ItemKind, Struct, StructKind, TypeAlias};

        let (mut function, mut index, mut paths) = conditional_factory_fixture();
        let input = function.generics.params[0].clone();
        function.generics.params.push(GenericParamDef {
            name: "BoundSelected".into(),
            ..input
        });
        function.sig.inputs.insert(
            0,
            (
                "self".into(),
                Type::BorrowedRef {
                    lifetime: None,
                    is_mutable: false,
                    type_: Box::new(Type::Generic("Self".into())),
                },
            ),
        );
        let add_receiver_region = |ty: &mut Type| {
            let Type::ResolvedPath(path) = ty else {
                unreachable!()
            };
            let Some(rustdoc_types::GenericArgs::AngleBracketed { args, .. }) =
                path.args.as_deref_mut()
            else {
                unreachable!()
            };
            args.insert(0, GenericArg::Lifetime("'_".into()));
        };
        add_receiver_region(function.sig.output.as_mut().unwrap());
        let ItemEnum::Impl(future) = &mut index.get_mut(&Id(2)).unwrap().inner else {
            unreachable!();
        };
        future.trait_.as_mut().unwrap().path = "Future".into();
        add_receiver_region(&mut future.for_);
        let mut inherent = future.clone();
        inherent.trait_ = None;
        inherent.generics.params.clear();
        inherent.for_ = container("fixture::Lender", 7, vec![]);
        paths.get_mut(&Id(4)).unwrap().path = ["core", "future", "future", "Future"]
            .map(str::to_owned)
            .to_vec();
        let summary = |kind, path: &str| ItemSummary {
            kind,
            crate_id: 0,
            path: path.split("::").map(str::to_owned).collect(),
        };
        paths.insert(Id(7), summary(ItemKind::Struct, "fixture::Lender"));
        paths.insert(Id(8), summary(ItemKind::Enum, "core::result::Result"));
        paths.insert(
            Id(9),
            summary(ItemKind::TypeAlias, "fixture::hidden::Error"),
        );
        paths.insert(Id(10), summary(ItemKind::Struct, "std::io::error::Error"));
        let mut empty = function.generics.clone();
        empty.params.clear();
        empty.where_predicates.clear();
        index.extend([
            item(
                7,
                Some("Lender"),
                ItemEnum::Struct(Struct {
                    kind: StructKind::Unit,
                    generics: empty.clone(),
                    impls: vec![],
                }),
            ),
            item(
                9,
                Some("Error"),
                ItemEnum::TypeAlias(TypeAlias {
                    type_: container("std::io::error::Error", 10, vec![]),
                    generics: empty,
                }),
            ),
        ]);
        let ItemEnum::AssocType { type_, .. } = &mut index.get_mut(&Id(3)).unwrap().inner else {
            unreachable!();
        };
        *type_ = Some(container(
            "Result",
            8,
            vec![Type::Generic("T".into()), container("Error", 9, vec![])],
        ));
        (function, index, paths, inherent)
    }

    #[test]
    fn scoped_method_keeps_lender() {
        use terrane_interface_ir::native::requirements::{NativeType, TypeArgument, TypeArguments};

        let (mut function, index, paths, inherent) = scoped_method_fixture();
        let project = |function: &Function| {
            project_inherent_method(
                function,
                &index,
                &paths,
                &BTreeMap::new(),
                (&BTreeMap::new(), Some(&inherent.generics)),
                false,
                None,
                InherentMethod {
                    owner_path: "fixture::Lender",
                    name: "process",
                    implementation: &inherent,
                },
            )
        };
        let projected = project(&function).unwrap();
        assert!(
            projected.is_async && !projected.into_future && projected.conditional_factory.is_none()
        );
        assert_eq!(projected.receiver, Some(super::super::Receiver::Borrow));
        assert_eq!(projected.result, ProjectedType::Generic("Input".into()));
        assert!(projected.error.is_some());
        assert!(projected.destination_result.is_none());
        let [input] = projected.generic_parameters.as_slice() else {
            panic!("only operand-selected binders belong to the source contract");
        };
        assert_eq!(input.name, "Input");
        let scoped = projected.scoped_await.unwrap();
        assert_eq!(scoped.method.method.path.last().unwrap(), "process");
        let NativeType::Path { path } = &scoped.exact_output else {
            panic!("proof must keep the complete native Result");
        };
        assert_eq!(path.path, ["core", "result", "Result"]);
        let Some(TypeArguments::AngleBracketed { arguments, .. }) = &path.arguments else {
            panic!("proof must retain exact completion arguments");
        };
        assert!(matches!(arguments.as_slice(), [
            TypeArgument::Type { type_: NativeType::Parameter { name } },
            TypeArgument::Type { type_: NativeType::Path { path } },
        ] if name == "Input" && path.path == ["std", "io", "error", "Error"]));

        function.sig.inputs.remove(0);
        assert!(project(&function).is_err());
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
