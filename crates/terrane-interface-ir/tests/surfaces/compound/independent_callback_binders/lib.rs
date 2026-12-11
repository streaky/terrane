pub fn transform<T, U, F>(value: T, callback: F) -> U
where
    F: Fn(T) -> U,
{
    callback(value)
}
