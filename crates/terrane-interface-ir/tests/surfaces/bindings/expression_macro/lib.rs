pub fn sum() -> i64 { 99 }
#[macro_export]
macro_rules! sum {
    ($($value:expr),* $(,)?) => { 0_i64 $(+ $value)* };
}
