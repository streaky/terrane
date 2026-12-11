pub struct Token;
pub struct Response;
pub trait IntoResponse { fn into_response(self) -> Response; }
impl IntoResponse for Token {
    fn into_response(self) -> Response { Response }
}
