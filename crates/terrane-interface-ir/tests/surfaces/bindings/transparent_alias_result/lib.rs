pub struct Error;
type Result<T> = std::result::Result<T, Error>;
pub struct Native;
impl Native {
    pub async fn inspect(&self) -> Result<i64> { Ok(42) }
}
