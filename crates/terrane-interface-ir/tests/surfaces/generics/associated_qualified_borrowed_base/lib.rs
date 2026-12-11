pub struct Payload;
pub struct AlphaReply;
pub trait Reply { type Output; }
impl Reply for Payload { type Output = bool; }
impl Reply for &'static Payload { type Output = AlphaReply; }
pub struct BorrowedOutput;
pub trait Request { type Response; fn execute(self) -> Self::Response; }
impl Request for BorrowedOutput {
    type Response = <&'static Payload as Reply>::Output;
    fn execute(self) -> Self::Response { AlphaReply }
}
pub fn borrowed_output() -> BorrowedOutput { BorrowedOutput }
pub fn execute<C: Request>(command: C) -> C::Response { command.execute() }
