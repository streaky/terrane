pub struct Payload(i32);
pub struct Map<T>(T);
pub struct Holder(Map<Payload>);
impl Holder {
    pub fn values(&self) -> &Map<Payload> { &self.0 }
}
