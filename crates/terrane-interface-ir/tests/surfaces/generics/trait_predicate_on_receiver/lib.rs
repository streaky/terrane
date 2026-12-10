pub struct Token;
pub struct OwnedToken;
pub trait Contains<T> { fn contains(&self, value: T) -> bool; }
impl Contains<&Token> for Token { fn contains(&self, _value: &Token) -> bool { true } }
impl Contains<OwnedToken> for Token { fn contains(&self, _value: OwnedToken) -> bool { true } }
impl Token {
    pub fn contains<T>(&self, value: T) -> bool
    where Self: Contains<T>,
    { <Self as Contains<T>>::contains(self, value) }
}
