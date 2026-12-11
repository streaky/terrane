pub fn open_callback<T, F: Fn(T) -> T>(value: T, callback: F) -> T {
    callback(value)
}
