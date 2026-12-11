pub struct Cell<T> { value: T }
pub fn make<T: Default + Copy>() -> Cell<T> { Cell { value: T::default() } }
pub fn consume<T: Copy>(_: &Cell<T>) -> i64 { 17 }
