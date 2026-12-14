//! Resolve caller identities against the producer's callable index.
use terrane_interface_ir::native::BindingError;

use super::{
    ProjectedFunction, Projection,
    checked_calls::{BoundNativeCall, CallSlot},
    projected_owner_path_matches,
};

pub(crate) type BoundOperation<'a> = Result<Option<BoundNativeCall<'a>>, BindingError>;

/// Non-invocation consumers can query verified ABI metadata without surfacing
/// a diagnostic; the call checker reports binding errors at the invocation.
pub(crate) fn bound_operation(binding: BoundOperation<'_>) -> Option<&ProjectedFunction> {
    binding.ok().flatten().and_then(BoundNativeCall::projected)
}

impl Projection {
    pub(crate) fn bind_native_function(&self, namespace: &str, name: &str) -> BoundOperation<'_> {
        if let [item] = self.checked_calls.item_slots(namespace, name)
            && let Some(slot) = &item.free
        {
            return self
                .checked_calls
                .bind_slot(self.resolved_build_id(), namespace, None, name, slot)
                .map(Some);
        }
        if self
            .checked_calls
            .free_declaration(namespace, name)
            .is_some()
        {
            return Err(BindingError::Missing);
        }
        Ok(None)
    }

    pub(crate) fn bind_native_constructor(
        &self,
        namespace: &str,
        owner: &str,
    ) -> BoundOperation<'_> {
        let [item] = self.checked_calls.item_slots(namespace, owner) else {
            return Ok(None);
        };
        item.constructor
            .as_ref()
            .map(|slot| {
                self.checked_calls.bind_slot(
                    self.resolved_build_id(),
                    namespace,
                    Some(owner),
                    "construct",
                    slot,
                )
            })
            .transpose()
    }

    pub(crate) fn bind_native_method(
        &self,
        namespace: &str,
        owner: &str,
        native_projection: Option<&str>,
        name: &str,
        is_static: bool,
        is_unsafe: bool,
    ) -> BoundOperation<'_> {
        self.native_method_slot(
            namespace,
            owner,
            native_projection,
            name,
            is_static,
            is_unsafe,
        )
        .map(|slot| {
            self.checked_calls.bind_slot(
                self.resolved_build_id(),
                namespace,
                Some(owner),
                name,
                slot,
            )
        })
        .transpose()
    }

    /// Declaration lookup must not require a working binding. Only invocation
    /// validates the selected implementation and reports errors at the call.
    pub(crate) fn native_method_slot(
        &self,
        namespace: &str,
        owner: &str,
        native_projection: Option<&str>,
        name: &str,
        is_static: bool,
        is_unsafe: bool,
    ) -> Option<&CallSlot> {
        let items = self.checked_calls.item_slots(namespace, owner);
        let item = if let Some(native) = native_projection {
            items
                .iter()
                .find(|item| item.nominal_rust_path.as_deref() == Some(native))
                .or_else(|| {
                    let canonical = self.canonical_native_type(native);
                    items.iter().find(|item| {
                        item.nominal_rust_path
                            .as_deref()
                            .is_some_and(|path| self.canonical_native_type(path) == canonical)
                    })
                })
                .or_else(|| {
                    let base = constructor_path(native);
                    let canonical_base = self.canonical_native_type(base);
                    let unqualified = Self::unqualified_rust_type(native);
                    items.iter().find(|item| {
                        item.nominal_rust_path.as_deref().is_some_and(|path| {
                            constructor_path(path) == base
                                || Self::unqualified_rust_type(path) == unqualified
                                || projected_owner_path_matches(
                                    &self.canonical_native_type(path),
                                    &canonical_base,
                                )
                                || self.native_alias_constructor_matches(path, native)
                        })
                    })
                })
        } else if let [item] = items {
            Some(item)
        } else {
            None
        };
        let item = item?;
        item.members.get(name)?.iter().find(|slot| {
            slot.is_static == is_static && slot.is_unsafe == is_unsafe
                && native_projection.is_none_or(|owner_path| {
                    slot.native_owner.as_deref().is_none_or(|native_owner| {
                        let native_owner = constructor_path(native_owner);
                        let owner_path = constructor_path(owner_path);
                        Self::unqualified_rust_type(native_owner) == Self::unqualified_rust_type(owner_path)
                            || crate::rust_ir::rust_type_constructors_match(
                                &self.canonical_native_type(native_owner), &self.canonical_native_type(owner_path),
                            )
                            || self.native_alias_constructor_matches(native_owner, owner_path)
                            // An explicitly qualified operation may forward to a different native owner.
                            || (slot.has_explicit_path && item.nominal_rust_path.as_deref().is_some_and(|path| {
                                !crate::rust_ir::rust_type_constructors_match(
                                    &self.canonical_native_type(native_owner), &self.canonical_native_type(path),
                                )
                            }))
                    })
                })
        })
    }
}

fn constructor_path(path: &str) -> &str {
    path.split_once('<').map_or(path, |(base, _)| base)
}
