pub trait LocalAdjustable {
    fn adjust(&mut self, delta: i64) -> i64;
}

pub struct LocalAdjustableOwner(Box<dyn LocalAdjustable>);

impl LocalAdjustableOwner {
    pub fn adjust(&mut self, delta: i64) -> i64 { self.0.adjust(delta) }
}

pub fn retain_local_adjustable<T: LocalAdjustable + 'static>(value: T) -> LocalAdjustableOwner {
    LocalAdjustableOwner(Box::new(value))
}
