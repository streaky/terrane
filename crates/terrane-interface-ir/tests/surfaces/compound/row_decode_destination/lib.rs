pub struct QueryError;
pub trait Decode<'r, DB>: Sized { fn decode(value: &'r [u8]) -> Self; }
pub trait NativeType<DB> {}
pub trait ColumnIndex<R: ?Sized> { fn name(&self) -> &str; }
impl<R: ?Sized> ColumnIndex<R> for &str { fn name(&self) -> &str { self } }
pub trait RowAccess: 'static {
    type Database;
    fn raw(&self, name: &str) -> Result<&[u8], QueryError>;
    fn try_get<'r, T, I>(&'r self, column: I) -> Result<T, QueryError>
    where T: Decode<'r, Self::Database> + NativeType<Self::Database>, I: ColumnIndex<Self>, Self: Sized {
        Ok(T::decode(self.raw(column.name())?))
    }
}
pub struct Store;
pub struct Row(Vec<u8>);
impl RowAccess for Row {
    type Database = Store;
    fn raw(&self, _: &str) -> Result<&[u8], QueryError> { Ok(&self.0) }
}
impl NativeType<Store> for Vec<u8> {}
impl<'r> Decode<'r, Store> for Vec<u8> { fn decode(value: &'r [u8]) -> Self { value.to_vec() } }
