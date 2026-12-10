pub struct ReadObservation {
    pub address: u64,
    pub first: String,
}

pub async fn read_sequence_after_yield(items: &[String]) -> ReadObservation {
    let mut yielded = false;
    std::future::poll_fn(|cx| {
        if std::mem::replace(&mut yielded, true) {
            return std::task::Poll::Ready(());
        }
        cx.waker().wake_by_ref();
        std::task::Poll::Pending
    }).await;
    ReadObservation { address: items.as_ptr() as u64, first: items[0].clone() }
}
