pub struct Wrapped<T>(T);
pub trait NativeValue {
    fn selected<U: From<u8>>(&self) -> U { U::from(7) }
}
impl<T: From<u8>> NativeValue for Wrapped<T> {}
