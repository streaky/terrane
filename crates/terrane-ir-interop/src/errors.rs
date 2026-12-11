//! Native fallibility and error identities, before the caller chooses its public representation.

use std::collections::HashMap;
use std::hash::BuildHasher;

use rustdoc_types::{GenericArg, Id, ItemKind, ItemSummary, Path, Type};

use crate::standard::{ReturnContainer, StandardOwner, TypeArguments, type_entries};

/// The successful payload and the (possibly implicit) native error are independent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResultParts<'a> {
    pub success: &'a Type,
    pub error: Option<&'a Type>,
}

/// Split only this envelope: success and error types keep their native meanings.
fn result_parts(arguments: TypeArguments<'_>) -> Option<ResultParts<'_>> {
    match arguments {
        TypeArguments::Exact([GenericArg::Type(success), GenericArg::Type(error)]) => {
            Some(ResultParts {
                success,
                error: Some(error),
            })
        }
        TypeArguments::TypeEntries(args) => {
            let mut types = type_entries(args);
            Some(ResultParts {
                success: types.next()?,
                error: types.next(),
            })
        }
        TypeArguments::Exact(_) => None,
    }
}

/// How a native fallible boundary wraps its successful value.
#[derive(Clone, Copy)]
pub enum Placement {
    Direct,
    InsideOption,
}

impl Placement {
    /// The compiler admits a `Result` immediately within a returned `Option`;
    /// it does not search arbitrary success payloads for further error channels.
    ///
    /// # Errors
    ///
    /// Returns an error when the native `Result` has no success type argument.
    pub fn compiler_parts(self, arguments: TypeArguments<'_>) -> Result<ResultParts<'_>, String> {
        result_parts(arguments).ok_or_else(|| {
            match self {
                Self::Direct => "Result has no value type",
                Self::InsideOption => "nested Result has no value type",
            }
            .to_owned()
        })
    }

    #[must_use]
    pub fn optional_depth(self) -> usize {
        usize::from(matches!(self, Self::InsideOption))
    }
}

/// Classify the compiler's immediately returned container by rustdoc identity.
#[must_use]
pub fn compiler_container<'a>(
    ty: &'a Type,
    paths: &HashMap<Id, ItemSummary, impl BuildHasher>,
) -> Option<(ReturnContainer, TypeArguments<'a>)> {
    let Type::ResolvedPath(path) = ty else {
        return None;
    };
    let summary = paths.get(&path.id)?;
    Some((
        ReturnContainer::from_path(summary.path.iter().map(String::as_str))?,
        TypeArguments::TypeEntries(path.args.as_deref()),
    ))
}

/// Return containers are interpreted at the boundary, not installed as native aliases.
#[must_use]
pub fn is_return_container_alias(native: &str) -> bool {
    ReturnContainer::from_path(native.split("::")).is_some()
}

/// Standalone IR recognizes the canonical enum, but does not expand I/O aliases
/// or turn an arbitrarily nested result value into a thrown error.
#[must_use]
pub fn is_interface_result(summary: &ItemSummary) -> bool {
    summary.kind == ItemKind::Enum
        && StandardOwner::from_path(summary.path.iter().map(String::as_str))
            == Some(StandardOwner::Result)
}

/// Split the standalone interface's direct `Result` return into success and error types.
///
/// # Errors
///
/// Returns an error unless the arguments are exactly two positional Rust types.
pub fn interface_parts(arguments: &[GenericArg]) -> Result<(&Type, &Type), String> {
    match result_parts(TypeArguments::Exact(arguments)) {
        Some(ResultParts {
            success,
            error: Some(error),
        }) => Ok((success, error)),
        _ => Err("Rust Result requires success and error type arguments".to_owned()),
    }
}

pub const INTERFACE_RESULT_VALUE_GAP: &str =
    "Rust Result requires a function return boundary, directly or immediately inside Option";

pub const OPAQUE_ERROR: &str = "Error";

/// An anonymous boxed native error is opaque. An expanded standard alias can
/// identify its actual error type; other aliases retain their original identity
/// for the later public-facade check.
#[must_use]
pub fn native_error_identity(
    error: &Type,
    result: &Type,
    expanded: Option<&Type>,
    paths: &HashMap<Id, ItemSummary, impl BuildHasher>,
    resolve: impl Fn(&Path) -> String,
) -> Option<String> {
    if let Some(expanded) = expanded {
        if is_boxed_dynamic_error(expanded, paths, &resolve) {
            return None;
        }
        let identity = error_name(expanded, result, paths, &resolve);
        if std::ptr::eq(expanded, error) || identity.as_deref().is_some_and(is_standard_error_owner)
        {
            return identity;
        }
    }
    error_name(error, result, paths, &resolve)
}

#[must_use]
pub fn is_standard_error_owner(path: &str) -> bool {
    matches!(
        path.trim_start_matches('<').split("::").next(),
        Some("std" | "core" | "alloc")
    )
}

/// Select the canonical public error or keep an opaque failure. A nominal type
/// appearing in signatures is not sufficient evidence that callers can catch it.
#[must_use]
pub fn public_error_override<'a>(
    native: &str,
    canonical: Option<&'a str>,
    represented: bool,
    public: impl FnOnce(&str) -> bool,
    unreachable_owner: impl FnOnce(&str) -> bool,
) -> Option<&'a str> {
    if let Some(canonical) = canonical {
        if public(canonical) {
            (canonical != native).then_some(canonical)
        } else {
            Some(OPAQUE_ERROR)
        }
    } else if (represented && !public(native)) || (!represented && unreachable_owner(native)) {
        Some(OPAQUE_ERROR)
    } else {
        None
    }
}

