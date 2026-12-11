#[derive(Clone)]
pub struct OpaqueValue(i64);

pub async fn checksum(values: &[OpaqueValue]) -> i64 {
    let mut yielded = false;
    std::future::poll_fn(|cx| {
        if yielded {
            return std::task::Poll::Ready(());
        }
        yielded = true;
        cx.waker().wake_by_ref();
        std::task::Poll::Pending
    }).await;
    values.iter().map(|value| value.0).sum()
}
