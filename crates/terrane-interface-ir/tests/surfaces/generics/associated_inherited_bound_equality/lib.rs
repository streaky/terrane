pub trait Sequence: Send + Sync {
    type Item: Clone + Send + Sync + 'static;
    fn first(&self) -> Option<Self::Item>;
}
pub trait NamedSequence: Sequence { fn label(&self) -> String; }
pub fn named_total<T: NamedSequence<Item = i64>>(value: T) -> i64 {
    value.first().unwrap_or_default() + value.label().len() as i64
}
