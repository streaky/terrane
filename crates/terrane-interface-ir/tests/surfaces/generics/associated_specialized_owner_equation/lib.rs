pub struct Batch<T>(T);
pub trait Request { type Response; fn execute(self) -> Self::Response; }
impl<T> Request for Batch<Vec<T>> {
    type Response = T;
    fn execute(self) -> Self::Response { self.0.into_iter().next().expect("nonempty batch") }
}
pub fn batch() -> Batch<Vec<String>> { Batch(vec![String::from("batch")]) }
pub fn execute<C: Request>(command: C) -> C::Response { command.execute() }
