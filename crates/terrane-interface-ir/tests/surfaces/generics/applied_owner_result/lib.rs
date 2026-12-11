pub struct CloneBox<T>(T);
pub fn make<T>(value: T) -> CloneBox<T> { CloneBox(value) }
