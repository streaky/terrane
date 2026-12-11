pub struct ReasonPhrase(String);

impl ReasonPhrase {
    pub fn new(text: &str) -> Self { Self(text.to_owned()) }
    pub fn get(&self) -> Option<&str> { (!self.0.is_empty()).then_some(self.0.as_str()) }
}
