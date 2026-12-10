pub struct Alpha;
pub struct AlphaReply;
pub struct SharedReply;
pub trait Request { type Response; fn execute(self) -> Self::Response; }
pub trait Alternate { type Response; fn alternate(self) -> Self::Response; }
impl Request for Alpha {
    type Response = AlphaReply;
    fn execute(self) -> Self::Response { AlphaReply }
}
impl Alternate for Alpha {
    type Response = SharedReply;
    fn alternate(self) -> Self::Response { SharedReply }
}
pub fn execute<C: Request>(command: C) -> C::Response { command.execute() }
pub fn alternate<C: Alternate>(command: C) -> C::Response { command.alternate() }
