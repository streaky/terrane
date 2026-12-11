pub struct Legacy;

impl Legacy {
    pub fn new() -> Self {
        Self
    }
}

impl legacy::Versioned for Legacy {}

pub struct Current;

impl Current {
    pub fn new() -> Self {
        Self
    }
}

impl current::Versioned for Current {}

#[doc(no_inline)]
pub use terrane_versioned_factories::{current_snapshot, legacy_snapshot};
