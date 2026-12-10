#[derive(Debug)]
pub struct LookupError;

impl std::fmt::Display for LookupError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("missing key")
    }
}

impl std::error::Error for LookupError {}

pub struct Database(String);

pub async fn memory_database() -> Database { Database(String::from("answer")) }

pub struct ScalarLookup<'q> {
    database: &'q Database,
    key: String,
    value: i64,
}

pub fn lookup_scalar(database: &Database, key: String) -> ScalarLookup<'_> {
    ScalarLookup { database, key, value: 0 }
}

impl ScalarLookup<'_> {
    pub fn bind(mut self, value: i64) -> Self {
        self.value = value;
        self
    }

    pub async fn fetch_one(self) -> Result<i64, LookupError> {
        std::future::ready(()).await;
        if self.key == self.database.0 { Ok(self.value) } else { Err(LookupError) }
    }
}
