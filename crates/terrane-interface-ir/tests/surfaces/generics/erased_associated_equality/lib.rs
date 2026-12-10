pub trait Sequence: Send + Sync {
    type Item: Clone + Send + Sync + 'static;
    fn first(&self) -> Option<Self::Item>;
    fn length(&self) -> i64;
}
pub fn erased_total(value: Box<dyn Sequence<Item = i64>>) -> i64 {
    value.first().unwrap_or_default() + value.length()
}
