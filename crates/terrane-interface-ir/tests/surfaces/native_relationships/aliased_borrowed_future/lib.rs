use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub type Text = str;
pub struct BorrowedLater<'a>(&'a str);

pub fn read_alias_later(value: &Text) -> BorrowedLater<'_> { BorrowedLater(value) }

impl Future for BorrowedLater<'_> {
    type Output = String;
    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Self::Output> {
        Poll::Ready(self.0.to_owned())
    }
}
