//! Native associated slots, constraints, and symbolic equations. These rules
//! retain Rustdoc evidence; they do not prove that a concrete caller selects
//! an implementation or satisfies its bounds.

use std::collections::HashMap;

use rustdoc_types::{
    AssocItemConstraint, AssocItemConstraintKind, GenericArg, GenericArgs, GenericBound,
    GenericParamDefKind, Generics, Id, Impl, Item, ItemEnum, Path, Term, TraitBoundModifier, Type,
    WherePredicate,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlotError {
    Generic,
    Default,
}

/// A trait slot may have native obligations even when its name alone fits IR.
#[must_use]
pub fn slot(item: &ItemEnum) -> Option<Result<&[GenericBound], SlotError>> {
    let ItemEnum::AssocType {
        generics,
        bounds,
        type_,
        ..
    } = item
    else {
        return None;
    };
    Some(
        if !generics.params.is_empty() || !generics.where_predicates.is_empty() {
            Err(SlotError::Generic)
        } else if type_.is_some() {
            Err(SlotError::Default)
        } else {
            Ok(bounds)
        },
    )
}

/// A symbolic equation retains the owner pattern and defining trait, not a
/// concrete choice of an implementation for some caller's operand.
pub struct TraitEquations<'a> {
    implementation: &'a Impl,
    pub trait_: &'a Path,
}

impl<'a> TraitEquations<'a> {
    #[must_use]
    pub fn of(implementation: &'a Impl) -> Option<Self> {
        if implementation.is_negative || implementation.is_synthetic {
            return None;
        }
        Some(Self {
            implementation,
            trait_: implementation.trait_.as_ref()?,
        })
    }

    pub fn bindings(
        &self,
        index: &'a HashMap<Id, Item>,
    ) -> impl Iterator<Item = (&'a str, &'a Type)> {
        bindings(&self.implementation.items, index)
    }

    /// A blanket copy may carry an instantiation for a concrete owner. Report
    /// its written owner rather than presenting that copy as an unconditional equation.
    #[must_use]
    pub fn written_owner(&self) -> &'a Type {
        self.implementation
            .blanket_impl
            .as_ref()
            .unwrap_or(&self.implementation.for_)
    }

    #[must_use]
    pub fn requires_native_selection(&self) -> bool {
        let generics = &self.implementation.generics;
        !generics.where_predicates.is_empty()
            || generics
                .params
                .iter()
                .any(|parameter| match &parameter.kind {
                    GenericParamDefKind::Type { bounds, .. } => !bounds.is_empty(),
                    GenericParamDefKind::Lifetime { outlives } => !outlives.is_empty(),
                    GenericParamDefKind::Const { .. } => true,
                })
    }
}

pub fn bindings<'a>(
    items: &'a [Id],
    index: &'a HashMap<Id, Item, impl std::hash::BuildHasher>,
) -> impl Iterator<Item = (&'a str, &'a Type)> {
    items.iter().filter_map(|id| {
        let item = index.get(id)?;
        let ItemEnum::AssocType {
            type_: Some(ty), ..
        } = &item.inner
        else {
            return None;
        };
        Some((item.name.as_deref()?, ty))
    })
}

#[must_use]
pub fn constraints(args: Option<&GenericArgs>) -> &[AssocItemConstraint] {
    match args {
        Some(GenericArgs::AngleBracketed { constraints, .. }) => constraints,
        _ => &[],
    }
}

/// The native RHS of an exact equality. The entire type is retained, not just
/// its element type or a positional trait argument.
#[must_use]
pub fn equality_type(constraint: &AssocItemConstraint) -> Option<&Type> {
    match &constraint.binding {
        AssocItemConstraintKind::Equality(Term::Type(ty)) => Some(ty),
        _ => None,
    }
}

/// Render a native associated constraint without selecting the implementation
/// or deciding whether the consumer can represent it.
///
/// # Errors
/// Propagates a failure to render the RHS type or a bound.
pub fn render_constraint<E>(
    constraint: &AssocItemConstraint,
    argument_suffix: &str,
    render_type: impl FnOnce(&Type) -> Result<String, E>,
    render_bound: impl FnMut(&GenericBound) -> Result<String, E>,
) -> Result<String, E> {
    let name = &constraint.name;
    match &constraint.binding {
        AssocItemConstraintKind::Equality(Term::Type(ty)) => {
            Ok(format!("{name}{argument_suffix} = {}", render_type(ty)?))
        }
        AssocItemConstraintKind::Equality(Term::Constant(constant)) => {
            Ok(format!("{name}{argument_suffix} = {}", constant.expr))
        }
        AssocItemConstraintKind::Constraint(bounds) => {
            let bounds = bounds
                .iter()
                .map(render_bound)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(format!("{name}{argument_suffix}: {}", bounds.join(" + ")))
        }
    }
}

