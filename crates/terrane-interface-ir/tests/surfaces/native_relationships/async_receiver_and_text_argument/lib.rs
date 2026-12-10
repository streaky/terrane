pub struct Record {
    pub text: String,
    pub data: Vec<u8>,
    pub texts: Vec<String>,
}

impl Record {
    pub async fn echo_after_yield(&self, text: &str) -> String {
        let mut yielded = false;
        std::future::poll_fn(|cx| {
            if yielded {
                return std::task::Poll::Ready(());
            }
            yielded = true;
            cx.waker().wake_by_ref();
            std::task::Poll::Pending
        }).await;
        format!("{}/{text}", self.text)
    }
}
