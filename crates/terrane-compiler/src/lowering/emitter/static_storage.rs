use std::fmt;

use super::Emitter;
use crate::semantics::{
    DescriptorContract, EffectiveObjectField, ObjectIdentity, StaticAccess, StaticLayout,
    StaticSlotId, ValueType,
};

#[derive(Clone, Copy)]
pub(super) struct ClassContext<'a> {
    pub(super) object: &'a DescriptorContract,
    pub(super) layout: StaticLayout,
}

#[derive(Clone, Copy)]
pub(super) struct StaticStorage<'a> {
    pub(super) symbol: &'a str,
    pub(super) source: EffectiveObjectField<'a>,
}

impl StaticStorage<'_> {
    pub(super) fn replaces_handle(self) -> bool {
        matches!(self.source.value_type, ValueType::Object(_))
    }

    pub(super) fn snapshot(self) -> String {
        format!(
            "{{ let __terrane_value = {self}.lock().expect(\"static field lock poisoned\").clone(); __terrane_value }}"
        )
    }
}

// Access selects the live cell. Declaration and replacement address the slot
// itself via `symbol`, never the object currently held there.
impl fmt::Display for StaticStorage<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.symbol)?;
        if self.replaces_handle() {
            out.write_str(".handle()")?;
        }
        Ok(())
    }
}

impl<'a> Emitter<'a> {
    pub(super) fn class_context(&self, object: &'a DescriptorContract) -> ClassContext<'a> {
        ClassContext {
            object,
            layout: self.package.static_slots.layout(&object.identity),
        }
    }

    pub(super) fn current_identity(&self) -> Option<&'a ObjectIdentity> {
        self.current_object.map(|context| &context.object.identity)
    }

    pub(super) fn static_storage(&self, id: StaticSlotId) -> StaticStorage<'a> {
        StaticStorage {
            symbol: &self.registry.static_symbols[id.0],
            source: self.package.static_slots.field(self.package, id),
        }
    }

    pub(super) fn selected_storage(&self, access: StaticAccess) -> StaticStorage<'a> {
        let layout = self.current_object.map_or_default(|context| context.layout);
        self.static_storage(access.resolve(layout))
    }
}
