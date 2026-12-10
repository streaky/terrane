pub struct Moment(u64);

impl Moment {
    pub fn from_seconds(seconds: u64) -> Self { Self(seconds) }
    pub fn seconds(&self) -> u64 { self.0 }
}
