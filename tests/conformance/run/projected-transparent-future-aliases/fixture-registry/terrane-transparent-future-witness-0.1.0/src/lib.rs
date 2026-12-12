use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Wrap<T>(pub T);
pub type Same<T> = T;
pub type Wrapped<T> = Wrap<T>;

pub struct Pending<'a, A, B> {
    value: &'a i64,
    offset: i64,
    _types: PhantomData<(A, B)>,
}

impl<A, B> Pending<'_, A, B> {
    pub fn read(&self) -> i64 {
        *self.value + self.offset
    }
}

impl<T: Copy> Future for Pending<'_, T, T> {
    type Output = i64;

    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<i64> {
        Poll::Ready(self.read())
    }
}

pub struct Source(i64);

pub fn source(value: i64) -> Source {
    Source(value)
}

impl Source {
    fn pending<A, B>(&self, offset: i64) -> Pending<'_, A, B> {
        Pending {
            value: &self.0,
            offset,
            _types: PhantomData,
        }
    }

    pub fn by_identity_alias(&self) -> Pending<'_, Same<u8>, Same<u16>> {
        self.pending(1)
    }

    pub fn by_wrapper_alias(&self) -> Pending<'_, Wrapped<u8>, Wrapped<u16>> {
        self.pending(2)
    }

    pub fn by_direct_wrapper(&self) -> Pending<'_, Wrap<u8>, Wrap<u16>> {
        self.pending(3)
    }

    pub fn by_matching_types(&self) -> Pending<'_, u8, u8> {
        self.pending(4)
    }
}
