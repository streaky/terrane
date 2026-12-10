pub struct Failure;
pub trait Request {
    type Response;
    fn execute(self) -> Result<Self::Response, Failure>;
}
