
fn __terrane_dependency_into_future_unwind<F, P>(
    owner: F,
    pin: impl FnOnce(F::IntoFuture) -> P,
) -> impl Future<Output = Result<F::Output, Box<dyn std::any::Any + Send>>>
where
    F: std::future::IntoFuture,
    P: Future<Output = F::Output>,
{
    // Convert and pin before constructing the wrapper future so neither the
    // owner nor the inline native future inflates the caller's poll frame.
    let future = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| owner.into_future()))
        .map(pin);
    async move { __terrane_dependency_await_unwind(future?).await }
}
