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

// Negative controls: either operation taking an ordinary argument prevents
// rewriting the result of `next`, independent of the other operation's arity.
pub struct KeyedNext;
pub struct ConfiguredClose;

impl KeyedNext {
    pub async fn next(&mut self, key: i64) -> Result<Option<i64>, SequenceError> { Ok(Some(key)) }
    pub fn close(self) {}
}

impl ConfiguredClose {
    pub async fn next(&mut self) -> Result<Option<i64>, SequenceError> { Ok(None) }
    pub fn close(self, mode: i64) -> i64 { mode }
}
