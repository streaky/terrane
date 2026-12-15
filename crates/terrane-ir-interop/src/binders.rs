//! Declaration-local Rust binders and positional nominal applications.

use std::collections::{BTreeMap, BTreeSet};

use rustdoc_types::{
    AssocItemConstraintKind, GenericArg, GenericArgs, GenericBound, GenericParamDef,
    GenericParamDefKind, Generics, Id, Impl, Path, Term, Type, WherePredicate,
};

/// Type parameters retain their declaration order; lifetimes and consts are
/// not type slots. Synthetic parameters are still type slots in Rustdoc.
#[derive(Clone, Copy)]
pub struct TypeParameter<'a> {
    pub name: &'a str,
    pub bounds: &'a [GenericBound],
    pub default: Option<&'a Type>,
    pub is_synthetic: bool,
}

impl<'a> TypeParameter<'a> {
    #[must_use]
    pub fn from_parameter(parameter: &'a GenericParamDef) -> Option<Self> {
        let GenericParamDefKind::Type {
            bounds,
            default,
            is_synthetic,
        } = &parameter.kind
        else {
            return None;
        };
        Some(Self {
            name: &parameter.name,
            bounds,
            default: default.as_ref(),
            is_synthetic: *is_synthetic,
        })
    }
}

pub fn type_parameters(generics: &Generics) -> impl Iterator<Item = TypeParameter<'_>> {
    generics
        .params
        .iter()
        .filter_map(TypeParameter::from_parameter)
}

/// Associate a where-bound with its subject in the current declaration. The
/// caller still decides whether the predicate's additional binders are expressible.
#[must_use]
pub fn parameter_predicate(
    predicate: &WherePredicate,
) -> Option<(&str, &[GenericBound], &[GenericParamDef])> {
    match predicate {
        WherePredicate::BoundPredicate {
            type_: Type::Generic(name),
            bounds,
            generic_params,
        } => Some((name, bounds, generic_params)),
        _ => None,
    }
}

/// Bounds on a binder, inline first and then in where-clause order. Each
/// predicate keeps its own local parameters instead of flattening their scope.
pub fn parameter_bounds<'a>(
    name: &'a str,
    inline: &'a [GenericBound],
    generics: &'a Generics,
) -> impl Iterator<Item = (&'a [GenericParamDef], &'a [GenericBound])> {
    std::iter::once((&[][..], inline)).chain(generics.where_predicates.iter().filter_map(
        move |predicate| {
            let (subject, bounds, local) = parameter_predicate(predicate)?;
            (subject == name).then_some((local, bounds))
        },
    ))
}

/// Two already identified binder scopes may use the same local spelling.
/// Reserve names across both scopes before assigning an identity-preserving
/// rename to a structurally selected binder.
pub struct BinderScope<'a> {
    conflicting: BTreeSet<&'a str>,
    reserved: BTreeSet<String>,
}

impl<'a> BinderScope<'a> {
    pub fn new(
        conflicting: impl IntoIterator<Item = &'a str>,
        reserved: impl IntoIterator<Item = String>,
    ) -> Self {
        let conflicting: BTreeSet<_> = conflicting.into_iter().collect();
        let reserved = reserved
            .into_iter()
            .chain(conflicting.iter().map(|name| (*name).to_owned()))
            .collect();
        Self {
            conflicting,
            reserved,
        }
    }

    pub fn rename_if_conflicting(
        &mut self,
        name: &str,
        replacement: impl Fn(usize) -> String,
    ) -> Option<String> {
        if !self.conflicting.contains(name) {
            return None;
        }
        let mut suffix = 0;
        loop {
            let candidate = replacement(suffix);
            if !self.reserved.contains(&candidate) {
                self.reserved.insert(candidate.clone());
                return Some(candidate);
            }
            suffix += 1;
        }
    }
}

/// Select omitted arguments left to right in a fresh declaration scope.
/// Explicit values are already resolved by the caller's outer scope; defaults
/// may refer only to slots that have been selected before them.
///
/// # Errors
///
/// Returns the first error from `slots` or `select_default`.
pub fn bind_application<'a, D, V, E>(
    slots: impl IntoIterator<Item = Result<(&'a str, D), E>>,
    supplied: impl IntoIterator<Item = V>,
    mut select_default: impl FnMut(&str, D, &BTreeMap<String, V>) -> Result<V, E>,
) -> Result<BTreeMap<String, V>, E> {
    let mut bindings = BTreeMap::new();
    let mut supplied = supplied.into_iter();
    for slot in slots {
        let (name, default) = slot?;
        let selected = match supplied.next() {
            Some(argument) => argument,
            None => select_default(name, default, &bindings)?,
        };
        bindings.insert(name.to_owned(), selected);
    }
    Ok(bindings)
}

