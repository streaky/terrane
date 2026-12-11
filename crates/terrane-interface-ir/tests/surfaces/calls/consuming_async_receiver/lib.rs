#[derive(Debug)]
pub struct LifecycleError;

impl std::fmt::Display for LifecycleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("closed connection failed")
    }
}

impl std::error::Error for LifecycleError {}

pub struct Connection(std::fs::File);

impl Connection {
    pub async fn close(self) -> Result<(), LifecycleError> {
        self.0.sync_all().map_err(|_| LifecycleError)
    }
}
