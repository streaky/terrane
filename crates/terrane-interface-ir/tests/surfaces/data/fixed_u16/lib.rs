pub struct StatusCode(u16);
impl StatusCode {
    pub fn as_u16(&self) -> u16 { self.0 }
}
