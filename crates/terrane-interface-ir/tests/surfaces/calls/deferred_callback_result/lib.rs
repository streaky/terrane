pub fn produce<T, F: Fn() -> T>(callback: F) -> T {
    callback()
}
