pub mod wire { pub use transport::packet::Response; }
pub struct Response(i64);
impl Response { pub fn status(&self) -> i64 { self.0 } }
pub fn receive(wire: wire::Response<i64>) -> Response { Response(wire.0) }
