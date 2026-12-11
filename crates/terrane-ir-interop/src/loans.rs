//! Native reference views and the lifetime evidence carried by callable signatures.
use std::collections::BTreeSet;
use std::convert::Infallible;

use rustdoc_types::{
    FunctionSignature, GenericArg, GenericArgs, GenericParamDefKind, Generics, Type,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Loan<'a> {
    pub lifetime: Option<&'a str>,
    pub mutable: bool,
}

impl<'a> Loan<'a> {
    /// Keep elided loans distinct from owned inputs in compiler metadata.
    #[must_use]
    pub fn projected_lifetime(self) -> &'a str {
        self.lifetime.unwrap_or("'_")
    }

    #[must_use]
    pub fn is_static(self) -> bool {
        self.lifetime == Some("'static")
    }

    fn named_lifetime(self) -> Option<&'a str> {
        self.lifetime.filter(|name| *name != "'_")
    }

    /// Test whether an already-selected input can supply the result loan.
    #[must_use]
    pub fn lends(self, result: Self) -> bool {
        (!result.mutable || self.mutable)
            && result
                .named_lifetime()
                .is_none_or(|name| self.named_lifetime() == Some(name))
    }
}

/// The native referent, independent of the loan's mutability. In particular,
/// `[u8]` is a byte range, not a sequence conversion at a borrowed output.
#[derive(Clone, Copy)]
pub enum ReferenceTarget<'a> {
    Text,
    Bytes,
    Slice(&'a Type),
    Other,
}

impl<'a> ReferenceTarget<'a> {
    fn classify(ty: &'a Type) -> Self {
        match ty {
            Type::Primitive(name) if name == "str" => Self::Text,
            Type::Slice(element) => {
                if matches!(element.as_ref(), Type::Primitive(name) if name == "u8") {
                    Self::Bytes
                } else {
                    Self::Slice(element)
                }
            }
            _ => Self::Other,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Reference<'a> {
    pub loan: Loan<'a>,
    pub target: &'a Type,
}

impl<'a> Reference<'a> {
    #[must_use]
    pub fn direct(ty: &'a Type) -> Option<Self> {
        let Type::BorrowedRef {
            lifetime,
            is_mutable,
            type_,
        } = ty
        else {
            return None;
        };
        Some(Self {
            target: type_,
            loan: Loan {
                lifetime: lifetime.as_deref(),
                mutable: *is_mutable,
            },
        })
    }

    #[must_use]
    pub fn target_kind(self) -> ReferenceTarget<'a> {
        ReferenceTarget::classify(self.target)
    }

    #[must_use]
    pub fn shared_slice(self) -> Option<&'a Type> {
        match self.target {
            Type::Slice(element) if !self.loan.mutable => Some(element),
            _ => None,
        }
    }

    /// `&str` and `&String` are different native inputs even if both expose text.
    /// Unresolved or cyclic aliases do not establish a text referent.
    pub fn is_shared_text_after_aliases(
        self,
        mut resolve_alias: impl FnMut(&rustdoc_types::Path) -> Option<&'a Type>,
    ) -> bool {
        if self.loan.mutable {
            return false;
        }
        let mut target = self.target;
        let mut visited = BTreeSet::new();
        while let Type::ResolvedPath(path) = target {
            if !visited.insert(path.id) {
                return false;
            }
            let Some(expanded) = resolve_alias(path) else {
                return false;
            };
            target = expanded;
        }
        matches!(target, Type::Primitive(name) if name == "str")
    }
}

/// Detect escaping structural references without treating references in a
/// separate callable type as outer signature loans.
#[must_use]
pub fn contains_reference(ty: &Type) -> bool {
    match try_contains_reference(ty, &mut |_| Ok::<_, Infallible>(None)) {
        Ok(contains) => contains,
        Err(never) => match never {},
    }
}

