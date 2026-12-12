
fn __terrane_dependency_into_future_unwind<F: std::future::IntoFuture>(
    owner: F,
) -> impl Future<Output = Result<F::Output, Box<dyn std::any::Any + Send>>> {
    // Convert and pin before constructing the wrapper future so neither the
    // owner nor the inline native future inflates the caller's poll frame.
    let future = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| owner.into_future()))
        .map(Box::pin);
    async move { __terrane_dependency_await_unwind(future?).await }
}
