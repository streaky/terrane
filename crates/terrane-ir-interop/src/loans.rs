//! Native reference views and the lifetime evidence carried by callable signatures.
use std::collections::BTreeSet;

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
    pub fn shared_slice(self) -> Option<&'a Type> {
        match self.target {
            Type::Slice(element) if !self.loan.mutable => Some(element),
            _ => None,
        }
    }

    #[must_use]
    pub fn is_shared_text(self) -> bool {
        self.is_shared_text_after_aliases(|_| None)
    }

    /// `&str` and `&String` are different native inputs even if both expose text.
    pub fn is_shared_text_after_aliases(
        self,
        mut resolve_alias: impl FnMut(&rustdoc_types::Path) -> Option<&'a Type>,
    ) -> bool {
        if self.loan.mutable {
            return false;
        }
        let mut target = self.target;
        while let Type::ResolvedPath(path) = target {
            let Some(expanded) = resolve_alias(path) else {
                return false;
            };
            target = expanded;
        }
        matches!(target, Type::Primitive(name) if name == "str")
    }
}

/// Detect escaping structural references without treating references in a
/// separate callable type as outer signature loans. Resolve aliases separately.
#[must_use]
pub fn contains_reference(ty: &Type) -> bool {
    match ty {
        Type::BorrowedRef { .. } => true,
        Type::ResolvedPath(path) => {
            matches!(path.args.as_deref(), Some(GenericArgs::AngleBracketed { args, .. })
                if args.iter().any(|arg| matches!(arg, GenericArg::Type(ty) if contains_reference(ty))))
        }
        Type::Tuple(items) => items.iter().any(contains_reference),
        Type::Slice(item)
        | Type::Array { type_: item, .. }
        | Type::Pat { type_: item, .. }
        | Type::RawPointer { type_: item, .. } => contains_reference(item),
        Type::QualifiedPath { self_type, .. } => contains_reference(self_type),
        Type::FunctionPointer(_)
        | Type::DynTrait(_)
        | Type::Generic(_)
        | Type::Primitive(_)
        | Type::ImplTrait(_)
        | Type::Infer => false,
    }
}

/// Projection requires a direct candidate for an ordinary structural result
/// loan. The compiler still resolves aliases and the result's actual lender.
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
