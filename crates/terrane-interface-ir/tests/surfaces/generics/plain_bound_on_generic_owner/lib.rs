pub trait Value { type Output; fn value(&self) -> Self::Output; }
pub struct Wrapper<T: Value>(T);
