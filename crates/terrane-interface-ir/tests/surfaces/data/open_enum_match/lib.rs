#[non_exhaustive]
#[derive(Clone)]
pub enum OpenEvent {
    Known(String),
    #[doc(hidden)]
    Future,
}
pub fn future_event() -> OpenEvent { OpenEvent::Future }
