use std::future::{IntoFuture, Ready, ready};

pub struct ReadyValue<T>(T);

impl<T> IntoFuture for ReadyValue<T> {
    type Output = T;
    type IntoFuture = Ready<T>;

    fn into_future(self) -> Self::IntoFuture { ready(self.0) }
}

pub fn ready_value<T>(value: T) -> ReadyValue<T> { ReadyValue(value) }
