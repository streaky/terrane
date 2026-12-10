pub struct Token;
pub struct Response;
pub trait Factory { type Output; fn create() -> Self::Output; }
impl Factory for Token {
    type Output = Response;
    fn create() -> Self::Output { Response }
}
