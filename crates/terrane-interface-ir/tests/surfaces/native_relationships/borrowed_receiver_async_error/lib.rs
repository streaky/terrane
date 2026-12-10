use std::fmt;

#[derive(Debug)]
pub struct Rejection;

impl fmt::Display for Rejection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("rejected")
    }
}
impl std::error::Error for Rejection {}

pub struct Builder;

impl Builder {
    pub async fn reject(&self) -> Result<(), Rejection> { Err(Rejection) }
    pub async fn reject_value(&self) -> Result<u8, Rejection> { Err(Rejection) }
}
