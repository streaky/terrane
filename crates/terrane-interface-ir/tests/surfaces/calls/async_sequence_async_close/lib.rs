use std::collections::VecDeque;

#[derive(Debug)]
pub struct SequenceError;

impl std::fmt::Display for SequenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("remote protocol failure")
    }
}

impl std::error::Error for SequenceError {}

pub struct TokioSequence { steps: VecDeque<Result<i64, SequenceError>>, pending: bool }

impl TokioSequence {
    pub async fn next(&mut self) -> Result<Option<i64>, SequenceError> {
        if self.pending { return std::future::pending().await; }
        self.steps.pop_front().transpose()
    }

    pub async fn close(self) -> Result<bool, SequenceError> { Ok(!self.pending) }
}
