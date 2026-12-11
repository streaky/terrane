pub struct Cell<U>(U);
pub fn mixed<T: Copy, U: Default>(_value: T) -> Cell<U> { Cell(U::default()) }
