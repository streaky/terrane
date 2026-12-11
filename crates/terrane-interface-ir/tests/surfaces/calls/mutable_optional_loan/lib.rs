pub struct HeaderValue(bool);
pub struct HeaderMap(std::collections::HashMap<String, HeaderValue>);

impl HeaderValue {
    pub fn set_sensitive(&mut self, sensitive: bool) {
        self.0 = sensitive;
    }
}

impl HeaderMap {
    pub fn get_mut(&mut self, key: impl AsRef<str>) -> Option<&mut HeaderValue> {
        self.0.get_mut(key.as_ref())
    }
}
