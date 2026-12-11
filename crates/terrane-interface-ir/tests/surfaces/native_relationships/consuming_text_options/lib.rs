#[derive(Clone)]
pub struct Options;

impl Options {
    pub fn with_label(self, label: impl AsRef<str>) -> String { label.as_ref().to_owned() }
    pub fn with_borrowed_label(self, label: &str) -> String { label.to_owned() }
    pub fn with_string_ref(self, label: &String) -> String { label.clone() }
}
