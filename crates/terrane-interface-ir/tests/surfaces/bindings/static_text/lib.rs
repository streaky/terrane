pub struct HeaderValue(&'static str);
impl HeaderValue {
    pub fn from_static(value: &'static str) -> Self { Self(value) }
}
