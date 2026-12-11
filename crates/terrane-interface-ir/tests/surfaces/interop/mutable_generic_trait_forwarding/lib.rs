pub trait Adjustable: Send + Sync {
    fn adjust(&mut self, delta: i64) -> i64;
}

pub fn adjust_value<T: Adjustable>(value: &mut T, delta: i64) -> i64 {
    value.adjust(delta)
}
