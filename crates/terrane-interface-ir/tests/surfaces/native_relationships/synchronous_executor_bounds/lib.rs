use std::marker::PhantomData;

pub struct Database;
pub struct Connection(i64);
pub struct Query;

pub trait Executor<'connection> {
    type Database;
    fn execute(self) -> i64;
}

impl<'connection> Executor<'connection> for &mut Connection {
    type Database = Database;
    fn execute(self) -> i64 {
        self.0 += 1;
        self.0
    }
}

impl Query {
    pub fn fetch<'connection, E>(self, executor: E) -> i64
    where
        E: Executor<'connection, Database = Database>,
    {
        executor.execute()
    }

    pub fn fetch_outlives<'executor, 'connection: 'executor, E>(self, executor: E) -> i64
    where
        E: 'executor + Executor<'connection, Database = Database>,
    {
        executor.execute()
    }
}

pub trait DatabaseKind {}
impl DatabaseKind for Database {}

pub struct OwnerQuery<DB: DatabaseKind>(PhantomData<DB>);

impl<DB: DatabaseKind> OwnerQuery<DB>
where
    for<'connection> &'connection mut Connection: Executor<'connection, Database = DB>,
{
    pub fn fetch<'connection, E>(self, executor: E) -> i64
    where
        E: Executor<'connection, Database = DB>,
    {
        executor.execute()
    }
}

pub trait Advance {
    fn advance(&mut self) -> i64;
}

impl Advance for Connection {
    fn advance(&mut self) -> i64 {
        self.0 += 1;
        self.0
    }
}

pub fn advance<T: Advance>(connection: &mut T) -> i64 { connection.advance() }

pub trait View {
    fn read(&self) -> i64;
}

impl View for Connection {
    fn read(&self) -> i64 { self.0 }
}

pub fn observed<T: View>(connection: &T) -> i64 { connection.read() }

pub fn outlives<'region, T: 'region>(_value: T) -> i64 { 0 }
