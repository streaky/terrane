use std::fmt;

#[derive(Debug)]
pub struct Error;
impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("empty text")
    }
}
impl std::error::Error for Error {}

pub struct Document(String);
impl Document {
    pub fn from_text(text: String) -> Result<Self, Error> {
        if text.is_empty() { Err(Error) } else { Ok(Self(text)) }
    }
}
