pub struct Cell<T>(T);
pub fn make<T: Default + Copy>() -> Cell<T> { Cell(T::default()) }