/// Apply the compiler's one-slot binding rule, projecting the first equality
/// before inspecting the second so the first error keeps its precedence.
///
/// # Errors
/// Returns an error for a generic, non-type, or additional binding, or a
/// failure reported while projecting the first RHS.
pub fn single_type_equality<T>(
    trait_: &Path,
    project: impl FnOnce(&str, &Type) -> Result<T, String>,
) -> Result<Option<T>, String> {
    let Some((first, remaining)) = constraints(trait_.args.as_deref()).split_first() else {
        return Ok(None);
    };
    if first.args.is_some() {
        return Err("generic associated type bindings are not supported".to_owned());
    }
    let ty = equality_type(first)
        .ok_or_else(|| "associated types require an exact type binding".to_owned())?;
    let binding = project(&first.name, ty)?;
    if !remaining.is_empty() {
        return Err("more than one associated binding is not supported".to_owned());
    }
    Ok(Some(binding))
}

pub struct Reference<'a> {
    pub name: &'a str,
    pub base: &'a Type,
    pub trait_: Option<&'a Path>,
    pub has_arguments: bool,
}

impl<'a> Reference<'a> {
    #[must_use]
    pub fn of(ty: &'a Type) -> Option<Self> {
        let Type::QualifiedPath {
            name,
            args,
            self_type,
            trait_,
        } = ty
        else {
            return None;
        };
        Some(Self {
            name,
            base: self_type,
            trait_: trait_.as_ref(),
            has_arguments: args.is_some(),
        })
    }

    /// Keep the defining trait of a native qualified path when present.
    #[must_use]
    pub fn render(&self, base: &str, trait_path: Option<&str>) -> String {
        let name = self.name;
        match trait_path {
            Some(trait_path) => format!("<{base} as {trait_path}>::{name}"),
            None => format!("{base}::{name}"),
        }
    }
}

/// The interface model elides the qualifier in `T::Assoc`. That is lossless
/// only when the requested slot is defined by one bound instantiation.
#[must_use]
pub fn qualifier_can_be_omitted<'a>(
    base: &str,
    trait_: &Path,
    owner: Option<(Id, &'a Generics)>,
    scopes: impl IntoIterator<Item = &'a Generics>,
    defines_slot: impl Fn(Id) -> bool,
) -> bool {
    if base == "Self" {
        return owner.is_some_and(|(id, generics)| {
            id == trait_.id && defines_slot(id) && identity_arguments(trait_, generics)
        });
    }
    let mut defining = None::<&Path>;
    for generics in scopes {
        let inline = generics
            .params
            .iter()
            .filter_map(|param| match &param.kind {
                GenericParamDefKind::Type { bounds, .. } if param.name == base => Some(bounds),
                _ => None,
            });
        let where_bounds =
            generics
                .where_predicates
                .iter()
                .filter_map(|predicate| match predicate {
                    WherePredicate::BoundPredicate {
                        type_: Type::Generic(name),
                        bounds,
                        generic_params,
                    } if name == base && generic_params.is_empty() => Some(bounds),
                    _ => None,
                });
        for bound in inline.chain(where_bounds).flatten() {
            let GenericBound::TraitBound {
                trait_,
                generic_params,
                modifier: TraitBoundModifier::None,
            } = bound
            else {
                continue;
            };
            if generic_params.is_empty() && defines_slot(trait_.id) {
                if defining.is_some_and(|old| old.id != trait_.id || old.args != trait_.args) {
                    return false;
                }
                defining = Some(trait_);
            }
        }
    }
    defining.is_some_and(|bound| {
        bound.id == trait_.id && (trait_.args.is_none() || bound.args == trait_.args)
    })
}

fn identity_arguments(trait_: &Path, owner: &Generics) -> bool {
    match trait_.args.as_deref() {
        None => true,
        Some(GenericArgs::AngleBracketed { args, constraints }) => {
            constraints.is_empty()
                && args.len() == owner.params.len()
                && args.iter().zip(&owner.params).all(|(arg, param)| {
                    matches!(arg, GenericArg::Type(Type::Generic(name)) if name == &param.name)
                })
        }
        _ => false,
    }
}
