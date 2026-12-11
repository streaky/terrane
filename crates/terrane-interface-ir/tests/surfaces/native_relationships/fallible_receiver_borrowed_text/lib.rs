pub struct TargetParts(String);

impl TargetParts {
    pub fn text(&self) -> &str { &self.0 }

    pub fn checked_text(&self) -> std::io::Result<&str> {
        if self.0.is_ascii() {
            Ok(&self.0)
        } else {
            Err(std::io::Error::other("not ASCII"))
        }
    }
}
