pub trait Sequence: Send + Sync {
    type Item: Clone + Send + Sync + 'static;
    fn first(&self) -> Option<Self::Item>;
}
pub fn list_total<T: Sequence<Item = Vec<i64>>>(value: T) -> i64 {
    value.first().into_iter().flatten().sum()
}
