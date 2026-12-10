pub trait Adjustable: Send + Sync {
    fn adjust(&mut self, delta: i64) -> i64;
}

pub struct AdjustableOwner(Box<dyn Adjustable>);

impl AdjustableOwner {
    pub fn adjust(&mut self, delta: i64) -> i64 { self.0.adjust(delta) }
}

pub fn retain_adjustable<T: Adjustable + 'static>(value: T) -> AdjustableOwner {
    AdjustableOwner(Box::new(value))
}
