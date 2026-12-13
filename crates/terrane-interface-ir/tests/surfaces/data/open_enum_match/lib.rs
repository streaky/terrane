#[non_exhaustive]
#[derive(Clone)]
pub enum OpenEvent {
    Known(String),
    #[doc(hidden)]
    Future,
}
pub fn future_event() -> OpenEvent { OpenEvent::Future }

pub enum VariantEvent {
    Known,
    #[non_exhaustive]
    Changed { count: i64 },
}

pub fn changed_event() -> VariantEvent { VariantEvent::Changed { count: 1 } }
