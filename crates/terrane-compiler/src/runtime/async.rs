async fn __terrane_await<F: Future>(future: F) -> F::Output {
    // Each boundary must return Pending exactly once, including inside a select.
    async fn yield_once() {
        let mut yielded = false;
        std::future::poll_fn(|cx| {
            if yielded {
                std::task::Poll::Ready(())
            } else {
                yielded = true;
                cx.waker().wake_by_ref();
                std::task::Poll::Pending
            }
        })
        .await;
    }

    yield_once().await;
    let output = future.await;
    yield_once().await;
    output
}
