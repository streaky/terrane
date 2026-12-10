use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};

static ACTIVE: AtomicUsize = AtomicUsize::new(0);

struct ActiveInvocation;

impl Drop for ActiveInvocation {
    fn drop(&mut self) { ACTIVE.fetch_sub(1, Ordering::SeqCst); }
}

pub async fn invoke_retained<F, Fut>(callback: F) -> i64
where
    F: Fn(i64) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = i64> + Send + 'static,
{
    let mut yielded = false;
    std::future::poll_fn(|cx| {
        if std::mem::replace(&mut yielded, true) {
            return std::task::Poll::Ready(());
        }
        cx.waker().wake_by_ref();
        std::task::Poll::Pending
    }).await;
    ACTIVE.fetch_add(1, Ordering::SeqCst);
    let _active = ActiveInvocation;
    callback(7).await
}

pub fn active_retained_invocations() -> i64 { ACTIVE.load(Ordering::SeqCst) as i64 }
