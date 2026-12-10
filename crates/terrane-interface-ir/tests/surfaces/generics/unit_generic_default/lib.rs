pub struct Builder<S = ()>(std::marker::PhantomData<S>);
impl<S> Builder<S> {
    pub fn new() -> Self { Self(std::marker::PhantomData) }
}
pub fn bool_builder() -> Builder<bool> { Builder::new() }
