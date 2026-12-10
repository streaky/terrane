pub trait BoxedCounter: Send { fn read(self: Box<Self>) -> i64; }
pub fn read_boxed(value: Box<dyn BoxedCounter>) -> i64 { value.read() }
