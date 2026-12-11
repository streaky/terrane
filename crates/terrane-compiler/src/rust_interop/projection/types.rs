//! Projects Rust types and borrowed/invocation-scoped type shapes.
use terrane_ir_interop::associated;
use terrane_ir_interop::binders::{extend_application_defaults, path_type_arguments};
use terrane_ir_interop::bounds::{self, trait_bound};
use terrane_ir_interop::callback::OwningCarrier as NativeCarrier;
use terrane_ir_interop::collections::{Collection, Payload, require_homogeneous_tuple};
use terrane_ir_interop::loans::{Reference, ReferenceTarget, try_contains_reference};
use terrane_ir_interop::scalar::Primitive;
use terrane_ir_interop::standard::{ReturnContainer, StandardOwner, TypeArguments};
use terrane_ir_interop::variants::{
    borrowed_selector_names, borrowed_slice_variants, slice_selector_element,
};
use terrane_ir_interop::views::type_contains_lifetime_argument;

use super::future_probes::DocumentProofs;
use super::interfaces::project_interface_with_future_proofs;
use super::type_rendering::{
    canonicalize_rust_path, render_path_with_proofs, render_type_with_proofs,
};

use super::{
    BTreeMap, BTreeSet, GenericBound, GenericParamDefKind, HashMap, Id, Item, ItemEnum,
    ItemSummary, OwningCarrier, ProjectedAssociatedBinding, ProjectedType, RustdocPath, Type,
    alias_type_substitutions, instantiated_nominal_name, nominal_generics, render_generic_bound,
    render_resolved_path, render_rust_type, resolved_path_name, rust_lifetimes,
};

