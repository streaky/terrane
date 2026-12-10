pub struct Builder(u8);

impl Builder {
    pub fn set(&mut self, value: u8) {
        self.0 = value;
    }
}
