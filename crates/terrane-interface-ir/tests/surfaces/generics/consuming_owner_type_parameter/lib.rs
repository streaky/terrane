pub struct Boxed<T>(T);
impl<T> Boxed<T> {
    pub fn into_value(self) -> T { self.0 }
}
