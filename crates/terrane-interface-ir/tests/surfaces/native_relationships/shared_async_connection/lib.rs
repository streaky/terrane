pub use terrane_query_contract::QueryError;

pub struct ConnectionOptions;
pub struct Connection {
    rows: Vec<Vec<u8>>,
}

impl ConnectionOptions {
    pub fn new() -> Self { Self }

    pub async fn connect(&self) -> Result<Connection, QueryError> {
        std::future::ready(()).await;
        Ok(Connection { rows: Vec::new() })
    }
}
