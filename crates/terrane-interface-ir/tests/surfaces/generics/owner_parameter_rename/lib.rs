pub trait Value {
    type Output;
    fn value(self) -> Self::Output;
}

pub struct Boxed<T>(T);
impl<A> Boxed<A> {
    pub fn into_value(self) -> A { self.0 }
    pub fn get<T: Value>(value: T) -> T::Output { value.value() }
}
