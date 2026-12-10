pub trait Adjustable: Send + Sync { fn adjust(&mut self, delta: i64) -> i64; }
pub struct AdjustableOwner(Box<dyn Adjustable + Send + Sync>);
impl AdjustableOwner {
    pub fn adjust(&mut self, delta: i64) -> i64 { self.0.adjust(delta) }
}
pub fn retain_boxed_adjustable(value: Box<dyn Adjustable + Send + Sync>) -> AdjustableOwner {
    AdjustableOwner(value)
}
