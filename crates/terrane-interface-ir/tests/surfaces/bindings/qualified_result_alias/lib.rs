pub mod errors {
    pub struct Error;
}

pub use errors::Error;
pub type Result<T> = std::result::Result<T, errors::Error>;

pub struct Native;

impl Native {
    pub fn new() -> Self {
        Self
    }

    pub async fn inspect(&self, text: &str, bytes: &Vec<u8>) -> Result<i64> {
        Ok(text.bytes().chain(bytes.iter().copied()).map(i64::from).sum())
    }
}
