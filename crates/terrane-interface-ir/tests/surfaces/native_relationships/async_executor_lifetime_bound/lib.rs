use std::marker::PhantomData;

pub struct SqlToken(String);
pub struct Arguments(Vec<i64>);
pub struct Connection(Vec<i64>);
pub struct Store;
pub struct StoreResult(u64);
pub struct StoreRow(i64);
pub struct QueryError;

impl StoreResult {
    pub fn rows_affected(&self) -> u64 { self.0 }
}
impl StoreRow {
    pub fn value(&self) -> i64 { self.0 }
}

pub trait IntoArguments<DB: Database>: Send {
    fn into_values(self) -> Vec<i64>;
}
impl IntoArguments<Store> for Arguments {
    fn into_values(self) -> Vec<i64> { self.0 }
}

pub trait Database: Sized {
    type QueryResult;
    type Row;
    fn query_result(rows_affected: u64) -> Self::QueryResult;
    fn row(value: i64) -> Self::Row;
}
impl Database for Store {
    type QueryResult = StoreResult;
    type Row = StoreRow;
    fn query_result(rows_affected: u64) -> Self::QueryResult { StoreResult(rows_affected) }
    fn row(value: i64) -> Self::Row { StoreRow(value) }
}

pub trait Executor<'c> {
    type Database: Database;
    fn connection(self) -> &'c mut Connection;
}
impl<'c> Executor<'c> for &'c mut Connection {
    type Database = Store;
    fn connection(self) -> &'c mut Connection { self }
}

pub struct Query<'q, DB: Database, A> {
    sql: SqlToken,
    arguments: A,
    persistent: bool,
    marker: PhantomData<(&'q (), DB)>,
}

pub fn query_with<'q, DB: Database, A: IntoArguments<DB>>(sql: SqlToken, arguments: A) -> Query<'q, DB, A> {
    Query { sql, arguments, persistent: true, marker: PhantomData }
}

impl<'q, DB: Database, A: 'q + IntoArguments<DB>> Query<'q, DB, A> {
    pub fn persistent(mut self, persistent: bool) -> Self {
        self.persistent = persistent;
        self
    }

    pub async fn execute<'e, 'c: 'e, E>(self, executor: E) -> Result<DB::QueryResult, QueryError>
    where
        'q: 'e,
        A: 'e,
        E: Executor<'c, Database = DB>,
    {
        if self.sql.0 != "insert" {
            return Err(QueryError);
        }
        let rows = &mut executor.connection().0;
        let before = rows.len();
        rows.extend(self.arguments.into_values());
        Ok(DB::query_result((rows.len() - before) as u64))
    }

    pub async fn fetch_one<'e, 'c: 'e, E>(self, executor: E) -> Result<DB::Row, QueryError>
    where
        'q: 'e,
        A: 'e,
        E: Executor<'c, Database = DB>,
    {
        if self.sql.0 != "select" {
            return Err(QueryError);
        }
        executor.connection().0.first().copied().map(DB::row).ok_or(QueryError)
    }
}
