use std::future::Future;

#[derive(Clone)]
struct TerraneCancellation {
    state: std::sync::Arc<TerraneCancellationState>,
}

struct TerraneCancellationState {
    cancelled: std::sync::atomic::AtomicBool,
    notification: tokio::sync::Notify,
}

impl TerraneCancellation {
    fn new() -> Self {
        Self {
            state: std::sync::Arc::new(TerraneCancellationState {
                cancelled: std::sync::atomic::AtomicBool::new(false),
                notification: tokio::sync::Notify::new(),
            }),
        }
    }

    fn cancel(&self) {
        if !self
            .state
            .cancelled
            .swap(true, std::sync::atomic::Ordering::AcqRel)
        {
            self.state.notification.notify_waiters();
        }
    }

    fn is_cancelled(&self) -> bool {
        self.state
            .cancelled
            .load(std::sync::atomic::Ordering::Acquire)
    }

    async fn cancelled(&self) {
        // Capture the broadcast generation before checking the sticky flag.
        // notify_waiters reaches this future even before its first poll.
        let notified = self.state.notification.notified();
        if !self.is_cancelled() {
            notified.await;
        }
    }
}

trait TerraneTaskCleanup: Send + Sync {
    fn cancel(&self);
    fn cleanup(
        self: std::sync::Arc<Self>,
    ) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send + 'static>>;
}

struct TerraneFinalizerState {
    depth: std::sync::atomic::AtomicUsize,
    changed: tokio::sync::Notify,
    task_groups: parking_lot::Mutex<Vec<std::sync::Weak<dyn TerraneTaskCleanup>>>,
    pending_groups: parking_lot::Mutex<Vec<std::sync::Arc<dyn TerraneTaskCleanup>>>,
}

impl TerraneFinalizerState {
    fn new() -> Self {
        Self {
            depth: std::sync::atomic::AtomicUsize::new(0),
            changed: tokio::sync::Notify::new(),
            task_groups: parking_lot::Mutex::new(Vec::new()),
            pending_groups: parking_lot::Mutex::new(Vec::new()),
        }
    }

    #[allow(
        dead_code,
        reason = "native scope support is shared by packages without asynchronous finally"
    )]
    fn register(self: &std::sync::Arc<Self>) -> TerraneFinallyGuard {
        let depth = self.depth.fetch_add(1, std::sync::atomic::Ordering::AcqRel) + 1;
        TerraneFinallyGuard {
            state: Some(self.clone()),
            depth,
        }
    }
    #[allow(
        dead_code,
        reason = "group registration is shared by native async packages without groups"
    )]
    fn register_task_group<T: TerraneTaskCleanup + Send + Sync + 'static>(
        &self,
        group: std::sync::Weak<T>,
    ) {
        let group: std::sync::Weak<dyn TerraneTaskCleanup> = group;
        let mut groups = self.task_groups.lock();
        groups.retain(|group| group.strong_count() != 0);
        groups.push(group);
    }

    #[allow(
        dead_code,
        reason = "group cleanup is shared by native async packages without groups"
    )]
    fn retain_task_group(&self, group: std::sync::Arc<dyn TerraneTaskCleanup>) {
        self.task_groups
            .lock()
            .retain(|weak| !std::ptr::addr_eq(weak.as_ptr(), std::sync::Arc::as_ptr(&group)));
        self.pending_groups.lock().push(group);
    }

    async fn drain_task_groups(&self) {
        let mut groups = std::mem::take(&mut *self.pending_groups.lock());
        {
            let mut registry = self.task_groups.lock();
            groups.extend(registry.iter().filter_map(std::sync::Weak::upgrade));
            registry.retain(|group| group.strong_count() != 0);
        }
        for group in &groups {
            group.cancel();
        }
        for group in groups {
            group.cleanup().await;
        }
    }

    #[allow(
        dead_code,
        reason = "native scope support is shared by packages without asynchronous finally"
    )]
    fn unregister(&self, depth: usize) {
        let current = self.depth.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        debug_assert_eq!(current, depth, "finally regions must leave innermost first");
        self.changed.notify_waiters();
    }

    // A ready result still wins. A pending operation may be released only
    // when all cleanup nested inside the cancelling boundary has returned.
    fn poll_cancelled<F: Future>(
        &self,
        future: std::pin::Pin<&mut F>,
        cx: &mut std::task::Context<'_>,
        depth: usize,
    ) -> std::task::Poll<Option<F::Output>> {
        match future.poll(cx) {
            std::task::Poll::Ready(output) => std::task::Poll::Ready(Some(output)),
            std::task::Poll::Pending if self.depth() == depth => std::task::Poll::Ready(None),
            std::task::Poll::Pending => std::task::Poll::Pending,
        }
    }

    #[allow(
        dead_code,
        reason = "projected cleanup tracking is shared by packages without projected entries"
    )]
    async fn reaches(&self, depth: usize) {
        loop {
            // Subscribe before checking: an exit between the load and first
            // poll must wake this waiter too. Depth, not a wakeup, proves exit.
            let changed = self.changed.notified();
            if self.depth() == depth {
                return;
            }
            changed.await;
        }
    }
    fn depth(&self) -> usize {
        self.depth.load(std::sync::atomic::Ordering::Acquire)
    }
}

