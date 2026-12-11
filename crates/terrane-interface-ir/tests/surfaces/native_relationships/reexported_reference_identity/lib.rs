pub use std::net::IpAddr as Address;

pub fn sample_address() -> Address { [127, 0, 0, 1].into() }
pub fn same_address(left: &Address, right: &Address) -> bool { std::ptr::eq(left, right) }
