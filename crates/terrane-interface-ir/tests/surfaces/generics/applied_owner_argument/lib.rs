pub struct Boxed<T>(T);
pub fn consume_native<T>(value: Boxed<T>) -> T { value.0 }
