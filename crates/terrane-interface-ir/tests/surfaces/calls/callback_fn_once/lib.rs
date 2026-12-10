pub fn apply_once<F: FnOnce(String) -> String + Send + 'static>(value: String, callback: F) -> String {
    callback(value)
}
