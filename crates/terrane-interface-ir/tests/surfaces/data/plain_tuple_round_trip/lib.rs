pub fn pair() -> (bool, bool) { (true, false) }
pub fn pair_code(value: (bool, bool)) -> u8 { u8::from(value.0) * 2 + u8::from(value.1) }
