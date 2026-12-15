static TERRANE_PROJECTED_CLEANUPS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);
static TERRANE_PROJECTED_CLEANUPS_CHANGED: tokio::sync::Notify = tokio::sync::Notify::const_new();

struct TerraneProjectedEntryGuard<T: Send + 'static> {
    cancellation: TerraneCancellation,
    finalizers: std::sync::Arc<TerraneFinalizerState>,
    task: Option<tokio::task::JoinHandle<T>>,
}

impl<T: Send + 'static> Drop for TerraneProjectedEntryGuard<T> {
    fn drop(&mut self) {
        let Some(task) = self.task.take() else { return };
        TERRANE_PROJECTED_CLEANUPS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.cancellation.cancel();
        let finalizers = self.finalizers.clone();
        tokio::spawn(async move {
            finalizers.reaches(0).await;
            task.abort();
            // Joining includes destruction of the abandoned future, not just its abort request.
            let _ = task.await;
            if TERRANE_PROJECTED_CLEANUPS.fetch_sub(1, std::sync::atomic::Ordering::SeqCst) == 1 {
                TERRANE_PROJECTED_CLEANUPS_CHANGED.notify_waiters();
            }
        });
    }
}

async fn __terrane_projected_async_entry<F, T>(future: F) -> T
where
    F: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    let cancellation = TerraneCancellation::new();
    let finalizers = std::sync::Arc::new(TerraneFinalizerState::new());
    let context = TerraneCancellationContext {
        cancellation: cancellation.clone(),
        deadline: None,
        finalizers: finalizers.clone(),
    };
    let mut future = Box::pin(TERRANE_CANCELLATION_CONTEXT.scope(context, future));
    let first_poll =
        std::future::poll_fn(|cx| std::task::Poll::Ready(future.as_mut().poll(cx))).await;
    if let std::task::Poll::Ready(output) = first_poll {
        return output;
    }
    let mut guard = TerraneProjectedEntryGuard {
        cancellation,
        finalizers,
        task: Some(tokio::spawn(future)),
    };
    let output = guard.task.as_mut().expect("projected entry guard owns its task").await;
    guard.task = None;
    output.expect("projected asynchronous dependency entry task failed")
}

async fn __terrane_wait_projected_cleanups() {
    loop {
        let changed = TERRANE_PROJECTED_CLEANUPS_CHANGED.notified();
        if TERRANE_PROJECTED_CLEANUPS.load(std::sync::atomic::Ordering::SeqCst) == 0 {
            return;
        }
        changed.await;
    }
}

async fn __terrane_projected_root<F: Future>(future: F) -> F::Output {
    let output = __terrane_async_entry(future).await;
    __terrane_wait_projected_cleanups().await;
    output
}
