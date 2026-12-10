use std::convert::Infallible;
pub struct DefaultOnly<T = Infallible>(std::marker::PhantomData<T>);
impl DefaultOnly {
    pub fn new() -> Self { Self(std::marker::PhantomData) }
    pub fn value(&self) -> i64 { 11 }
}
