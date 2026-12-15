
// The FnOnce bound lets a constructed future keep an input reborrow.
fn __terrane_dependency_unwind<T>(call: impl FnOnce() -> T) -> std::thread::Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(call))
}

fn __terrane_dependency_await_unwind<O, F>(
    owner: std::thread::Result<O>,
    pin: impl FnOnce(O::IntoFuture) -> F,
) -> impl Future<Output = std::thread::Result<O::Output>>
where
    O: std::future::IntoFuture,
    F: Future<Output = O::Output>,
{
    // Convert at the await boundary, before capturing the pinned future.
    let future = owner
        .and_then(|owner| __terrane_dependency_unwind(|| owner.into_future()))
        .map(pin);
    async move {
        let mut future = std::pin::pin!(future?);
        std::future::poll_fn(move |cx| {
            __terrane_dependency_unwind(|| future.as_mut().poll(cx))?.map(Ok)
        })
        .await
    }
}
