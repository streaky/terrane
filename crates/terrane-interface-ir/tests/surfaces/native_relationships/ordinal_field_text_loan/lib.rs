pub struct OriginalTarget(pub RequestTarget);
pub struct RequestTarget(String);

impl OriginalTarget {
    pub fn new(path: &str) -> Self { Self(RequestTarget(path.to_owned())) }
}

impl RequestTarget {
    pub fn path(&self) -> &str { &self.0 }
}
