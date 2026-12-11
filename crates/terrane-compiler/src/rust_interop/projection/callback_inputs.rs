//! One native-input plan for source callback signatures, checking and lowering.
use rustdoc_types::{ItemEnum, Trait, Type};
use terrane_ir_interop::futures::{Awaitable, Boundary, NativeApplication};

use super::future_probes::DocumentProofs;
use super::{HashMap, Id, Item, ItemSummary, ProjectedInterface, ProjectedType, Receiver};

/// Mutable loans use the native scalar width, never an adaptive snapshot.
/// Alias substitution can close a generic payload, so normalization also runs
/// when the provider's callback plan is installed in a consumer signature.
pub(super) fn normalize(callback: &mut ProjectedType) {
    let ProjectedType::Callback {
        parameters,
        parameter_rust_types,
        parameter_borrows,
        ..
    } = callback
    else {
        return;
    };
    for (index, (parameter, native)) in parameters.iter_mut().zip(parameter_rust_types).enumerate()
    {
        if parameter_borrows.get(index) == Some(&true)
            && matches!(syn::parse_str::<syn::Type>(native), Ok(syn::Type::Reference(reference)) if reference.mutability.is_some())
        {
            match parameter {
                ProjectedType::Int => *parameter = ProjectedType::FixedInt("i64".to_owned()),
                ProjectedType::RustInt(name)
                    if crate::ScalarType::ALL
                        .iter()
                        .any(|scalar| scalar.rust_type() == Some(name.as_str())) =>
                {
                    *parameter = ProjectedType::FixedInt(std::mem::take(name));
                }
                _ => {}
            }
        }
    }
}

pub(super) fn validate_native_inputs(parameters: &[ProjectedType]) -> Result<(), String> {
    if parameters
        .iter()
        .any(super::functions::contains_owned_callback)
    {
        return Err("native callback inputs cannot contain owning callback carriers".to_owned());
    }
    Ok(())
}

pub(super) fn require_direct_interface_input(input: &ProjectedType) -> Result<(), String> {
    fn contains_owned_interface(ty: &ProjectedType) -> bool {
        match ty {
            ProjectedType::OwnedInterface { .. } => true,
            ProjectedType::Sequence { item, .. }
            | ProjectedType::Set { item, .. }
            | ProjectedType::Optional(item)
            | ProjectedType::AsyncIterationStep(item)
            | ProjectedType::Reference { inner: item, .. }
            | ProjectedType::InvocationScoped { owned: item, .. } => contains_owned_interface(item),
            ProjectedType::Mapping { key, value, .. } => {
                contains_owned_interface(key) || contains_owned_interface(value)
            }
            ProjectedType::Tuple(items)
            | ProjectedType::Foreign {
                arguments: items, ..
            } => items.iter().any(contains_owned_interface),
            _ => false,
        }
    }

    if !matches!(input, ProjectedType::OwnedInterface { .. }) && contains_owned_interface(input) {
        return Err("native callback interface inputs must be direct owned values".to_owned());
    }
    Ok(())
}

fn bridgeable_result(ty: &ProjectedType) -> bool {
    match ty {
        ProjectedType::Int | ProjectedType::RustInt(_) | ProjectedType::Char => true,
        ProjectedType::Optional(item)
        | ProjectedType::Sequence { item, .. }
        | ProjectedType::Set { item, .. } => bridgeable_result(item),
        ProjectedType::Mapping { key, value, .. } => {
            bridgeable_result(key) && bridgeable_result(value)
        }
        ProjectedType::Tuple(items) => items.iter().all(bridgeable_result),
        ProjectedType::InvocationScoped { .. } => false,
        _ => {
            ty.has_identity_representation()
                && !ty.contains_borrowed_result()
                && !ty.contains_open_generic()
        }
    }
}

pub(super) fn require_bridgeable_interface(
    interface: &ProjectedInterface,
    declaration: &Trait,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<(), String> {
    if !interface.send
        || interface.requires_drop
        || interface.is_unsafe
        || interface.associated_type.is_some()
        || !interface.supertraits.is_empty()
    {
        return Err("native callback interface inputs require a safe `Send` interface without associated types, resource ownership, or inherited methods".to_owned());
    }
    for method in &interface.methods {
        let function = &method.function;
        if function.receiver != Some(Receiver::Borrow)
            || !function.parameters.is_empty()
            || function.is_unsafe
            || function.error.is_some()
            || !bridgeable_result(&function.result)
        {
            return Err(format!(
                "native callback interface method `{}` requires a safe shared receiver, no arguments, and an owned infallible result",
                function.name
            ));
        }
        if function.is_async
            && !has_owned_send_future(&function.name, declaration, index, paths, future_proofs)
        {
            return Err(format!(
                "native callback interface method `{}` requires a provably owned `Send` future",
                function.name
            ));
        }
    }
    Ok(())
}

fn has_owned_send_future(
    name: &str,
    declaration: &Trait,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> bool {
    let Some(function) = declaration.items.iter().find_map(|id| {
        let item = index.get(id)?;
        match &item.inner {
            ItemEnum::Function(function) if item.name.as_deref() == Some(name) => Some(function),
            _ => None,
        }
    }) else {
        return false;
    };
    // Reuse the existing method projection evidence. Awaitability alone does not
    // prove that a converted future can leave the native receiver's lock scope.
    let boundary = Boundary::classify_with(
        function,
        index,
        paths,
        Some(&declaration.generics),
        |path, expected| {
            future_proofs.map_or(NativeApplication::Unknown, |proofs| {
                proofs.prove(path, expected)
            })
        },
    );
    let Some(Awaitable::Concrete(future)) = boundary.awaitable else {
        return false;
    };
    let Some(Type::ResolvedPath(ready)) = future.converted_future(index) else {
        return false;
    };
    let Some(summary) = paths.get(&ready.id) else {
        return false;
    };
    let summary_path = || summary.path.iter().map(String::as_str);
    if summary.kind != rustdoc_types::ItemKind::Struct
        || !(summary_path().eq(["core", "future", "ready", "Ready"])
            || summary_path().eq(["core", "future", "Ready"]))
    {
        return false;
    }
    let Some(argument) = terrane_ir_interop::binders::path_type_arguments(ready).next() else {
        return false;
    };
    let scalar_or_unit = |ty: &Type| {
        matches!(ty, Type::Primitive(_)) || matches!(ty, Type::Tuple(items) if items.is_empty())
    };
    match argument {
        Type::Generic(name) => future
            .type_bindings()
            .any(|(parameter, ty)| name == parameter && scalar_or_unit(ty)),
        ty => scalar_or_unit(ty),
    }
}
