pub trait Middle: Send + Sync { fn middle(&self) -> i64; }
pub trait Child: Middle { fn child(&self) -> i64; }
pub fn erased_child_total(value: Box<dyn Child + Send + Sync>) -> i64 {
    value.middle() + value.child()
}
