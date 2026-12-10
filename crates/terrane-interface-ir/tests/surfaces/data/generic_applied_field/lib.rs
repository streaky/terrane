pub struct CloneBox<T> { pub value: T }
pub fn make<T>(value: T) -> CloneBox<T> { CloneBox { value } }
