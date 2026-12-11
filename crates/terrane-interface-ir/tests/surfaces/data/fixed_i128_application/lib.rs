pub struct Boxed<T>(T);
impl<T> Boxed<T> {
    pub fn into_value(self) -> T { self.0 }
}
pub fn make_i128() -> Boxed<i128> { Boxed(201) }
pub fn consume_native<T>(value: Boxed<T>) -> T { value.into_value() }
