use std::{future::{poll_fn, Future}, task::Poll};

#[allow(async_fn_in_trait)]
pub trait AsyncEntry: Send + Sync {
    async fn shared(&self) -> i64;
    async fn mutable(&mut self) -> i64;
    async fn consuming(self) -> i64;
}

async fn poll_once_and_drop(future: impl Future) {
    let mut future = std::pin::pin!(future);
    poll_fn(|cx| {
        let _ = future.as_mut().poll(cx);
        Poll::Ready(())
    }).await;
}

pub async fn cancel_async_entry<T: AsyncEntry + 'static>(mut value: T) -> bool {
    poll_once_and_drop(value.shared()).await;
    poll_once_and_drop(value.mutable()).await;
    poll_once_and_drop(value.consuming()).await;
    true
}
