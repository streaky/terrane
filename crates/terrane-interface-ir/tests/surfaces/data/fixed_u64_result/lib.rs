#[derive(Clone, Copy)]
pub struct Token;
impl Token {
    pub fn new() -> Self { Self }
    pub fn value(self) -> u64 { 42 }
}
