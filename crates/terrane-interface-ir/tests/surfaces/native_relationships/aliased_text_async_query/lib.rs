pub type Text = str;

#[derive(Clone)]
pub struct TextQuery<'a>(&'a str);

pub fn literal_query(value: &Text) -> TextQuery<'_> { TextQuery(value) }

impl TextQuery<'_> {
    pub async fn fetch(self) -> String {
        let mut yielded = false;
        std::future::poll_fn(|cx| {
            if yielded {
                return std::task::Poll::Ready(());
            }
            yielded = true;
            cx.waker().wake_by_ref();
            std::task::Poll::Pending
        }).await;
        self.0.to_owned()
    }
}
