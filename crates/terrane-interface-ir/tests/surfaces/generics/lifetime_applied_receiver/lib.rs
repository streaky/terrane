pub struct Holder(String);

#[derive(Clone, Copy)]
pub struct GenericView<'a, T>(&'a str, std::marker::PhantomData<T>);
impl Holder {
    pub fn new() -> Self { Self(String::from("hello")) }
    pub fn generic_copy(&self) -> GenericView<'_, i64> {
        GenericView(&self.0, std::marker::PhantomData)
    }
}
impl<T> GenericView<'_, T> {
    pub fn size(self) -> usize { self.0.len() }
}
