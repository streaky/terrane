pub use provider::MutableValue;

pub struct Mutator(u8);

impl Mutator {
    pub fn new(value: u8) -> Self { Self(value) }
    pub fn value(&self) -> u8 { self.0 }
}

impl MutableValue for Mutator {
    fn update(&mut self, amount: u8) -> Result<u8, provider::NativeFailure> {
        if amount == 0 {
            return Err(std::io::Error::other("zero update rejected").into());
        }
        self.0 += amount;
        Ok(self.0)
    }
}
