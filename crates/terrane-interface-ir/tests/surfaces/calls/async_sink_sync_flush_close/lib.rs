use std::collections::VecDeque;

#[derive(Debug)]
pub struct SinkError;

impl std::fmt::Display for SinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("queue sink failure")
    }
}

impl std::error::Error for SinkError {}

pub struct QueueSink(VecDeque<String>);

impl QueueSink {
    pub async fn send(&mut self, value: String) -> Result<bool, SinkError> {
        self.0.push_back(value);
        Ok(true)
    }

    pub fn flush(&mut self) -> Result<i64, SinkError> { Ok(self.0.len() as i64) }

    pub fn close(self) -> Result<String, SinkError> {
        Ok(self.0.into_iter().collect::<Vec<_>>().join("|"))
    }
}
