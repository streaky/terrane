use std::marker::PhantomData;

pub struct SqlToken(String);
pub struct Arguments(Vec<i64>);
pub struct Connection(Vec<i64>);
pub struct Store;
pub struct StoreResult(u64, bool);

impl StoreResult {
    pub fn rows_affected(&self) -> u64 { self.0 }
    pub fn persistent(&self) -> bool { self.1 }
}

pub trait Database {
    type QueryResult;
    fn query_result(rows_affected: u64, persistent: bool) -> Self::QueryResult;
}
impl Database for Store {
    type QueryResult = StoreResult;
    fn query_result(rows_affected: u64, persistent: bool) -> Self::QueryResult {
        StoreResult(rows_affected, persistent)
    }
}

pub trait ArgumentValues {
    fn into_values(self) -> Vec<i64>;
}
impl ArgumentValues for Arguments {
    fn into_values(self) -> Vec<i64> { self.0 }
}
pub trait IntoArguments<'q, DB: Database>: ArgumentValues + Send {}
impl<'q> IntoArguments<'q, Store> for Arguments {}

pub trait Executor {
    type Database: Database;
    fn rows(&mut self) -> &mut Vec<i64>;
}
impl Executor for &mut Connection {
    type Database = Store;
    fn rows(&mut self) -> &mut Vec<i64> { &mut self.0 }
}

pub struct Query<'q, DB: Database, A> {
    sql: SqlToken,
    arguments: A,
    persistent: bool,
    marker: PhantomData<(&'q (), DB)>,
}

pub fn query_with<'q, A: IntoArguments<'q, Store>>(sql: SqlToken, arguments: A) -> Query<'q, Store, A> {
    Query { sql, arguments, persistent: true, marker: PhantomData }
}

impl<DB: Database, A: ArgumentValues + Send> Query<'_, DB, A> {
    pub fn persistent(mut self, persistent: bool) -> Self {
        self.persistent = persistent;
        self
    }

    pub async fn execute<E: Executor<Database = DB>>(self, mut executor: E) -> DB::QueryResult {
        assert_eq!(self.sql.0, "insert");
        executor.rows().extend(self.arguments.into_values());
        DB::query_result(executor.rows().len() as u64, self.persistent)
    }
}
