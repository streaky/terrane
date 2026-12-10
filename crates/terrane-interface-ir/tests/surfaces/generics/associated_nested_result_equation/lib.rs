pub struct Maybe(bool);
pub struct AlphaReply;
pub trait Request { type Response; fn execute(self) -> Self::Response; }
impl Request for Maybe {
    type Response = Option<Vec<AlphaReply>>;
    fn execute(self) -> Self::Response { self.0.then(|| vec![AlphaReply]) }
}
pub fn execute<C: Request>(command: C) -> C::Response { command.execute() }
