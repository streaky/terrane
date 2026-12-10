pub struct Message(Vec<u8>);
impl Message {
    pub fn into_data(self) -> Vec<u8> { self.0 }
}
