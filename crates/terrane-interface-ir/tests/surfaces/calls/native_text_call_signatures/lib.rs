fn same_text(left: &str, right: &str) -> bool {
    std::ptr::eq(left.as_ptr(), right.as_ptr()) && left == right
}

pub fn same_string(left: &String, right: &String) -> bool {
    std::ptr::eq(left, right)
}

pub async fn same_after_yield(left: &str, right: &str) -> bool {
    let mut yielded = false;
    std::future::poll_fn(|cx| {
        if std::mem::replace(&mut yielded, true) {
            return std::task::Poll::Ready(());
        }
        cx.waker().wake_by_ref();
        std::task::Poll::Pending
    })
    .await;
    same_text(left, right)
}

pub struct Record {
    text: String,
}

impl Record {
    pub fn same(&self, text: &str) -> bool {
        same_text(&self.text, text)
    }

    pub fn update(&mut self) {
        self.text.push('!');
    }

    pub fn inspect(text: &str, other: &str) -> bool {
        same_text(text, other)
    }

    pub async fn echo_after_yield(&self, text: &str) -> String {
        same_after_yield(text, text).await;
        format!("{}/{text}", self.text)
    }
}
