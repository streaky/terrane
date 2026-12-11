pub struct Alpha;
pub struct AlphaReply;
pub trait Request { type Response; fn execute(self) -> Self::Response; }
impl Request for Alpha {
    type Response = AlphaReply;
    fn execute(self) -> Self::Response { AlphaReply }
}
pub fn execute<C: Request>(command: C) -> C::Response { command.execute() }
