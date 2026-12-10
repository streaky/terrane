use std::sync::mpsc::{SyncSender, TrySendError};

#[derive(Debug)]
pub struct SinkError;

impl std::fmt::Display for SinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("sink failure")
    }
}

impl std::error::Error for SinkError {}

pub struct Outgoing(SyncSender<String>);

impl Outgoing {
    pub async fn send(&mut self, value: String) -> Result<bool, SinkError> {
        match self.0.try_send(value) {
            Ok(()) => Ok(true),
            Err(TrySendError::Disconnected(_)) => Ok(false),
            Err(TrySendError::Full(_)) => std::future::pending().await,
        }
    }

    pub async fn flush(&mut self) -> Result<bool, SinkError> { Ok(true) }

    pub async fn close(self) -> Result<bool, SinkError> { drop(self); Ok(true) }
}
