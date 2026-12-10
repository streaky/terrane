pub struct Boxed<T>(T);
impl<A> Boxed<A> {
    pub fn into_value(self) -> A { self.0 }
}
