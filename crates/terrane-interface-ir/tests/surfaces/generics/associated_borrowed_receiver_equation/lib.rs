pub struct Alpha;
pub struct AlphaReply;
pub struct SharedReply;
pub trait Request { type Response; fn execute(self) -> Self::Response; }
impl Request for Alpha {
    type Response = AlphaReply;
    fn execute(self) -> Self::Response { AlphaReply }
}
impl Request for &Alpha {
    type Response = SharedReply;
    fn execute(self) -> Self::Response { SharedReply }
}
pub fn execute<C: Request>(command: C) -> C::Response { command.execute() }
