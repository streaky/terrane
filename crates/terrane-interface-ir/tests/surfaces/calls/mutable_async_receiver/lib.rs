pub struct Builder(u8);

impl Builder {
    pub async fn advance(&mut self) -> u8 {
        self.0 += 1;
        self.0
    }
}
