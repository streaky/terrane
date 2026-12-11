pub struct Failure;
pub trait Request {
    type Response;
    fn execute(self) -> Result<Self::Response, Failure>;
}
pub struct Executor;
impl Executor {
    pub fn call<C: Request>(&self, command: C) -> Result<C::Response, Failure> { command.execute() }
}