/// Fill the defaulted suffix of a nominal application. A missing required
/// slot ends the prefix; selecting that slot is not part of declaration
/// projection. Defaults see explicit and previously defaulted owner slots.
///
/// # Errors
/// Returns the producer's error if a default cannot be projected.
pub fn extend_application_defaults<V: Clone, E>(
    declaration: &Generics,
    arguments: &mut Vec<V>,
    outer: &BTreeMap<String, V>,
    mut project: impl FnMut(&Type, &BTreeMap<String, V>) -> Result<V, E>,
) -> Result<(), E> {
    let slots = type_parameters(declaration);
    let mut defaults = type_parameters(declaration)
        .skip(arguments.len())
        .map_while(|parameter| Some((parameter.name, parameter.default?)))
        .peekable();
    if defaults.peek().is_none() {
        return Ok(());
    }
    let mut selected = outer.clone();
    selected.extend(
        slots
            .zip(arguments.iter())
            .map(|(slot, argument)| (slot.name.to_owned(), argument.clone())),
    );
    while let Some((name, default)) = defaults.next() {
        let argument = project(default, &selected)?;
        if defaults.peek().is_some() {
            selected.insert(name.to_owned(), argument.clone());
        }
        arguments.push(argument);
    }
    Ok(())
}

/// Read the type in each positional argument without confusing a lifetime,
/// const, or inferred argument with a type. A lifetime-aware consumer can
/// select the type entries; a type-only format must reject missing entries.
pub fn positional_types(args: &[GenericArg]) -> impl ExactSizeIterator<Item = Option<&Type>> {
    args.iter().map(|argument| match argument {
        GenericArg::Type(ty) => Some(ty),
        _ => None,
    })
}

/// Read only the type slots of a Rustdoc application, preserving their order.
pub fn path_type_arguments(path: &Path) -> impl Iterator<Item = &Type> {
    let args = match path.args.as_deref() {
        Some(GenericArgs::AngleBracketed { args, .. }) => args.as_slice(),
        _ => &[],
    };
    positional_types(args).flatten()
}

/// Relate an impl binder to an owner slot by position, not by matching their
/// spellings. The caller must have resolved the nominal owner first.
pub fn positional_binders<'a>(
    owner: impl IntoIterator<Item = &'a str>,
    arguments: impl IntoIterator<Item = &'a Type>,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    owner
        .into_iter()
        .zip(arguments)
        .filter_map(|(owner, ty)| match ty {
            Type::Generic(binder) => Some((binder.as_str(), owner)),
            _ => None,
        })
}

pub struct InterfaceParameter<B> {
    pub name: String,
    pub bounds: Vec<B>,
}

/// A binder collector for formats that cannot express defaults, synthetic
/// parameters, owner lifetimes, or conjunctive bounds. Project bounds with the
/// caller's own type model and native identity resolution.
///
/// # Errors
///
/// Returns an error for an unrepresentable parameter or bound, or propagates
/// the error from `project_bounds`.
pub fn interface_parameters<B: PartialEq>(
    generics: &Generics,
    callable: bool,
    mut project_bounds: impl FnMut(&[GenericBound]) -> Result<Vec<B>, String>,
    callback_gap: impl Fn(&[GenericBound]) -> Option<String>,
) -> Result<Vec<InterfaceParameter<B>>, String> {
    let mut projected = Vec::new();
    for parameter in &generics.params {
        match &parameter.kind {
            GenericParamDefKind::Type {
                bounds,
                default,
                is_synthetic,
            } => {
                if *is_synthetic || default.is_some() {
                    return Err(callback_gap(bounds).unwrap_or_else(|| {
                        format!("default or synthetic Rust generic `{}`", parameter.name)
                    }));
                }
                projected.push(InterfaceParameter {
                    name: parameter.name.clone(),
                    bounds: project_bounds(bounds)?,
                });
            }
            GenericParamDefKind::Lifetime { outlives } if callable && outlives.is_empty() => {}
            GenericParamDefKind::Lifetime { .. } => {
                return Err(format!(
                    "unrepresentable lifetime parameter `{}`",
                    parameter.name
                ));
            }
            GenericParamDefKind::Const { .. } => {
                return Err(format!(
                    "unrepresentable const generic `{}`",
                    parameter.name
                ));
            }
        }
    }
    for predicate in &generics.where_predicates {
        let (name, bounds) = crate::bounds::plain_interface_predicate(predicate)?;
        let Some(parameter) = projected
            .iter_mut()
            .find(|parameter| parameter.name == name)
        else {
            return Err(format!("where predicate on nonlocal generic `{name}`"));
        };
        for bound in project_bounds(bounds)? {
            if !parameter.bounds.contains(&bound) {
                parameter.bounds.push(bound);
            }
        }
    }
    if let Some(parameter) = projected
        .iter()
        .find(|parameter| parameter.bounds.len() > 1)
    {
        return Err(format!(
            "multiple bounds for `{}` have no lossless interface spelling",
            parameter.name
        ));
    }
    Ok(projected)
}

