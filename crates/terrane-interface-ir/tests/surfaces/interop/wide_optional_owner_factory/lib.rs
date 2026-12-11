pub struct Number { _value: u64 }

impl Number {
    pub fn from_u128(value: u128) -> Option<Self> {
        u64::try_from(value).ok().map(|value| Self { _value: value })
    }
}