#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
struct TerraneCancellationContext {
    cancellation: TerraneCancellation,
    deadline: Option<terrane_int_support::Int>,
    finalizers: std::sync::Arc<TerraneFinalizerState>,
}

tokio::task_local! {
    static TERRANE_CANCELLATION_CONTEXT: TerraneCancellationContext;
}

#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
struct TerraneFinallyGuard {
    state: Option<std::sync::Arc<TerraneFinalizerState>>,
    depth: usize,
}

#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
impl TerraneFinallyGuard {
    fn finish(&mut self) {
        if let Some(state) = self.state.take() {
            state.unregister(self.depth);
        }
    }
}

impl Drop for TerraneFinallyGuard {
    fn drop(&mut self) {
        self.finish();
    }
}

#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
fn __terrane_finally_guard() -> TerraneFinallyGuard {
    TERRANE_CANCELLATION_CONTEXT
        .try_with(|context| context.finalizers.register())
        .unwrap_or(TerraneFinallyGuard {
            state: None,
            depth: 0,
        })
}

async fn __terrane_cancellation_requested(
    cancellation: TerraneCancellation,
    deadline: Option<terrane_int_support::Int>,
) {
    if let Some(deadline) = deadline {
        tokio::select! {
            () = cancellation.cancelled() => {}
            () = terrane_time_sleep_until(deadline) => {
                cancellation.cancel();
            }
        }
    } else {
        cancellation.cancelled().await;
    }
}

#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
fn __terrane_cancel_operation<'a, F: Future + 'a>(
    guard: &'a TerraneFinallyGuard,
    future: F,
) -> impl Future<Output = Option<F::Output>> + 'a {
    let mut future = Box::pin(future);
    async move {
        let cancellation = TERRANE_CANCELLATION_CONTEXT
            .try_with(|context| {
                guard.state.as_ref().map(|state| {
                    (
                        context.cancellation.clone(),
                        context.deadline.clone(),
                        state.clone(),
                    )
                })
            })
            .ok()
            .flatten();
        if let Some((cancellation, deadline, finalizers)) = cancellation {
            tokio::select! {
                biased;
                output = future.as_mut() => Some(output),
                () = __terrane_cancellation_requested(cancellation, deadline) => {
                    let output = std::future::poll_fn(|cx| {
                        finalizers.poll_cancelled(future.as_mut(), cx, guard.depth)
                    }).await;
                    if output.is_none() {
                        finalizers.drain_task_groups().await;
                    }
                    output
                },
            }
        } else {
            Some(future.await)
        }
    }
}

#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
async fn __terrane_finish_cancelled_finally(mut guard: TerraneFinallyGuard) -> ! {
    guard.finish();
    std::future::pending().await
}
fn __terrane_cancellable<F: Future>(
    future: F,
    cancellation: TerraneCancellation,
    deadline: Option<terrane_int_support::Int>,
) -> impl Future<Output = Option<F::Output>> {
    // Keep large child frames out of the cancellation and task-local poll frames.
    // Pinning here is inert: the child is still first polled inside its context.
    let mut future = Box::pin(future);
    async move {
        let finalizers = std::sync::Arc::new(TerraneFinalizerState::new());
        let context = TerraneCancellationContext {
            cancellation: cancellation.clone(),
            deadline: deadline.clone(),
            finalizers: finalizers.clone(),
        };
        TERRANE_CANCELLATION_CONTEXT
            .scope(context, async move {
                let output = tokio::select! {
                    biased;
                    output = future.as_mut() => Some(output),
                    () = __terrane_cancellation_requested(cancellation, deadline) => {
                        finalizers.drain_task_groups().await;
                        std::future::poll_fn(|cx| {
                            finalizers.poll_cancelled(future.as_mut(), cx, 0)
                        }).await
                    },
                };
                finalizers.drain_task_groups().await;
                output
            })
            .await
    }
}

#[allow(
    dead_code,
    reason = "async entry support is emitted for libraries without an entrypoint"
)]
async fn __terrane_async_entry<F: Future>(future: F) -> F::Output {
    let finalizers = std::sync::Arc::new(TerraneFinalizerState::new());
    let context = TerraneCancellationContext {
        cancellation: TerraneCancellation::new(),
        deadline: None,
        finalizers: finalizers.clone(),
    };
    TERRANE_CANCELLATION_CONTEXT
        .scope(context, async {
            let output = future.await;
            finalizers.drain_task_groups().await;
            output
        })
        .await
}