pub(super) fn projectable_interface_bound<'a>(
    bounds: &'a [GenericBound],
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<&'a RustdocPath, String> {
    let trait_ = bounds::interface_principal(bounds, paths)?;
    let Some(Item {
        inner: ItemEnum::Trait(declaration),
        ..
    }) = index.get(&trait_.id)
    else {
        return Err("generic input has an unresolved interface bound".to_owned());
    };
    let rust_path = canonicalize_rust_path(&resolved_path_name(trait_, paths));
    project_interface_with_future_proofs(declaration, index, paths, &rust_path, future_proofs)
        .map_err(|_| "generic input bound is not a projectable interface".to_owned())?;

    Ok(trait_)
}
pub(super) fn invocation_scoped_sequence_impl_trait_input(
    bounds: &[GenericBound],
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    public_paths: &BTreeMap<Id, String>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<Option<ProjectedType>, String> {
    let Some(trait_) = bounds.iter().find_map(|bound| {
        let (trait_, _) = trait_bound(bound)?;
        let path = paths
            .get(&trait_.id)
            .map_or_else(|| trait_.path.clone(), |summary| summary.path.join("::"));
        matches!(
            path.as_str(),
            "core::iter::traits::collect::IntoIterator"
                | "std::iter::IntoIterator"
                | "core::iter::IntoIterator"
        )
        .then_some(trait_)
    }) else {
        return Ok(None);
    };
    let Some(item_type) = associated::constraints(trait_.args.as_deref())
        .iter()
        .filter(|constraint| constraint.name == "Item")
        .find_map(associated::equality_type)
    else {
        return Ok(None);
    };
    if !type_contains_lifetime_argument(item_type) {
        return Ok(None);
    }
    let mut rendering_paths = paths.clone();
    for (id, public_path) in public_paths {
        if let Some(summary) = rendering_paths.get_mut(id) {
            super::rustdoc_support::rewrite_facade_projection_path(summary, public_path);
        }
    }
    if let Type::ResolvedPath(item_path) = item_type
        && let Some(name) = item_path.path.rsplit("::").next()
        && let Some(public_path) = public_paths
            .values()
            .filter(|path| path.rsplit("::").next() == Some(name))
            .min_by_key(|path| path.matches("::").count())
        && let Some(summary) = rendering_paths.get_mut(&item_path.id)
    {
        super::rustdoc_support::rewrite_facade_projection_path(summary, public_path);
    }
    let item = project_invocation_scoped_type(item_type, index, &rendering_paths, generics, None)?;
    Ok(Some(ProjectedType::Sequence {
        rust_path: format!("std::vec::Vec<{}>", item.rust_type()),
        item: Box::new(item),
    }))
}

pub(super) fn structural_impl_trait_input(
    bounds: &[GenericBound],
    paths: &HashMap<Id, ItemSummary>,
) -> Option<ProjectedType> {
    bounds::structural_text_argument(bounds, paths).then_some(ProjectedType::String)
}

pub(super) fn project_borrowed_graph_type(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<ProjectedType, String> {
    if let Some(sum) = optional_slice_sum(ty, index, paths, generics) {
        return Ok(sum);
    }
    let reference = Reference::direct(ty);
    if let Some(reference) = reference
        && let Some(element) = reference.shared_slice()
        && let Ok(item @ ProjectedType::Foreign { .. }) =
            project_type(element, index, paths, generics)
        && let ProjectedType::Foreign {
            rust_path,
            name,
            arguments,
            ..
        } = &item
        && arguments.is_empty()
        && !type_contains_lifetime_argument(element)
        && !rust_path.contains('<')
    {
        // This is a projection-only carrier. It is never materialized as a
        // Terrane value; only the owned output of its terminal can escape.
        let name = super::type_rendering::instantiated_type_name(
            &format!("borrowed-slice-of-{name}"),
            rust_path,
        );
        let base_rust_path = format!("[{rust_path}]");
        let rust_type = format!(
            "&{}{base_rust_path}",
            reference
                .loan
                .lifetime
                .map_or_else(String::new, |name| format!("{name} ")),
        );
        return Ok(ProjectedType::InvocationScoped {
            name: name.clone(),
            lifetimes: rust_lifetimes(&rust_type),
            rust_type,
            expression_scoped: true,
            owned: Box::new(ProjectedType::Foreign {
                name,
                rust_path: base_rust_path.clone(),
                base_rust_path,
                arguments: vec![item],
            }),
            variants: Vec::new(),
        });
    }
    let projected = project_borrowed_graph_value(ty, index, paths, generics)?;
    if projected.needs_borrowed_leaf_conversion() {
        return Ok(projected);
    }
    let rust_type = if let Some(reference) = reference
        && matches!(reference.target, Type::QualifiedPath { .. })
    {
        format!(
            "&{}{}{}",
            reference
                .loan
                .lifetime
                .map_or_else(String::new, |lifetime| format!("{lifetime} ")),
            if reference.loan.mutable { "mut " } else { "" },
            projected.rust_type()
        )
    } else {
        render_rust_type(ty, index, paths, generics)?
    };
    let is_optional = matches!(projected, ProjectedType::Optional(_));
    let lifetimes = rust_lifetimes(&rust_type);
    Ok(ProjectedType::InvocationScoped {
        name: if is_optional {
            "borrowed-option".to_owned()
        } else {
            projected.terrane_name()
        },
        lifetimes,
        rust_type,
        expression_scoped: true,
        owned: Box::new(projected),
        variants: Vec::new(),
    })
}

fn optional_slice_sum(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Option<ProjectedType> {
    let Type::ResolvedPath(option) = ty else {
        return None;
    };
    if StandardOwner::from_path(resolved_path_name(option, paths).split("::"))
        != Some(StandardOwner::Option)
    {
        return None;
    }
    let sum_ty = TypeArguments::TypeEntries(option.args.as_deref()).single_optional_value()?;
    let Type::ResolvedPath(sum) = sum_ty else {
        return None;
    };
    let slices = borrowed_slice_variants(sum_ty, index)?;
    let owner = resolved_path_name(sum, paths);
    let rust_type = render_rust_type(ty, index, paths, generics).ok()?;
    let name = super::type_rendering::instantiated_type_name("borrowed-optional-sum", &rust_type);
    let selected = slices
        .filter(|variant| slice_selector_element(variant.element, index, paths))
        .filter_map(|variant| {
            let ProjectedType::InvocationScoped { owned, .. } =
                project_borrowed_graph_type(variant.field, index, paths, generics).ok()?
            else {
                return None;
            };
            Some((variant.name, *owned))
        })
        .collect::<Vec<_>>();
    let variants = borrowed_selector_names(selected.iter().map(|(variant, _)| *variant))
        .into_iter()
        .zip(selected)
        .map(|(name, (variant, slice))| super::ProjectedBorrowedVariant {
            name,
            path: format!("{owner}::{variant}"),
            slice,
        })
        .collect::<Vec<_>>();
    (!variants.is_empty()).then(|| ProjectedType::InvocationScoped {
        name: name.clone(),
        lifetimes: rust_lifetimes(&rust_type),
        expression_scoped: true,
        owned: Box::new(ProjectedType::Foreign {
            name,
            rust_path: rust_type.clone(),
            base_rust_path: rust_type.clone(),
            arguments: Vec::new(),
        }),
        rust_type,
        variants,
    })
}

fn project_borrowed_graph_value(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<ProjectedType, String> {
    match ty {
        Type::BorrowedRef { .. } => {
            match Reference::direct(ty)
                .expect("direct reference")
                .target_kind()
            {
                ReferenceTarget::Text => Ok(ProjectedType::BorrowedString),
                ReferenceTarget::Bytes => Ok(ProjectedType::BorrowedBytes),
                ReferenceTarget::Slice(_) | ReferenceTarget::Other => {
                    project_type(ty, index, paths, generics)
                }
            }
        }
        Type::ResolvedPath(path)
            if index
                .get(&path.id)
                .is_some_and(|item| matches!(item.inner, ItemEnum::TypeAlias(_))) =>
        {
            let (expanded, substitutions) =
                super::expand_output_alias(ty.clone(), index, paths, generics.clone())?;
            project_borrowed_graph_value(&expanded, index, paths, &substitutions)
        }
        Type::ResolvedPath(path)
            if StandardOwner::from_path(resolved_path_name(path, paths).split("::"))
                == Some(StandardOwner::Option)
                && type_contains_borrowed_ref_after_aliases(ty, index, paths, generics)? =>
        {
            let value = TypeArguments::TypeEntries(path.args.as_deref())
                .single_optional_value()
                .ok_or_else(|| "Option does not have exactly one value type".to_owned())?;
            Ok(ProjectedType::Optional(Box::new(
                project_borrowed_graph_value(value, index, paths, generics)?,
            )))
        }
        _ => project_type(ty, index, paths, generics),
    }
}

pub(super) fn project_invocation_scoped_type(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<ProjectedType, String> {
    let projected = project_type_with_proofs(ty, index, paths, generics, future_proofs)?;
    if let ProjectedType::Sequence { rust_path, .. } = &projected
        && let Some(item) = type_arguments(ty).into_iter().next()
    {
        return Ok(ProjectedType::Sequence {
            rust_path: rust_path.clone(),
            item: Box::new(project_invocation_scoped_type(
                item,
                index,
                paths,
                generics,
                future_proofs,
            )?),
        });
    }
    let rust_type = render_type_with_proofs(ty, index, paths, generics, future_proofs)?;
    let lifetimes = rust_lifetimes(&rust_type);
    if lifetimes.is_empty() {
        return Ok(projected);
    }
    Ok(ProjectedType::InvocationScoped {
        name: projected.terrane_name(),
        rust_type,
        lifetimes,
        expression_scoped: false,
        owned: Box::new(projected),
        variants: Vec::new(),
    })
}

#[derive(Clone, Copy, Default)]
struct AssociatedTypeContext<'a, 'doc> {
    active: Option<&'a AssociatedTypeResolution<'a>>,
    retain_template: bool,
    callback_input: bool,
    future_proofs: Option<&'a DocumentProofs<'doc>>,
}

/// Borrowed query ancestry keeps recursive Rustdoc equations bounded without
/// allocating a second owner graph or imposing an arbitrary nesting limit.
struct AssociatedTypeResolution<'a> {
    owner: &'a ProjectedType,
    trait_: Option<&'a RustdocPath>,
    name: &'a str,
    parent: Option<&'a AssociatedTypeResolution<'a>>,
}

fn ensure_nonrecursive_associated_query(
    query: &AssociatedTypeResolution<'_>,
) -> Result<(), String> {
    let mut ancestor = query.parent;
    while let Some(previous) = ancestor {
        if previous.owner == query.owner
            && previous.name == query.name
            && previous.trait_.map(|path| path.id) == query.trait_.map(|path| path.id)
        {
            return Err(format!(
                "recursive concrete associated type `{}`",
                query.name
            ));
        }
        ancestor = previous.parent;
    }
    Ok(())
}

fn concrete_owner_item<'a>(
    owner_id: Option<&Id>,
    base_rust_path: &str,
    index: &'a HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
) -> Option<&'a Item> {
    if let Some(id) = owner_id {
        return index.get(id);
    }
    // A substituted owner has no Rustdoc Id. Require a unique canonical path.
    let mut matches = paths.iter().filter(|(_, summary)| {
        summary
            .path
            .iter()
            .map(String::as_str)
            .eq(base_rust_path.split("::"))
    });
    let (id, _) = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    index.get(id)
}

fn concrete_associated_type(
    query: &AssociatedTypeResolution<'_>,
    owner_id: Option<&Id>,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<Option<ProjectedType>, String> {
    let AssociatedTypeResolution {
        owner,
        trait_,
        name,
        ..
    } = *query;
    ensure_nonrecursive_associated_query(query)?;
    let ProjectedType::Foreign {
        base_rust_path,
        arguments,
        ..
    } = owner
    else {
        return Ok(None);
    };
    let Some(item) = concrete_owner_item(owner_id, base_rust_path, index, paths) else {
        return Ok(None);
    };

    let (parameters, implementations) = match &item.inner {
        ItemEnum::Struct(declaration) => (&declaration.generics.params, &declaration.impls),
        ItemEnum::Enum(declaration) => (&declaration.generics.params, &declaration.impls),
        _ => return Ok(None),
    };
    let mut concrete = generics.clone();
    concrete.insert("Self".to_owned(), owner.clone());
    for (parameter, argument) in parameters
        .iter()
        .filter(|parameter| matches!(parameter.kind, GenericParamDefKind::Type { .. }))
        .zip(arguments)
    {
        concrete.insert(parameter.name.clone(), argument.clone());
    }
    let mut result = None;
    for implementation in implementations {
        let Some(Item {
            inner: ItemEnum::Impl(implementation),
            ..
        }) = index.get(implementation)
        else {
            continue;
        };
        if implementation.is_negative
            || implementation.is_synthetic
            || trait_.is_some_and(|trait_| {
                implementation
                    .trait_
                    .as_ref()
                    .is_none_or(|candidate| candidate.id != trait_.id)
            })
            || project_type_with_context(
                &implementation.for_,
                index,
                paths,
                &concrete,
                AssociatedTypeContext {
                    active: Some(query),
                    retain_template: false,
                    future_proofs,
                    callback_input: false,
                },
            )
            .ok()
            .as_ref()
                != Some(owner)
        {
            continue;
        }
        for (candidate, value) in associated::bindings(&implementation.items, index) {
            if candidate != name {
                continue;
            }
            let value = project_type_with_context(
                value,
                index,
                paths,
                &concrete,
                AssociatedTypeContext {
                    active: Some(query),
                    retain_template: false,
                    future_proofs,
                    callback_input: false,
                },
            )?;
            if result.as_ref().is_some_and(|previous| previous != &value) {
                return Err(format!("ambiguous concrete associated type `{name}`"));
            }
            result = Some(value);
        }
    }
    Ok(result)
}

fn project_associated_template(
    self_type: &Type,
    name: &str,
    trait_: Option<&RustdocPath>,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    context: AssociatedTypeContext<'_, '_>,
) -> Result<ProjectedType, String> {
    let (owner, owner_arguments) = if matches!(self_type, Type::Generic(owner) if owner == "Self") {
        ("Self".to_owned(), Vec::new())
    } else {
        match project_type_with_context(self_type, index, paths, generics, context)? {
            ProjectedType::Generic(owner) => (owner, Vec::new()),
            ProjectedType::Foreign {
                base_rust_path,
                arguments,
                ..
            } => (base_rust_path, arguments),
            _ => return Err("associated owner has no retained nominal identity".to_owned()),
        }
    };
    let trait_arguments = trait_.map_or_else(
        || Ok(Vec::new()),
        |trait_| {
            super::callable::resolved_path_type_arguments(trait_)
                .into_iter()
                .map(|argument| {
                    project_type_with_context(argument, index, paths, generics, context)
                })
                .collect::<Result<Vec<_>, _>>()
        },
    )?;
    Ok(ProjectedType::Associated(
        super::ProjectedAssociatedTypeRef {
            owner,
            owner_type: match self_type {
                Type::BorrowedRef { .. } => Some(Box::new(super::items::project_owner_template(
                    self_type, index, paths, generics,
                )?)),
                _ => None,
            },
            owner_arguments,
            trait_rust_path: trait_.map(|path| resolved_path_name(path, paths)),
            trait_arguments,
            member: name.to_owned(),
        },
    ))
}

fn project_associated_owner(
    self_type: &Type,
    name: &str,
    trait_: Option<&RustdocPath>,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    active: AssociatedTypeContext<'_, '_>,
) -> Result<ProjectedType, String> {
    if active.retain_template {
        return project_associated_template(
            self_type, name, trait_, index, paths, generics, active,
        );
    }
    if let Type::Generic(owner) = self_type
        && let Some(concrete) = generics.get(owner)
    {
        if let Some(associated) = generics.get(&format!("{owner}::{name}")) {
            return Ok(associated.clone());
        }
        if let Some(associated) = concrete_associated_type(
            &AssociatedTypeResolution {
                owner: concrete,
                trait_,
                name,
                parent: active.active,
            },
            None,
            index,
            paths,
            generics,
            active.future_proofs,
        )? {
            return Ok(associated);
        }
        let trait_identity = trait_.and_then(|trait_| {
            let path = paths.get(&trait_.id)?.path.join("::");
            let arguments = super::callable::resolved_path_type_arguments(trait_)
                .into_iter()
                .map(|argument| project_type_with_context(argument, index, paths, generics, active))
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            Some((path, arguments))
        });
        return Ok(ProjectedType::Associated(
            super::ProjectedAssociatedTypeRef {
                owner: if let ProjectedType::Generic(selected) = concrete {
                    selected.clone()
                } else {
                    owner.clone()
                },
                owner_type: None,
                owner_arguments: Vec::new(),
                trait_rust_path: trait_identity.as_ref().map(|(path, _)| path.clone()),
                trait_arguments: trait_identity.map_or_else(Vec::new, |(_, arguments)| arguments),
                member: name.to_owned(),
            },
        ));
    }
    let owner_id = match self_type {
        Type::ResolvedPath(owner) => Some(&owner.id),
        _ => None,
    };
    let owner = project_type_with_context(self_type, index, paths, generics, active)?;
    concrete_associated_type(
        &AssociatedTypeResolution {
            owner: &owner,
            trait_,
            name,
            parent: active.active,
        },
        owner_id,
        index,
        paths,
        generics,
        active.future_proofs,
    )?
    .ok_or_else(|| format!("concrete associated type `{name}` could not be resolved"))
}

pub(super) fn project_type(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<ProjectedType, String> {
    project_type_with_proofs(ty, index, paths, generics, None)
}

pub(super) fn project_type_with_proofs(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<ProjectedType, String> {
    project_type_with_context(
        ty,
        index,
        paths,
        generics,
        AssociatedTypeContext {
            future_proofs,
            ..AssociatedTypeContext::default()
        },
    )
}

pub(super) fn project_native_callback_input(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<ProjectedType, String> {
    let input = project_type_with_context(
        ty,
        index,
        paths,
        generics,
        AssociatedTypeContext {
            callback_input: true,
            future_proofs,
            ..AssociatedTypeContext::default()
        },
    )?;
    super::callback_inputs::require_direct_interface_input(&input)?;
    Ok(input)
}

/// Retain equations during recipe collection; resolving them while discovering
/// the impl graph can recurse through blanket impls before bounds are known.
pub(super) fn project_type_template(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<ProjectedType, String> {
    project_type_with_context(
        ty,
        index,
        paths,
        generics,
        AssociatedTypeContext {
            retain_template: true,
            ..AssociatedTypeContext::default()
        },
    )
}

fn project_type_with_context(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    active: AssociatedTypeContext<'_, '_>,
) -> Result<ProjectedType, String> {
    match ty {
        Type::BorrowedRef { type_, .. } => {
            let projected = project_type_with_context(type_, index, paths, generics, active)?;
            if active.callback_input && matches!(projected, ProjectedType::OwnedInterface { .. }) {
                return Err("native callback interface inputs must transfer ownership".to_owned());
            }
            Ok(projected)
        }
        Type::Generic(generic) => generics.get(generic).cloned().ok_or_else(|| {
            if generic == "Self" {
                "receiver type used outside receiver position".to_owned()
            } else {
                format!("unbounded generic `{generic}`")
            }
        }),
        Type::Primitive(primitive) => match Primitive::classify(primitive) {
            Some(Primitive::Bool) => Ok(ProjectedType::Bool),
            Some(Primitive::Str) => Ok(ProjectedType::String),
            Some(Primitive::Float32) => Ok(ProjectedType::Float32),
            Some(Primitive::Float64) => Ok(ProjectedType::Float),
            Some(Primitive::Char) => Ok(ProjectedType::Char),
            Some(Primitive::Signed64) => Ok(ProjectedType::Int),
            Some(Primitive::FixedInteger(_) | Primitive::PointerInteger) => {
                Ok(ProjectedType::RustInt(primitive.clone()))
            }
            Some(Primitive::Unit) => Ok(ProjectedType::None),
            None => Err(format!("unsupported primitive `{primitive}`")),
        },
        Type::Tuple(types) if types.is_empty() => Ok(ProjectedType::None),
        Type::Tuple(types) => {
            let items = types
                .iter()
                .map(|item| project_type_with_context(item, index, paths, generics, active))
                .collect::<Result<Vec<_>, _>>()?;
            require_homogeneous_tuple(items.iter())?;
            Ok(ProjectedType::Tuple(items))
        }
        Type::FunctionPointer(function) if !function.generic_params.is_empty() => {
            Err("higher-ranked function type is not projectable".to_owned())
        }
        Type::ResolvedPath(path) => project_resolved_type(ty, path, index, paths, generics, active),
        Type::QualifiedPath { .. } => {
            let reference = associated::Reference::of(ty).expect("associated reference");
            if reference.has_arguments {
                return Err("type has no stable Rust path".to_owned());
            }
            let associated::Reference {
                name, base, trait_, ..
            } = reference;
            if !active.retain_template && matches!(base, Type::Generic(owner) if owner == "Self") {
                return generics
                    .get(&format!("Self::{name}"))
                    .cloned()
                    .ok_or_else(|| format!("unresolved associated type `Self::{name}`"));
            }
            project_associated_owner(base, name, trait_, index, paths, generics, active)
        }
        Type::ImplTrait(bounds) => Ok(ProjectedType::Opaque {
            anonymous_chain: bounds.iter().any(|bound| {
                trait_bound(bound).is_some_and(|(path, _)| {
                    resolved_path_name(path, paths)
                        .rsplit("::")
                        .next()
                        .is_some_and(|name| matches!(name, "Fn" | "FnMut" | "FnOnce"))
                })
            }),
            bounds: bounds
                .iter()
                .filter_map(|bound| render_generic_bound(bound, &[], index, paths, generics).ok())
                .collect(),
        }),
        Type::DynTrait(_) => {
            Err("trait objects require an owning `Box<dyn Trait>` parameter".to_owned())
        }
        _ => Err("type has no stable Rust path".to_owned()),
    }
}
pub(super) fn project_associated_binding(
    trait_: &RustdocPath,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<Option<ProjectedAssociatedBinding>, String> {
    associated::single_type_equality(trait_, |name, ty| {
        project_type_with_proofs(ty, index, paths, generics, future_proofs).map(|ty| {
            ProjectedAssociatedBinding {
                name: name.to_owned(),
                ty: Box::new(ty),
            }
        })
    })
}

pub(super) fn project_dyn_interface(
    dynamic: &rustdoc_types::DynTrait,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<ProjectedType, String> {
    project_dyn_interface_in_context(
        dynamic,
        index,
        paths,
        generics,
        AssociatedTypeContext {
            future_proofs,
            ..AssociatedTypeContext::default()
        },
    )
}

fn project_dyn_interface_in_context(
    dynamic: &rustdoc_types::DynTrait,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    active: AssociatedTypeContext<'_, '_>,
) -> Result<ProjectedType, String> {
    let future_proofs = active.future_proofs;
    let object = terrane_ir_interop::traits::object(dynamic, index, paths)?;
    let trait_ = object.principal;
    // Admit the principal with the same native evidence as its inventory item.
    let trait_path = canonicalize_rust_path(&resolved_path_name(trait_, paths));
    let projected_interface = project_interface_with_future_proofs(
        object.declaration,
        index,
        paths,
        &trait_path,
        future_proofs,
    )
    .map_err(|_| "generic input bound is not a projectable interface".to_owned())?;
    if active.callback_input {
        super::callback_inputs::require_bridgeable_interface(
            &projected_interface,
            object.declaration,
            index,
            paths,
            future_proofs,
        )?;
    }
    let principal_rust_path =
        render_path_with_proofs(trait_, index, paths, generics, future_proofs)?;
    let associated_type =
        project_associated_binding(trait_, index, paths, generics, future_proofs)?;
    match (
        projected_interface.associated_type.as_ref(),
        associated_type.as_ref(),
    ) {
        (Some(expected), Some(binding)) if expected.name == binding.name => {}
        (Some(expected), Some(binding)) => {
            return Err(format!(
                "boxed projected interface binds `{}` but requires `{}`",
                binding.name, expected.name
            ));
        }
        (Some(expected), None) => {
            return Err(format!(
                "boxed projected interface requires an exact `{}` binding",
                expected.name
            ));
        }
        (None, Some(binding)) => {
            return Err(format!(
                "boxed projected interface has an unexpected `{}` binding",
                binding.name
            ));
        }
        (None, None) => {}
    }
    let auto_traits = object.auto_traits;
    let dynamic_bounds = std::iter::once(principal_rust_path.as_str())
        .chain(auto_traits.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(" + ");
    Ok(ProjectedType::OwnedInterface {
        carrier: OwningCarrier::Box,
        rust_path: format!("dyn {dynamic_bounds}"),
        trait_path,
        name: trait_
            .path
            .rsplit("::")
            .next()
            .unwrap_or(&trait_.path)
            .to_owned(),
        auto_traits,
        associated_type,
    })
}

fn project_owned_trait_object(
    dynamic: &rustdoc_types::DynTrait,
    carrier: OwningCarrier,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    active: AssociatedTypeContext<'_, '_>,
) -> Result<ProjectedType, String> {
    if let Some(callback) = super::owning_callbacks::project_owned_callback(
        dynamic,
        carrier,
        index,
        paths,
        generics,
        active.future_proofs,
    )? {
        return Ok(callback);
    }
    let ProjectedType::OwnedInterface {
        rust_path: dynamic,
        trait_path,
        name,
        auto_traits,
        associated_type,
        ..
    } = project_dyn_interface_in_context(dynamic, index, paths, generics, active)?
    else {
        unreachable!("dynamic interface projection returns its owned-interface shape");
    };
    if active.callback_input && carrier != OwningCarrier::Box {
        return Err("native callback interface inputs require a Box owning carrier".to_owned());
    }
    Ok(ProjectedType::OwnedInterface {
        carrier,
        rust_path: format!("{}<{dynamic}>", carrier.rust_constructor()),
        trait_path,
        name,
        auto_traits,
        associated_type,
    })
}

fn render_collection_path(
    path: &RustdocPath,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    items: &[&ProjectedType],
    future_proofs: Option<&DocumentProofs<'_>>,
) -> Result<String, String> {
    render_path_with_proofs(path, index, paths, generics, future_proofs).map_err(|reason| {
        // A dyn Fn nested in a carrier is not an unresolved generic interface.
        // Classify the failed collection reconstruction without changing which
        // successfully reconstructed collection shapes are admitted.
        if items
            .iter()
            .any(|item| super::functions::contains_owned_callback(item))
        {
            "callback carriers inside native collections are not supported".to_owned()
        } else {
            reason
        }
    })
}

pub(super) fn retain_imported_nominal_identity(
    ty: &Type,
    projected: ProjectedType,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<ProjectedType, String> {
    let Type::ResolvedPath(path) = ty else {
        return Ok(projected);
    };
    let Some(Item {
        crate_id,
        inner: ItemEnum::TypeAlias(alias),
        ..
    }) = index.get(&path.id)
    else {
        return Ok(projected);
    };
    if *crate_id == 0 {
        return Ok(projected);
    }
    let ProjectedType::Foreign { base_rust_path, .. } = &projected else {
        return Ok(projected);
    };
    let mut target = &alias.type_;
    let target = loop {
        let Type::ResolvedPath(target_path) = target else {
            return Ok(projected);
        };
        match index.get(&target_path.id).map(|item| &item.inner) {
            Some(ItemEnum::TypeAlias(alias)) => target = &alias.type_,
            _ => break target_path,
        }
    };
    let Some(summary) = paths.get(&target.id) else {
        return Ok(projected);
    };
    if !matches!(
        summary.kind,
        rustdoc_types::ItemKind::Struct | rustdoc_types::ItemKind::Enum
    ) || ReturnContainer::from_path(summary.path.iter().map(String::as_str)).is_some()
        || !base_rust_path
            .split("::")
            .eq(summary.path.iter().map(String::as_str))
    {
        return Ok(projected);
    }
    // A nominal alias is still a publicly nameable native owner, not an outcome
    // wrapper. Do not leak its potentially private defining struct into the ABI.
    let rust_path = render_resolved_path(path, index, paths, generics)?;
    let arguments = type_arguments(ty)
        .into_iter()
        .map(|argument| project_type(argument, index, paths, generics))
        .collect::<Result<Vec<_>, _>>()?;
    finish_nominal_type(
        &rust_path,
        arguments,
        Some(&alias.generics),
        index,
        paths,
        generics,
        AssociatedTypeContext::default(),
    )
}

/// Alias identity may retain binders inside an opaque native type recipe.
/// It is not an importable owner until those binders have been substituted.
pub(super) fn project_alias_identity(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<ProjectedType, String> {
    let (expanded, substitutions) =
        super::expand_output_alias(ty.clone(), index, paths, generics.clone())?;
    if let Type::ResolvedPath(path) = &expanded
        && let Some(weak) = project_weak_handle(
            &resolved_path_name(path, paths),
            &type_arguments(&expanded),
            index,
            paths,
            &substitutions,
            true,
        )?
    {
        return Ok(weak);
    }
    project_type(ty, index, paths, generics)
}

fn project_weak_handle(
    resolved: &str,
    arguments: &[&Type],
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    alias_identity: bool,
) -> Result<Option<ProjectedType>, String> {
    use terrane_ir_interop::protocols::{admits_weak_pointee, is_sync_weak};

    if !is_sync_weak(resolved) {
        return Ok(None);
    }
    let [pointee] = arguments else {
        return Ok(None);
    };
    let (expanded, substitutions) =
        super::expand_output_alias((*pointee).clone(), index, paths, generics.clone())?;
    let Type::DynTrait(dynamic) = expanded else {
        return Ok(None);
    };
    if !admits_weak_pointee(
        alias_identity,
        !alias_identity
            && substitutions
                .values()
                .any(|value| matches!(value, ProjectedType::Generic(_))),
        dynamic.lifetime.as_deref(),
    ) {
        return Ok(None);
    }
    let bounds = dynamic
        .traits
        .iter()
        .map(|bound| {
            render_generic_bound(
                &GenericBound::TraitBound {
                    trait_: bound.trait_.clone(),
                    generic_params: bound.generic_params.clone(),
                    modifier: rustdoc_types::TraitBoundModifier::None,
                },
                &[],
                index,
                paths,
                &substitutions,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let lifetime = dynamic
        .lifetime
        .as_deref()
        .map_or_default(|lifetime| format!(" + {lifetime}"));
    let rust_path = format!("std::sync::Weak<dyn {}{}>", bounds.join(" + "), lifetime);
    let rust_path = crate::rust_ir::format_native_type(&rust_path)
        .ok_or_else(|| "weak handle has an invalid native type recipe".to_owned())?;
    Ok(Some(ProjectedType::Foreign {
        name: instantiated_nominal_name("Weak", &rust_path, &[]),
        base_rust_path: rust_path.clone(),
        rust_path,
        arguments: Vec::new(),
    }))
}

#[expect(
    clippy::too_many_lines,
    reason = "resolved Rust type classification keeps canonical paths and recursive shape checks together"
)]
fn project_resolved_type(
    ty: &Type,
    path: &RustdocPath,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    active: AssociatedTypeContext<'_, '_>,
) -> Result<ProjectedType, String> {
    if let Some(Item {
        inner: ItemEnum::TypeAlias(alias),
        ..
    }) = index.get(&path.id)
    {
        // A nameable alias of the uninhabited native type can remain a closed
        // opaque identity, including in generic defaults. It is not source none.
        if matches!(&alias.type_, Type::Primitive(name) if name == "never") {
            let rust_path =
                render_path_with_proofs(path, index, paths, generics, active.future_proofs)?;
            let arguments = type_arguments(ty)
                .into_iter()
                .map(|argument| project_type_with_context(argument, index, paths, generics, active))
                .collect::<Result<Vec<_>, _>>()?;
            return finish_nominal_type(
                &rust_path,
                arguments,
                Some(&alias.generics),
                index,
                paths,
                generics,
                active,
            );
        }
        let substitutions =
            alias_type_substitutions(path, &alias.generics.params, index, paths, generics)?;
        return project_type_with_context(&alias.type_, index, paths, &substitutions, active);
    }
    let resolved = resolved_path_name(path, paths);
    match StandardOwner::from_path(resolved.split("::")) {
        Some(StandardOwner::String) => return Ok(ProjectedType::String),
        Some(StandardOwner::Option) => {
            let inner = TypeArguments::TypeEntries(path.args.as_deref())
                .optional_value()
                .ok_or_else(|| "Option has no value type".to_owned())?;
            return Ok(ProjectedType::Optional(Box::new(
                project_type_with_context(inner, index, paths, generics, active)?,
            )));
        }
        // Result is only an effect at the return boundary; here it is nominal.
        Some(StandardOwner::Result) | None => {}
    }
    let arguments = type_arguments(ty);
    // Weak owns allocation identity, not invocation authority. Do not adapt its
    // pointee as a callable or manufacture a different allocation for removal.
    if let Some(weak) = project_weak_handle(&resolved, &arguments, index, paths, generics, false)? {
        return Ok(weak);
    }
    let carrier = NativeCarrier::from_path(resolved.split("::")).map(|carrier| match carrier {
        NativeCarrier::Box => OwningCarrier::Box,
        NativeCarrier::Arc => OwningCarrier::Arc,
    });
    if carrier.is_some() && arguments.is_empty() {
        return Err("owning carrier has no value type".to_owned());
    }
    if let Some(carrier) = carrier {
        let pointee = arguments[0];
        if let Type::DynTrait(dynamic) = pointee {
            return project_owned_trait_object(dynamic, carrier, index, paths, generics, active);
        }
        if let Type::ResolvedPath(path) = pointee
            && matches!(
                index.get(&path.id).map(|item| &item.inner),
                Some(ItemEnum::TypeAlias(_))
            )
        {
            let (expanded, substitutions) =
                super::expand_output_alias(pointee.clone(), index, paths, generics.clone())?;
            if let Type::DynTrait(dynamic) = expanded {
                return project_owned_trait_object(
                    &dynamic,
                    carrier,
                    index,
                    paths,
                    &substitutions,
                    active,
                );
            }
        }
    }
    if let Some(collection) = Collection::from_path(resolved.split("::")) {
        return match collection.value_payload(&arguments)? {
            Payload::List(item) => {
                let item = project_type_with_context(item, index, paths, generics, active)?;
                let primitive = match &item {
                    ProjectedType::RustInt(name) => Some(name.as_str()),
                    _ => None,
                };
                if terrane_ir_interop::VectorSurface::from_primitive(primitive)
                    == terrane_ir_interop::VectorSurface::Bytes
                {
                    return Ok(ProjectedType::Bytes);
                }
                let rust_path = render_collection_path(
                    path,
                    index,
                    paths,
                    generics,
                    &[&item],
                    active.future_proofs,
                )?;
                Ok(ProjectedType::Sequence {
                    rust_path,
                    item: Box::new(item),
                })
            }
            Payload::Map(key, value, order) => {
                let key = project_type_with_context(key, index, paths, generics, active)?;
                let value = project_type_with_context(value, index, paths, generics, active)?;
                let rust_path = render_collection_path(
                    path,
                    index,
                    paths,
                    generics,
                    &[&key, &value],
                    active.future_proofs,
                )?;
                collection.require_scalar_key_or_item(key.is_terrane_scalar())?;
                Ok(ProjectedType::Mapping {
                    rust_path,
                    key: Box::new(key),
                    value: Box::new(value),
                    ordered: order.is_ordered(),
                })
            }
            Payload::Set(item, order) => {
                let item = project_type_with_context(item, index, paths, generics, active)?;
                let rust_path = render_collection_path(
                    path,
                    index,
                    paths,
                    generics,
                    &[&item],
                    active.future_proofs,
                )?;
                collection.require_scalar_key_or_item(item.is_terrane_scalar())?;
                Ok(ProjectedType::Set {
                    rust_path,
                    item: Box::new(item),
                    ordered: order.is_ordered(),
                })
            }
        };
    }
    let rust_path = render_path_with_proofs(path, index, paths, generics, active.future_proofs)?;
    let projected_arguments = arguments
        .into_iter()
        .map(|argument| project_type_with_context(argument, index, paths, generics, active))
        .collect::<Result<Vec<_>, _>>()?;
    finish_nominal_type(
        &rust_path,
        projected_arguments,
        nominal_generics(index.get(&path.id)),
        index,
        paths,
        generics,
        active,
    )
}

fn finish_nominal_type(
    rust_path: &str,
    mut projected_arguments: Vec<ProjectedType>,
    declaration_generics: Option<&rustdoc_types::Generics>,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    active: AssociatedTypeContext<'_, '_>,
) -> Result<ProjectedType, String> {
    let base_rust_path = rust_path
        .split_once('<')
        .map_or_else(|| rust_path.to_owned(), |(base, _)| base.to_owned());
    let short = base_rust_path
        .rsplit("::")
        .next()
        .unwrap_or(&base_rust_path);
    if let Some(declaration) = declaration_generics {
        extend_application_defaults(
            declaration,
            &mut projected_arguments,
            generics,
            |default, substitutions| {
                project_type_with_context(default, index, paths, substitutions, active)
            },
        )?;
    }
    let rust_path = if projected_arguments.is_empty() {
        base_rust_path.clone()
    } else {
        format!(
            "{base_rust_path}<{}>",
            projected_arguments
                .iter()
                .map(ProjectedType::rust_type)
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    let name = instantiated_nominal_name(short, &rust_path, &projected_arguments);
    Ok(ProjectedType::Foreign {
        rust_path,
        name,
        base_rust_path,
        arguments: projected_arguments,
    })
}

pub(super) fn immediate_generic_input(ty: &Type, generic: &str) -> bool {
    match ty {
        Type::Generic(name) => name == generic,
        Type::BorrowedRef { type_, .. } => {
            matches!(type_.as_ref(), Type::Generic(name) if name == generic)
        }
        _ => false,
    }
}

pub(super) fn type_contains_borrowed_ref_after_aliases(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<bool, String> {
    type_contains_borrowed_ref_alias_inner(ty, index, paths, generics, &mut BTreeSet::new())
}

fn type_contains_borrowed_ref_alias_inner(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
    active_aliases: &mut BTreeSet<Id>,
) -> Result<bool, String> {
    try_contains_reference(ty, &mut |ty| match ty {
        Type::ResolvedPath(path)
            if index
                .get(&path.id)
                .is_some_and(|item| matches!(item.inner, ItemEnum::TypeAlias(_))) =>
        {
            if !active_aliases.insert(path.id) {
                return Err("recursive Rust type alias in projected output".to_owned());
            }
            let expanded = super::expand_output_alias(ty.clone(), index, paths, generics.clone());
            let result = match expanded {
                Ok((expanded, substitutions)) => type_contains_borrowed_ref_alias_inner(
                    &expanded,
                    index,
                    paths,
                    &substitutions,
                    active_aliases,
                ),
                Err(reason) => Err(reason),
            };
            active_aliases.remove(&path.id);
            result.map(Some)
        }
        Type::Generic(name) => Ok(Some(
            generics
                .get(name)
                .is_some_and(ProjectedType::contains_borrowed_result),
        )),
        _ => Ok(None),
    })
}

pub(super) fn type_arguments(ty: &Type) -> Vec<&Type> {
    let Type::ResolvedPath(path) = ty else {
        return Vec::new();
    };
    path_type_arguments(path).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustdoc_types::{ItemKind, Path};

    #[test]
    fn result_error_prefers_rustdoc_identity() {
        let id = Id(1);
        let error = Type::ResolvedPath(Path {
            path: "errors::Error".to_owned(),
            id,
            args: None,
        });
        for owner in ["consumer", "external"] {
            let paths = HashMap::from([(
                id,
                ItemSummary {
                    crate_id: 0,
                    path: vec![owner.to_owned(), "Error".to_owned()],
                    kind: ItemKind::Struct,
                },
            )]);
            assert_eq!(
                terrane_ir_interop::errors::native_error_identity(
                    &error,
                    &error,
                    Some(&error),
                    &paths,
                    |path| resolved_path_name(path, &paths),
                ),
                Some(format!("{owner}::Error")),
            );
        }
    }
}
