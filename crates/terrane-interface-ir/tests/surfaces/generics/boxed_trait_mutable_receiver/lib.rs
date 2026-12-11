pub trait BoxedCounter: Send { fn increment(self: Box<Self>) -> i64; }
pub fn increment_boxed(value: Box<dyn BoxedCounter>) -> i64 { value.increment() }
