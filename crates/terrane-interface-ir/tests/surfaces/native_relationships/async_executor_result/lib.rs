use std::marker::PhantomData;

pub trait Database {
    type QueryResult;
    fn query_result(rows_affected: u64) -> Self::QueryResult;
}

pub struct Store;
pub struct StoreResult(u64);

impl StoreResult {
    pub fn rows_affected(&self) -> u64 { self.0 }
}

impl Database for Store {
    type QueryResult = StoreResult;
    fn query_result(rows_affected: u64) -> Self::QueryResult { StoreResult(rows_affected) }
}

pub struct Connection(Vec<Vec<u8>>);
pub struct QueryError;

pub trait Executor {
    type Database: Database;
    fn connection(&mut self) -> &mut Connection;
}

impl Executor for &mut Connection {
    type Database = Store;
    fn connection(&mut self) -> &mut Connection { self }
}

pub struct Query<'q, DB: Database, A> {
    operation: &'q str,
    bound: Option<Vec<u8>>,
    marker: PhantomData<(DB, A)>,
}

pub fn query(operation: &str) -> Query<'_, Store, ()> {
    Query { operation, bound: None, marker: PhantomData }
}

impl<DB: Database, A> Query<'_, DB, A> {
    pub fn bind(mut self, value: Vec<u8>) -> Self {
        self.bound = Some(value);
        self
    }

    pub async fn execute<E>(self, mut executor: E) -> Result<DB::QueryResult, QueryError>
    where
        E: Executor<Database = DB>,
    {
        if self.operation != "insert" {
            return Err(QueryError);
        }
        let value = self.bound.ok_or(QueryError)?;
        executor.connection().0.push(value);
        Ok(DB::query_result(1))
    }
}
