pub mod network { pub use std::net::{AddrParseError, IpAddr}; }
pub mod transport { pub use std::net::SocketAddr; }
pub fn ip(socket: &transport::SocketAddr) -> network::IpAddr { socket.ip() }
