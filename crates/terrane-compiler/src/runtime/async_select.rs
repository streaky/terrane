async fn __terrane_select_operation<F: Future>(
    draining: &std::sync::atomic::AtomicBool,
    future: F,
) -> Option<F::Output> {
    let mut future = std::pin::pin!(future);
    std::future::poll_fn(|cx| {
        if draining.load(std::sync::atomic::Ordering::Relaxed) {
            return std::task::Poll::Ready(None);
        }
        future.as_mut().poll(cx).map(Some)
    })
    .await
}
