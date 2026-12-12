
fn __terrane_dependency_into_future_unwind<F: std::future::IntoFuture>(
    owner: F,
) -> impl Future<Output = Result<F::Output, Box<dyn std::any::Any + Send>>> {
    // Convert before constructing the wrapper future: only the converted
    // future, not the owner, needs to be live across suspension.
    let future = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| owner.into_future()));
    async move { __terrane_dependency_await_unwind(future?).await }
}
