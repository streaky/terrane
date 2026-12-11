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

pub struct Descriptor<'a> {
    pub label: &'a str,
    pub extra: Option<current::Hidden>,
}

pub struct VisibleDescriptor<'a> {
    pub label: &'a str,
    pub extra: Option<legacy::Hidden>,
}

pub fn describe(descriptor: VisibleDescriptor<'_>) -> String {
    let extra = descriptor.extra.map_or(0, |extra| extra.0);
    format!("{}:{extra}", descriptor.label)
}
