//! One native-input plan for source callback signatures, checking and lowering.
use std::borrow::Cow;
use std::collections::BTreeMap;

use rustdoc_types::{ItemEnum, Trait, Type};
use serde::{Deserialize, Serialize};
use terrane_ir_interop::futures::{Awaitable, Boundary};
use terrane_ir_interop::loans::{Reference, ReferenceTarget};
use terrane_ir_interop::public_bindings::{bind_alias_application, expand_output_alias};
use terrane_ir_interop::views::type_contains_lifetime_argument;

use super::future_probes::DocumentProofs;
use super::{HashMap, Id, Item, ItemSummary, ProjectedInterface, ProjectedType, Receiver};

/// The native loan and the invocation's source borrow need not coincide:
/// an ordinary blanket adapter can pass a snapshot to a by-value callable.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
enum Access {
    Value,
    Snapshot { mutable: bool },
    Borrow { mutable: bool, view: bool },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedCallbackInput {
    pub ty: ProjectedType,
    pub rust_type: String,
    access: Access,
    pub(crate) has_lifetime: bool,
}

// A borrowed view and borrowed owned storage can have the same Terrane type.
// Preserve just this distinction through alias applications, including `Id<str>`.
fn callback_view(
    reference: Reference<'_>,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    bindings: &BTreeMap<String, bool>,
) -> Result<bool, String> {
    let (target, bindings) = expand_output_alias(
        reference.target,
        index,
        paths,
        Cow::Borrowed(bindings),
        |path, alias, scope| {
            bind_alias_application(
                &alias.generics.params,
                terrane_ir_interop::binders::path_type_arguments(path),
                scope,
                |target, scope| {
                    callback_view(
                        Reference {
                            target,
                            ..reference
                        },
                        index,
                        paths,
                        scope,
                    )
                },
            )
        },
    )?;
    if let Type::Generic(name) = target {
        return Ok(bindings.get(name).copied().unwrap_or(false));
    }
    Ok(!matches!(
        Reference {
            target,
            ..reference
        }
        .target_kind(),
        ReferenceTarget::Other
    ))
}

impl ProjectedCallbackInput {
    pub(super) fn native(
        ty: ProjectedType,
        rust_type: String,
        input: &Type,
        preserve_loans: bool,
        index: &HashMap<Id, Item>,
        paths: &HashMap<Id, ItemSummary>,
    ) -> Result<Self, String> {
        let reference = Reference::direct(input);
        let access = match reference {
            Some(reference) if preserve_loans => Access::Borrow {
                mutable: reference.loan.mutable,
                view: if matches!(ty, ProjectedType::String | ProjectedType::Bytes) {
                    callback_view(reference, index, paths, &BTreeMap::new())?
                } else {
                    !matches!(reference.target_kind(), ReferenceTarget::Other)
                },
            },
            Some(reference) => Access::Snapshot {
                mutable: reference.loan.mutable,
            },
            None => Access::Value,
        };
        let has_lifetime = reference.is_some_and(|reference| reference.loan.lifetime.is_some())
            || type_contains_lifetime_argument(input);
        let mut input = Self {
            ty,
            rust_type,
            access,
            has_lifetime,
        };
        input.normalize();
        Ok(input)
    }

    pub(crate) fn source(ty: ProjectedType, borrow: Option<bool>) -> Self {
        let access = borrow.map_or(Access::Value, |mutable| Access::Borrow {
            mutable,
            view: false,
        });
        let mut rust_type = ty.rust_type();
        if let Some(mutable) = borrow {
            rust_type.insert_str(0, if mutable { "&mut " } else { "&" });
        }
        let mut input = Self {
            ty,
            rust_type,
            access,
            has_lifetime: false,
        };
        input.normalize();
        input
    }

    pub(crate) fn specialized(&self, ty: ProjectedType, rust_type: String) -> Self {
        let mut input = Self {
            ty,
            rust_type,
            access: self.access,
            has_lifetime: self.has_lifetime,
        };
        input.normalize();
        input
    }

    pub(crate) fn lend(&mut self, mutable: bool) {
        self.access = Access::Borrow {
            mutable,
            view: false,
        };
        self.rust_type = format!(
            "&{}{}",
            if mutable { "mut " } else { "" },
            self.ty.rust_type()
        );
        self.normalize();
    }

    pub(crate) fn borrow(&self) -> Option<bool> {
        match self.access {
            Access::Borrow { mutable, .. } => Some(mutable),
            _ => None,
        }
    }

    pub(crate) fn native_reference(&self) -> bool {
        !matches!(self.access, Access::Value)
    }

    pub(crate) fn native_mutable(&self) -> bool {
        matches!(
            self.access,
            Access::Borrow { mutable: true, .. } | Access::Snapshot { mutable: true }
        )
    }

    /// Check the current payload, not the open template: specialization may
    /// introduce a conversion. Text and byte slices never alias owned storage.
    pub(crate) fn identity_borrow(&self) -> bool {
        matches!(self.access, Access::Borrow { view: false, .. })
            && (matches!(self.ty, ProjectedType::Generic(_))
                || self.ty.has_identity_representation())
    }

    /// Mutable loans use the native scalar width, never an adaptive snapshot.
    pub(crate) fn normalize(&mut self) {
        self.has_lifetime |= matches!(&self.ty,
            ProjectedType::InvocationScoped { lifetimes, .. } if !lifetimes.is_empty())
            || matches!(
                self.ty,
                ProjectedType::Reference {
                    lifetime: Some(_),
                    ..
                }
            );
        if self.borrow() != Some(true) {
            return;
        }
        match &mut self.ty {
            ProjectedType::Int => self.ty = ProjectedType::FixedInt("i64".to_owned()),
            ProjectedType::RustInt(name)
                if crate::ScalarType::ALL
                    .iter()
                    .any(|scalar| scalar.rust_type() == Some(name.as_str())) =>
            {
                self.ty = ProjectedType::FixedInt(std::mem::take(name));
            }
            _ => {}
        }
    }
}

pub(super) fn validate_native_input(input: &ProjectedType) -> Result<(), String> {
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
    if super::functions::contains_owned_callback(input) {
        return Err("native callback inputs cannot contain owning callback carriers".to_owned());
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
                "native callback interface method `{}` requires a provably owned `Send + 'static` future",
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
    let (Some(proofs), Some(Type::ResolvedPath(owner))) = (future_proofs, &function.sig.output)
    else {
        return false;
    };
    // Reuse the existing method projection evidence. Awaitability alone does not
    // prove that a converted future can leave the native receiver's lock scope.
    let boundary = Boundary::classify_with(
        function,
        index,
        paths,
        Some(&declaration.generics),
        |path, expected| proofs.prove(path, expected),
    );
    let Some(Awaitable::Concrete(future)) = boundary.awaitable else {
        return false;
    };
    proofs.prove_owned_send(owner, &future)
}
