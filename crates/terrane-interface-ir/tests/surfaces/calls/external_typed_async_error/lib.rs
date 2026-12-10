pub use failure_owner::Failure;

pub struct Reader;

impl Reader {
    pub async fn asynchronous(&self, ok: bool) -> Result<i64, Failure> {
        if ok { Ok(2) } else { Err(Failure) }
    }
}
