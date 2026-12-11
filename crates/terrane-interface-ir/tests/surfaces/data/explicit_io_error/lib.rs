pub use std::io::{Error, ErrorKind};
pub fn fail() -> Result<(), Error> { Err(make_error()) }
pub fn make_error() -> Error { Error::new(ErrorKind::AddrInUse, "occupied") }
pub fn is_occupied(kind: ErrorKind) -> bool { kind == ErrorKind::AddrInUse }
