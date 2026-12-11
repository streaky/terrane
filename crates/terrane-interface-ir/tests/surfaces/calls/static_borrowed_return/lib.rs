pub struct ResponseCode(i64);

impl ResponseCode {
    pub fn canonical_reason(&self) -> Option<&'static str> {
        (self.0 == 200).then_some("OK")
    }
}
