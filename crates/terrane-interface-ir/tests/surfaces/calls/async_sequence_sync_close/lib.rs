use std::collections::VecDeque;

#[derive(Debug)]
pub struct SequenceError;

impl std::fmt::Display for SequenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("queue protocol failure")
    }
}

impl std::error::Error for SequenceError {}

pub struct QueueSequence {
    values: VecDeque<String>,
    failure: Option<SequenceError>,
    pending: bool,
}

impl QueueSequence {
    pub async fn next(&mut self) -> Result<Option<String>, SequenceError> {
        if self.pending { return std::future::pending().await; }
        if let Some(error) = self.failure.take() { return Err(error); }
        Ok(self.values.pop_front())
    }

    pub fn close(self) -> Result<bool, SequenceError> { Ok(!self.pending) }
}
