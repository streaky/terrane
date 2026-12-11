pub struct Token;
impl std::str::FromStr for Token {
    type Err = std::io::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value == "good" { Ok(Token) } else { Err(std::io::Error::other("bad token")) }
    }
}
