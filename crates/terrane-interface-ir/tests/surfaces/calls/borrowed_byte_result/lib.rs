pub struct Octets(Vec<u8>);

impl Octets {
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}
