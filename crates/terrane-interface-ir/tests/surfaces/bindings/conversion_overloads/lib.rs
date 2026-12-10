pub struct FromText(String);
impl From<&str> for FromText {
    fn from(text: &str) -> Self { Self(text.to_owned()) }
}
impl From<String> for FromText {
    fn from(text: String) -> Self { Self(text) }
}
