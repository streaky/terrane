use std::fmt;

#[derive(Debug)]
pub struct Fault;
impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("protocol failed")
    }
}
impl std::error::Error for Fault {}

pub struct Channel(i64);
pub fn channel(mode: i64) -> Channel { Channel(mode) }
impl Channel {
    pub fn outer(&self) -> Result<Option<String>, Fault> {
        match self.0 { 0 => Ok(None), 1 => Ok(Some(String::from("value"))), _ => Err(Fault) }
    }
}
