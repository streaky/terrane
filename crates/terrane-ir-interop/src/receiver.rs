//! Ownership of a Rust method's explicit `self` argument. Absence of this
//! argument is handled by the declaration owner (free or associated function).
use rustdoc_types::{GenericArg, GenericArgs, Id, ItemSummary, Type};
use std::collections::HashMap;

/// Rustdoc lists an explicit `self` before ordinary parameters. In an
/// associated declaration its absence means a static function, even when
/// `Self` occurs in an ordinary parameter or the return type.
#[must_use]
pub fn split_self(inputs: &[(String, Type)]) -> (Option<&Type>, &[(String, Type)]) {
    match inputs.split_first() {
        Some(((name, ty), parameters)) if name == "self" => (Some(ty), parameters),
        _ => (None, inputs),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeReceiver<'a> {
    Consuming,
    Borrowed {
        mutable: bool,
        lifetime: Option<&'a str>,
    },
    Boxed,
}

/// The lifetime on a borrowed receiver is evidence for the caller's lender
/// check, not a claim that a particular return value may escape.
#[must_use]
pub fn classify<'a>(
    ty: &'a Type,
    paths: &HashMap<Id, ItemSummary, impl std::hash::BuildHasher>,
) -> Option<NativeReceiver<'a>> {
    let is_self = |ty: &Type| matches!(ty, Type::Generic(name) if name == "Self");
    match ty {
        ty if is_self(ty) => Some(NativeReceiver::Consuming),
        Type::BorrowedRef { lifetime, is_mutable, type_ } if is_self(type_) => Some(NativeReceiver::Borrowed { mutable: *is_mutable, lifetime: lifetime.as_deref() }),
        Type::ResolvedPath(path) if paths.get(&path.id).is_some_and(|item| matches!(item.path.as_slice(), [root, module, name] if (root == "std" || root == "alloc") && module == "boxed" && name == "Box"))
            && matches!(path.args.as_deref(), Some(GenericArgs::AngleBracketed { args, .. }) if matches!(args.as_slice(), [GenericArg::Type(inner)] if is_self(inner))) => Some(NativeReceiver::Boxed),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustdoc_types::{ItemKind, Path};

    #[test]
    fn self_ownership_and_loan_identity_survive() {
        let paths = HashMap::new();
        let own = Type::Generic("Self".into());
        assert_eq!(classify(&own, &paths), Some(NativeReceiver::Consuming));
        for mutable in [false, true] {
            let borrowed = Type::BorrowedRef {
                lifetime: Some("'r".into()),
                is_mutable: mutable,
                type_: Box::new(own.clone()),
            };
            assert_eq!(
                classify(&borrowed, &paths),
                Some(NativeReceiver::Borrowed {
                    mutable,
                    lifetime: Some("'r")
                })
            );
        }
        assert_eq!(classify(&Type::Primitive("str".into()), &paths), None);
    }

    #[test]
    fn boxed_receiver_requires_standard_box_of_self() {
        let boxed = |inner: &str| {
            Type::ResolvedPath(Path {
                path: "Alias".into(),
                id: Id(8),
                args: Some(Box::new(GenericArgs::AngleBracketed {
                    args: vec![GenericArg::Type(Type::Generic(inner.into()))],
                    constraints: vec![],
                })),
            })
        };
        for root in ["std", "alloc", "application"] {
            let paths = HashMap::from([(
                Id(8),
                ItemSummary {
                    crate_id: 1,
                    path: [root, "boxed", "Box"].map(str::to_owned).into(),
                    kind: ItemKind::Struct,
                },
            )]);
            assert_eq!(
                classify(&boxed("Self"), &paths),
                (root != "application").then_some(NativeReceiver::Boxed)
            );
            assert_eq!(classify(&boxed("T"), &paths), None);
        }
    }
}
