pub struct TargetParts { _text: String }
pub struct RequestTarget { parts: Option<TargetParts> }

impl RequestTarget {
    pub fn parts(&self) -> Option<&TargetParts> {
        self.parts.as_ref()
    }
}
