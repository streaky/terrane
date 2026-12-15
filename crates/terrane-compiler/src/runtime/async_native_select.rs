fn __terrane_cancellation_is_requested() -> bool {
    TERRANE_CANCELLATION_CONTEXT
        .try_with(|context| {
            if context.deadline.as_ref().is_some_and(terrane_time_deadline_expired) {
                context.cancellation.cancel();
            }
            context.cancellation.is_cancelled()
        })
        .unwrap_or(false)
}

async fn __terrane_select_operation<F: Future>(
    draining: &std::sync::atomic::AtomicBool,
    future: F,
) -> Option<F::Output> {
    let deadline = TERRANE_CANCELLATION_CONTEXT
        .try_with(|context| context.deadline.clone())
        .ok()
        .flatten();
    let cancellation = TerraneCancellation::new();
    let finalizers = std::sync::Arc::new(TerraneFinalizerState::new());
    let context = TerraneCancellationContext {
        cancellation: cancellation.clone(),
        deadline,
        finalizers: finalizers.clone(),
    };
    TERRANE_CANCELLATION_CONTEXT
        .scope(context, async move {
            let mut future = std::pin::pin!(future);
            let output = std::future::poll_fn(|cx| {
                // A case deadline can fire independently. Only the selecting
                // task can start the drain, and it polls each loser itself.
                if draining.load(std::sync::atomic::Ordering::Relaxed) {
                    cancellation.cancel();
                    finalizers.poll_cancelled(future.as_mut(), cx, 0)
                } else {
                    future.as_mut().poll(cx).map(Some)
                }
            })
            .await;
            if output.is_none() {
                finalizers.drain_task_groups().await;
            }
            output
        })
        .await
}
