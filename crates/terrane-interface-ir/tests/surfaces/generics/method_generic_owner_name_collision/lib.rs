pub struct Holder<T__Inner>(T__Inner);
impl<A> Holder<A> {
    pub fn make<T__Inner: Default>() -> T__Inner { T__Inner::default() }
}
