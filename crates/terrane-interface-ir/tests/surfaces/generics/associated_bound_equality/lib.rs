pub trait Sequence: Send + Sync {
    type Item: Clone + Send + Sync + 'static;
    fn first(&self) -> Option<Self::Item>;
    fn length(&self) -> i64;
}
pub fn sequence_total<T: Sequence<Item = i64>>(value: T) -> i64 {
    value.first().unwrap_or_default() + value.length()
}
