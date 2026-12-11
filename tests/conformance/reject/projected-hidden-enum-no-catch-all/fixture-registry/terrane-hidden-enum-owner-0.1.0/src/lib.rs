pub enum OpenEvent {
    Known(String),
    #[doc(hidden)]
    Future,
}