/// A flat owner can advertise an inherent member only when the implementation
/// covers every owner application and has no additional bound. Reject a partial
/// or conditional implementation rather than widening the member's domain.
///
/// # Errors
///
/// Returns an error if the implementation does not cover the entire owner
/// domain or its generic parameters cannot be projected.
pub fn interface_impl_renames<'a, B: PartialEq + 'a>(
    id: Id,
    owners: impl Iterator<Item = (&'a str, &'a [B])> + Clone,
    implementation: &Impl,
    project_parameters: impl FnOnce(&Generics) -> Result<Vec<InterfaceParameter<B>>, String>,
    rename_bound: impl Fn(&mut B, &BTreeMap<String, String>),
) -> Result<BTreeMap<String, String>, String> {
    let Type::ResolvedPath(target) = &implementation.for_ else {
        return Err("inherent impl has a non-nominal receiver".into());
    };
    if target.id != id || implementation.is_negative || implementation.is_unsafe {
        return Err("inherent impl is not owned by the projected struct".into());
    }
    let arguments = match target.args.as_deref() {
        None => &[][..],
        Some(GenericArgs::AngleBracketed { args, constraints }) if constraints.is_empty() => args,
        _ => return Err("unsupported inherent impl receiver arguments".into()),
    };
    let mut parameters = project_parameters(&implementation.generics)
        .map_err(|reason| format!("unsupported inherent impl constraints: {reason}"))?;
    let owner_count = owners.clone().count();
    if arguments.len() != owner_count || parameters.len() != owner_count {
        return Err("inherent impl does not cover every owner type argument".into());
    }
    let applied = arguments
        .iter()
        .zip(owners)
        .map(|(argument, (owner, bounds))| match argument {
            GenericArg::Type(Type::Generic(binder)) => Ok((binder, owner, bounds)),
            _ => Err("specialized inherent impl is not represented"),
        });
    let mut names = BTreeMap::new();
    for slot in applied.clone() {
        let (binder, owner, _) = slot?;
        if names.insert(binder.clone(), owner.to_owned()).is_some() {
            return Err("inherent impl restricts owner type arguments".into());
        }
    }
    for slot in applied {
        let (binder, _, owner_bounds) = slot?;
        let Some(parameter) = parameters.iter_mut().find(|param| &param.name == binder) else {
            return Err("inherent impl restricts owner type arguments".into());
        };
        for bound in &mut parameter.bounds {
            rename_bound(bound, &names);
            if !owner_bounds.contains(bound) {
                return Err(
                    "conditional inherent impl adds bounds not present on the owner".into(),
                );
            }
        }
    }
    names.retain(|source, target| source != target);
    Ok(names)
}

