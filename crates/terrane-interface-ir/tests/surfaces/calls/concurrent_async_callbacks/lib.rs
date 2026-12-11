use std::future::{Future, poll_fn};
use std::pin::pin;
use std::task::Poll;

pub async fn apply_async_concurrently<F, Fut>(value: i64, callback: F) -> i64
where
    F: Fn(i64) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = i64> + Send + 'static,
{
    let first_callback = callback.clone();
    let mut first = pin!(first_callback(value));
    let mut second = pin!(callback(value + 1));
    let (mut a, mut b) = (None, None);
    poll_fn(|cx| {
        if a.is_none() && let Poll::Ready(value) = first.as_mut().poll(cx) { a = Some(value); }
        if b.is_none() && let Poll::Ready(value) = second.as_mut().poll(cx) { b = Some(value); }
        match (a, b) {
            (Some(a), Some(b)) => Poll::Ready(a + b),
            _ => Poll::Pending,
        }
    }).await
}