fn is_boxed_dynamic_error(
    ty: &Type,
    paths: &HashMap<Id, ItemSummary, impl BuildHasher>,
    resolve: &impl Fn(&Path) -> String,
) -> bool {
    let Type::ResolvedPath(path) = ty else {
        return false;
    };
    if !matches!(
        resolve(path).as_str(),
        "alloc::boxed::Box" | "std::boxed::Box"
    ) {
        return false;
    }
    let Some(Type::DynTrait(dynamic)) = type_entries(path.args.as_deref()).next() else {
        return false;
    };
    dynamic.traits.iter().any(|bound| {
        paths.get(&bound.trait_.id).is_some_and(|summary| {
            let [root, module, name] = summary.path.as_slice() else {
                return false;
            };
            matches!(root.as_str(), "core" | "std") && module == "error" && name == "Error"
        })
    })
}

fn error_name(
    error: &Type,
    result: &Type,
    paths: &HashMap<Id, ItemSummary, impl BuildHasher>,
    resolve: &impl Fn(&Path) -> String,
) -> Option<String> {
    let Type::ResolvedPath(path) = error else {
        return None;
    };
    let resolved = resolve(path);
    let error = if paths
        .get(&path.id)
        .is_some_and(|summary| summary.path.len() > 1)
    {
        // A rustdoc path keyed by declaration ID outranks module-relative spelling.
        resolved
    } else {
        most_qualified(resolved, &path.path)
    };
    if error
        .trim_start_matches('<')
        .split("::")
        .next()
        .is_some_and(|owner| {
            !owner.is_empty()
                && owner
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        })
    {
        return Some(error);
    }
    let Type::ResolvedPath(result) = result else {
        return Some(error);
    };
    let alias = most_qualified(resolve(result), &result.path);
    let Some(owner) = alias.strip_suffix("::Result") else {
        return Some(error);
    };
    if StandardOwner::from_path(alias.split("::")) == Some(StandardOwner::Result) {
        Some(error)
    } else {
        Some(format!("{owner}::Error"))
    }
}

fn most_qualified(resolved: String, written: &str) -> String {
    let written = written.replace("crate::", "");
    if resolved.matches("::").count() > written.matches("::").count() {
        resolved
    } else {
        written
    }
}
