pub fn apply_shared<F: Fn(i64) -> i64 + Send + Sync + 'static>(value: i64, callback: F) -> i64 {
    callback(value)
}
