pub struct Wrapped<T>(T);
pub struct Overridden;
pub trait NativeValue {
    type Owner: From<u8>;
    fn owner_value(&self) -> Self::Owner { Self::Owner::from(5) }
}
impl<T: From<u8>> NativeValue for Wrapped<T> { type Owner = T; }
impl NativeValue for Overridden {
    type Owner = u8;
    fn owner_value(&self) -> Self::Owner { 19 }
}