/// Like [`contains_reference`], with a caller-supplied view of alias paths and
/// generic substitutions. An unresolved path is traversed structurally.
///
/// # Errors
///
/// Returns the first error from `resolve`.
pub fn try_contains_reference<E>(
    ty: &Type,
    resolve: &mut impl FnMut(&Type) -> Result<Option<bool>, E>,
) -> Result<bool, E> {
    match ty {
        Type::BorrowedRef { .. } => Ok(true),
        Type::ResolvedPath(path) => {
            if let Some(contains) = resolve(ty)? {
                return Ok(contains);
            }
            if let Some(GenericArgs::AngleBracketed { args, .. }) = path.args.as_deref() {
                for arg in args {
                    if let GenericArg::Type(ty) = arg
                        && try_contains_reference(ty, resolve)?
                    {
                        return Ok(true);
                    }
                }
            }
            Ok(false)
        }
        Type::Tuple(items) => {
            for item in items {
                if try_contains_reference(item, resolve)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        Type::Slice(item)
        | Type::Array { type_: item, .. }
        | Type::Pat { type_: item, .. }
        | Type::RawPointer { type_: item, .. } => try_contains_reference(item, resolve),
        Type::QualifiedPath { self_type, .. } => try_contains_reference(self_type, resolve),
        Type::Generic(_) => Ok(resolve(ty)?.unwrap_or(false)),
        Type::FunctionPointer(_)
        | Type::DynTrait(_)
        | Type::Primitive(_)
        | Type::ImplTrait(_)
        | Type::Infer => Ok(false),
    }
}

/// Projection requires a direct candidate for an ordinary structural result
/// loan. The compiler still resolves aliases and the result's actual lender.
///
/// # Errors
///
/// Returns an error when a structural result loan has no direct input loan.
pub fn require_projected_result_lender(signature: &FunctionSignature) -> Result<(), &'static str> {
    if signature.output.as_ref().is_some_and(contains_reference)
        && !signature
            .inputs
            .iter()
            .any(|(_, ty)| Reference::direct(ty).is_some())
    {
        return Err("borrowed result values require an invocation-scoped lender");
    }
    Ok(())
}

/// The portable interface has no loan identities. An escaping reference can
/// erase its lifetime only when it has a single direct input or receiver loan.
#[derive(Default)]
pub struct ErasedInputLoans<'a> {
    named: BTreeSet<&'a str>,
    seen: bool,
    lender: Option<Loan<'a>>,
}

impl<'a> ErasedInputLoans<'a> {
    /// # Errors
    ///
    /// Returns an error if a named lifetime is outside the callable scope or
    /// shares a constraint with a previously recorded loan.
    pub fn record(
        &mut self,
        loan: Loan<'a>,
        direct: bool,
        scope: Option<&Generics>,
    ) -> Result<(), String> {
        if let Some(name) = loan.named_lifetime() {
            let bound_here = scope.is_some_and(|generics| {
                generics.params.iter().any(|param| {
                    param.name == name && matches!(param.kind, GenericParamDefKind::Lifetime { .. })
                })
            });
            if !bound_here {
                return Err(format!(
                    "input lifetime `{name}` is not an erasable callable lifetime"
                ));
            }
            if !self.named.insert(name) {
                return Err(format!(
                    "shared lifetime constraint `{name}` cannot be represented"
                ));
            }
        }
        self.lender = (!self.seen && direct).then_some(loan);
        self.seen = true;
        Ok(())
    }

    #[must_use]
    pub fn lender(&self) -> Option<Loan<'a>> {
        self.lender
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustdoc_types::{Id, Path};

    #[test]
    fn text_alias_cycles_are_rejected() {
        let first = Type::ResolvedPath(Path {
            path: "A".into(),
            id: Id(0),
            args: None,
        });
        let second = Type::ResolvedPath(Path {
            path: "B".into(),
            id: Id(1),
            args: None,
        });
        let text = Type::Primitive("str".into());
        let reference = Reference {
            target: &first,
            loan: Loan {
                lifetime: None,
                mutable: false,
            },
        };
        assert!(!reference.is_shared_text_after_aliases(|_| Some(&first)));
        assert!(!reference.is_shared_text_after_aliases(|path| {
            Some(if path.id == Id(0) { &second } else { &first })
        }));
        assert!(reference.is_shared_text_after_aliases(|path| {
            Some(if path.id == Id(0) { &second } else { &text })
        }));
    }
}
