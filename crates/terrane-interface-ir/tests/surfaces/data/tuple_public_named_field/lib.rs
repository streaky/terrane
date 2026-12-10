pub struct Plain { pub size: (u32, u32) }
pub fn plain_sum(value: Plain) -> u32 { value.size.0 + value.size.1 }
