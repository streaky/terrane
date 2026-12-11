use std::future::{IntoFuture, Ready, ready};

pub struct ReadyResult(bool);

impl IntoFuture for ReadyResult {
    type Output = std::io::Result<u32>;
    type IntoFuture = Ready<Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        ready(if self.0 { Ok(7) } else { Err(std::io::Error::other("ready failure")) })
    }
}

pub fn ready_result(succeed: bool) -> ReadyResult { ReadyResult(succeed) }
