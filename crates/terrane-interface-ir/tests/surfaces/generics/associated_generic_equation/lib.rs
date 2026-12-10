pub struct Echo<T>(T);
pub struct EchoReply<T>(T);
pub trait Request { type Response; fn execute(self) -> Self::Response; }
impl<T> Request for Echo<T> {
    type Response = EchoReply<T>;
    fn execute(self) -> Self::Response { EchoReply(self.0) }
}
pub fn execute<C: Request>(command: C) -> C::Response { command.execute() }
