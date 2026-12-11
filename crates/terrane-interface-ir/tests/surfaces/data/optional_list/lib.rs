pub struct AlphaReply(i64);
impl AlphaReply {
    pub fn value(&self) -> i64 { self.0 }
}
pub fn maybe(present: bool) -> Option<Vec<AlphaReply>> {
    present.then(|| vec![AlphaReply(1)])
}
