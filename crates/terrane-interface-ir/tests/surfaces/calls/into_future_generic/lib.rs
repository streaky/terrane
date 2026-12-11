use std::future::{IntoFuture, Ready, ready};

pub struct ReadyValue<T>(T);

impl<T> IntoFuture for ReadyValue<T> {
    type Output = T;
    type IntoFuture = Ready<T>;

    fn into_future(self) -> Self::IntoFuture { ready(self.0) }
}

pub fn ready_value<T>(value: T) -> ReadyValue<T> { ReadyValue(value) }

// Applicability controls for the same native await boundary.
pub struct Specialized<T>(T);

impl IntoFuture for Specialized<u8> {
    type Output = u8;
    type IntoFuture = Ready<u8>;

    fn into_future(self) -> Self::IntoFuture { ready(self.0) }
}

pub fn specialized_match() -> Specialized<u8> { Specialized(7) }
pub fn specialized_miss() -> Specialized<bool> { Specialized(false) }

pub struct Conditional<T>(T);

impl<E> IntoFuture for Conditional<E> where E: Copy {
    type Output = E;
    type IntoFuture = Ready<E>;

    fn into_future(self) -> Self::IntoFuture { ready(self.0) }
}

pub fn conditional_match() -> Conditional<bool> { Conditional(true) }
pub fn conditional_miss() -> Conditional<String> { Conditional(String::new()) }
