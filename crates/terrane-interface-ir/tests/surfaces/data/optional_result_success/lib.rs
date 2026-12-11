use std::fmt;

#[derive(Debug)]
pub struct Fault;
impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("transport failed")
    }
}
impl std::error::Error for Fault {}

pub struct Channel(i64);
pub fn channel(mode: i64) -> Channel { Channel(mode) }
impl Channel {
    pub fn next(&mut self) -> Option<Result<String, Fault>> {
        match self.0 { 0 => None, 1 => Some(Ok(String::from("message"))), _ => Some(Err(Fault)) }
    }
}
