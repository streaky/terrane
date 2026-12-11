pub struct Failure;
pub trait Request {
    type Response;
    fn execute(self) -> Result<Self::Response, Failure>;
}
pub fn execute<C: Request>(command: C) -> Result<C::Response, Failure> { command.execute() }
