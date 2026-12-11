use std::path::{Path, PathBuf};

pub struct Options(PathBuf);
pub struct Connection(PathBuf);
pub struct Error;

impl Options {
    pub fn filename(mut self, filename: impl AsRef<Path>) -> Self {
        self.0 = filename.as_ref().to_owned();
        self
    }
}

pub trait ConnectOptions {
    type Connection;
    fn connect(&self) -> impl Future<Output = Result<Self::Connection, Error>> + Send + '_;
}

impl ConnectOptions for Options {
    type Connection = Connection;
    async fn connect(&self) -> Result<Self::Connection, Error> {
        if self.0.as_os_str().is_empty() { Err(Error) } else { Ok(Connection(self.0.clone())) }
    }
}

impl Connection {
    pub fn filename(&self) -> &Path { &self.0 }
}
