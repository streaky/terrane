pub fn apply_mutable<F: FnMut(i64) -> i64 + Send + 'static>(value: i64, mut callback: F) -> i64 {
    callback(value)
}
