pub struct Holder<A>(A);
impl<A> Holder<A> {
    pub fn with_owner<U: From<A>>(value: A) -> U { U::from(value) }
}
