pub struct LineBuilder<'a> { prefix: &'a str, value: i64 }

pub fn line(prefix: &str) -> LineBuilder<'_> { LineBuilder { prefix, value: 0 } }

impl LineBuilder<'_> {
    pub async fn pause(self) -> Self {
        let mut yielded = false;
    std::future::poll_fn(|cx| {
        if std::mem::replace(&mut yielded, true) {
            return std::task::Poll::Ready(());
        }
        cx.waker().wake_by_ref();
        std::task::Poll::Pending
    }).await;
        self
    }

    pub fn finish(self) -> String { format!("{}{}", self.prefix, self.value) }
}
