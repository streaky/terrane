use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Builder(u8);
pub struct Connection<'a, T>(&'a Builder, PhantomData<fn() -> T>);

impl Builder {
    pub fn serve(&self) -> Connection<'_, u8> { Connection(self, PhantomData) }
}

impl<T> Future for Connection<'_, T> {
    type Output = std::io::Result<u8>;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        Poll::Ready(Ok(self.0.0))
    }
}
