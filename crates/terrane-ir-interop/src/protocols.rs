//! Native endpoint promotion and dereference admission. Neither Rust method
//! names nor a pointer's type arguments alone constitute access evidence.

use rustdoc_types::{Crate, Impl, ItemEnum, ItemKind, Type};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiverMode {
    Shared,
    Mutable,
    Owned,
    Boxed,
    DerefMove(usize),
}

impl ReceiverMode {
    #[must_use]
    pub const fn consumes(self) -> bool {
        matches!(self, Self::Owned | Self::Boxed | Self::DerefMove(_))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndpointResult {
    Optional,
    Boolean,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndpointPromotion {
    IterationStep,
    SendOutcome,
}

/// Sync and async close both establish the owning endpoint contract. Flush
/// keeps its own signature; it is never used to infer send/receive authority.
#[must_use]
pub fn is_endpoint_close(
    name: &str,
    receiver: Option<ReceiverMode>,
    parameter_count: usize,
) -> bool {
    name == "close" && parameter_count == 0 && receiver.is_some_and(ReceiverMode::consumes)
}

/// Call only for an owner with a consuming close. Match the admitted function
/// shape, after alias, fallibility and awaitable resolution in the producer.
#[must_use]
pub fn endpoint_promotion(
    name: &str,
    receiver: Option<ReceiverMode>,
    is_async: bool,
    fallible: bool,
    parameter_count: usize,
    result: EndpointResult,
) -> Option<EndpointPromotion> {
    if !is_async
        || !fallible
        || !matches!(receiver, Some(ReceiverMode::Shared | ReceiverMode::Mutable))
    {
        return None;
    }
    match (name, result) {
        ("next", EndpointResult::Optional) if parameter_count == 0 => {
            Some(EndpointPromotion::IterationStep)
        }
        ("send", EndpointResult::Boolean) if parameter_count == 1 => {
            Some(EndpointPromotion::SendOutcome)
        }
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DerefTrait {
    Shared,
    Mutable,
}

/// Canonical Rustdoc definition IDs, not the spelling in the impl header.
#[must_use]
pub fn deref_trait(document: &Crate, implementation: &Impl) -> Option<DerefTrait> {
    let summary = document.paths.get(&implementation.trait_.as_ref()?.id)?;
    if summary.kind != ItemKind::Trait {
        return None;
    }
    let mut path = summary.path.iter().map(String::as_str);
    match (
        path.next(),
        path.next(),
        path.next(),
        path.next(),
        path.next(),
    ) {
        (Some("core"), Some("ops"), Some("deref"), Some("Deref"), None)
        | (Some("core" | "std"), Some("ops"), Some("Deref"), None, None) => {
            Some(DerefTrait::Shared)
        }
        (Some("core"), Some("ops"), Some("deref"), Some("DerefMut"), None)
        | (Some("core" | "std"), Some("ops"), Some("DerefMut"), None, None) => {
            Some(DerefTrait::Mutable)
        }
        _ => None,
    }
}

/// Read the native associated Target equation. A producer must still establish
/// that this particular impl applies to the concrete owner before forwarding.
pub fn deref_targets<'a>(
    document: &'a Crate,
    implementation: &'a Impl,
) -> impl Iterator<Item = &'a Type> {
    let items = if deref_trait(document, implementation) == Some(DerefTrait::Shared) {
        implementation.items.as_slice()
    } else {
        &[]
    };
    items.iter().filter_map(move |id| {
        let item = document.index.get(id)?;
        match (item.name.as_deref(), &item.inner) {
            (
                Some("Target"),
                ItemEnum::AssocType {
                    type_: Some(target),
                    ..
                },
            ) => Some(target),
            _ => None,
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DerefCapability {
    Mutable = 1 << 0,
    MoveTarget = 1 << 1,
    BoxedTarget = 1 << 2,
    CloneOwner = 1 << 3,
}

/// Access facts for an exact (owner, target) pair. `DerefMut` and call probes
/// alone cannot establish which target is being exposed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DerefAccess(u8);

impl DerefAccess {
    #[must_use]
    pub fn from_evidence(
        exact_target: bool,
        mut proved: impl FnMut(DerefCapability) -> bool,
    ) -> Option<Self> {
        if !exact_target {
            return None;
        }
        let mut access = Self(0);
        for capability in [
            DerefCapability::Mutable,
            DerefCapability::MoveTarget,
            DerefCapability::BoxedTarget,
            DerefCapability::CloneOwner,
        ] {
            if proved(capability) {
                access.0 |= capability as u8;
            }
        }
        Some(access)
    }

    #[must_use]
    pub const fn supports(self, capability: DerefCapability) -> bool {
        self.0 & capability as u8 != 0
    }

    /// Whether the same native call can be forwarded through this owner. The
    /// owner remains an owner even when it lends a shared or mutable target.
    #[must_use]
    pub const fn forward(self, target_receiver: ReceiverMode) -> Option<ReceiverMode> {
        match target_receiver {
            ReceiverMode::Shared => Some(ReceiverMode::Shared),
            ReceiverMode::Mutable if self.supports(DerefCapability::Mutable) => {
                Some(ReceiverMode::Mutable)
            }
            ReceiverMode::Owned if self.supports(DerefCapability::MoveTarget) => {
                Some(ReceiverMode::DerefMove(1))
            }
            ReceiverMode::DerefMove(depth) if self.supports(DerefCapability::MoveTarget) => {
                Some(ReceiverMode::DerefMove(depth + 1))
            }
            ReceiverMode::Boxed if self.supports(DerefCapability::BoxedTarget) => {
                Some(ReceiverMode::Owned)
            }
            _ => None,
        }
    }
}

/// A weak synchronized carrier retains allocation identity, not invocation
/// authority. Classify only resolved native paths.
#[must_use]
pub fn is_sync_weak(path: &str) -> bool {
    matches!(path, "alloc::sync::Weak" | "std::sync::Weak")
}

/// Keep implementation-only shared-owner modules out of projected identities.
pub fn normalize_shared_owner_path(path: &mut String) {
    let Some((root, remainder)) = path.split_once("::") else {
        return;
    };
    if !matches!(root, "alloc" | "std") {
        return;
    }
    let Some((module, item)) = remainder
        .strip_prefix("rcs::")
        .and_then(|path| path.split_once("::"))
    else {
        return;
    };
    let owner = item.split([':', '<']).next().unwrap_or(item);
    let public = match (module, owner) {
        ("arc", "Arc" | "Weak") => "sync",
        ("rc", "Rc" | "Weak") => "rc",
        _ => return,
    };
    let start = root.len() + 2;
    let end = start + "rcs::".len() + module.len();
    path.replace_range(start..end, public);
}

/// Open substitutions are only admitted when the producer is preserving an
/// alias's native recipe. Non-static dyn lifetimes cannot be published as a
/// closed weak carrier.
#[must_use]
pub fn admits_weak_pointee(
    alias_identity: bool,
    open_substitution: bool,
    lifetime: Option<&str>,
) -> bool {
    (alias_identity || !open_substitution) && lifetime.is_none_or(|lifetime| lifetime == "'static")
}

/// Weak is cloneable regardless of thread markers. Either explicit marker on
/// its own is insufficient for Send and Sync of the handle.
#[must_use]
pub fn weak_is_thread_safe(mut has_marker_path: impl FnMut([&str; 3]) -> bool) -> bool {
    ["Send", "Sync"].into_iter().all(|marker| {
        ["core", "std"]
            .into_iter()
            .any(|root| has_marker_path([root, "marker", marker]))
    })
}
