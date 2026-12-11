use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct BorrowedLater<'a> { value: &'a str, yielded: bool }

impl Future for BorrowedLater<'_> {
    type Output = String;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<String> {
        if std::mem::replace(&mut self.yielded, true) {
            return Poll::Ready(self.value.to_owned());
        }
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

pub fn read_literal_later(value: &str) -> BorrowedLater<'_> {
    BorrowedLater { value, yielded: false }
}