/// Check for a Rustdoc binder occurrence in a type from the same scope. A
/// resolved path with a coincidentally equal spelling is never a binder.
#[must_use]
pub fn type_mentions_generic(ty: &Type, generic: &str) -> bool {
    match ty {
        Type::Generic(name) => name == generic,
        Type::ResolvedPath(path) => path
            .args
            .as_deref()
            .is_some_and(|arguments| generic_args_mention(arguments, generic)),
        Type::QualifiedPath {
            args,
            self_type,
            trait_,
            ..
        } => {
            type_mentions_generic(self_type, generic)
                || args
                    .as_deref()
                    .is_some_and(|args| generic_args_mention(args, generic))
                || trait_
                    .as_ref()
                    .and_then(|path| path.args.as_deref())
                    .is_some_and(|args| generic_args_mention(args, generic))
        }
        Type::DynTrait(object) => object.traits.iter().any(|bound| {
            bound
                .trait_
                .args
                .as_deref()
                .is_some_and(|arguments| generic_args_mention(arguments, generic))
        }),
        Type::BorrowedRef { type_, .. }
        | Type::RawPointer { type_, .. }
        | Type::Slice(type_)
        | Type::Array { type_, .. }
        | Type::Pat { type_, .. } => type_mentions_generic(type_, generic),
        Type::Tuple(types) => types
            .iter()
            .any(|item| type_mentions_generic(item, generic)),
        _ => false,
    }
}
fn generic_args_mention(arguments: &GenericArgs, generic: &str) -> bool {
    match arguments {
        GenericArgs::AngleBracketed { args, constraints } => {
            args.iter().any(|argument| {
                matches!(argument, GenericArg::Type(ty) if type_mentions_generic(ty, generic))
            }) || constraints.iter().any(|constraint| match &constraint.binding {
                AssocItemConstraintKind::Equality(Term::Type(ty)) => {
                    type_mentions_generic(ty, generic)
                }
                AssocItemConstraintKind::Constraint(bounds) => bounds
                    .iter()
                    .any(|bound| generic_bound_mentions(bound, generic)),
                AssocItemConstraintKind::Equality(Term::Constant(_)) => false,
            })
        }
        GenericArgs::Parenthesized { inputs, output } => {
            inputs
                .iter()
                .any(|input| type_mentions_generic(input, generic))
                || output
                    .as_ref()
                    .is_some_and(|output| type_mentions_generic(output, generic))
        }
        GenericArgs::ReturnTypeNotation => false,
    }
}

/// Look for a type parameter in trait arguments and associated constraints.
/// The predicate's subject and declaration-local binder scope belong to the caller.
#[must_use]
pub fn generic_bound_mentions(bound: &GenericBound, generic: &str) -> bool {
    matches!(
        bound,
        GenericBound::TraitBound { trait_, .. }
            if trait_
                .args
                .as_deref()
                .is_some_and(|arguments| generic_args_mention(arguments, generic))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependent_defaults_follow_the_selected_preceding_slot() {
        for (supplied, expected) in [(None, "String"), (Some("bool"), "bool")] {
            let selected = bind_application(
                [Ok(("T", None)), Ok(("U", Some("T")))],
                supplied,
                |_, default, previous| match default {
                    None => Ok("String"),
                    Some(name) => previous.get(name).copied().ok_or("unbound default"),
                },
            )
            .unwrap();
            assert_eq!(
                selected,
                BTreeMap::from([("T".into(), expected), ("U".into(), expected)])
            );
        }
    }

    #[test]
    fn nominal_defaults_keep_applied_slots_in_order() {
        let ty = |name: &str, default| GenericParamDef {
            name: name.into(),
            kind: GenericParamDefKind::Type {
                bounds: Vec::new(),
                default,
                is_synthetic: false,
            },
        };
        let declaration = Generics {
            params: vec![
                ty("T", None),
                ty("U", Some(Type::Generic("T".into()))),
                ty("V", Some(Type::Generic("U".into()))),
            ],
            where_predicates: Vec::new(),
        };
        let project = |default: &Type, selected: &BTreeMap<String, &'static str>| match default {
            Type::Generic(name) => selected.get(name).copied().ok_or("unbound default"),
            _ => Err("expected a dependent default"),
        };
        let outer = BTreeMap::from([("T".into(), "outer")]);
        let mut explicit = vec!["u8", "bool"];
        extend_application_defaults(&declaration, &mut explicit, &outer, project).unwrap();
        assert_eq!(explicit, ["u8", "bool", "bool"]);

        let mut prefix = vec!["u8"];
        extend_application_defaults(&declaration, &mut prefix, &outer, project).unwrap();
        assert_eq!(prefix, ["u8", "u8", "u8"]);

        let mut unsupplied = Vec::new();
        extend_application_defaults(&declaration, &mut unsupplied, &outer, project).unwrap();
        assert_eq!(unsupplied, Vec::<&str>::new());
    }

    #[test]
    fn visible_names_do_not_change_the_scope_of_the_selected_binder() {
        let mut scope = BinderScope::new(["T"], ["U".to_owned()]);
        let replacement = |suffix| {
            if suffix == 0 {
                "U".to_owned()
            } else {
                format!("U{suffix}")
            }
        };
        assert_eq!(
            scope.rename_if_conflicting("T", replacement).as_deref(),
            Some("U1")
        );
        assert_eq!(scope.rename_if_conflicting("V", replacement), None);

        let nominal = Type::ResolvedPath(Path {
            path: "T".into(),
            id: Id(0),
            args: None,
        });
        assert!(!type_mentions_generic(&nominal, "T"));
        assert!(type_mentions_generic(
            &Type::Tuple(vec![Type::Generic("T".into())]),
            "T"
        ));
    }
}
