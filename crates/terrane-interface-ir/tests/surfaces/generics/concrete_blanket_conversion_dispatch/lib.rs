pub struct Token;
pub struct Element;
impl From<Token> for Element { fn from(_: Token) -> Self { Element } }
