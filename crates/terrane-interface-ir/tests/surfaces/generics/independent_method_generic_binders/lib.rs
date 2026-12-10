pub trait Sample { fn sample() -> Self; }
pub struct Holder<T__Inner>(T__Inner);
impl<A> Holder<A> {
    pub fn make<T__Inner: Sample>() -> T__Inner { T__Inner::sample() }
}
