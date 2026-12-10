pub struct Octets(Vec<u8>);

impl Octets {
    pub fn select(&self, index: usize) -> std::io::Result<Option<&[u8]>> {
        if index > self.0.len() {
            Err(std::io::Error::other("invalid offset"))
        } else {
            Ok(self.0.get(index..).filter(|tail| !tail.is_empty()))
        }
    }
}
