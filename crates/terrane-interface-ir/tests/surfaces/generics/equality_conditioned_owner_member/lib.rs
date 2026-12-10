pub trait Value { type Output; fn value(&self) -> Self::Output; }
pub struct Wrapper<T: Value>(T);
impl<T: Value<Output = u32>> Wrapper<T> {
    pub fn value(&self) -> u32 { self.0.value() }
}
