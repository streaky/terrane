pub use std::net::{IpAddr, Ipv4Addr};
pub fn is_loopback(value: IpAddr) -> bool { value.is_loopback() }
