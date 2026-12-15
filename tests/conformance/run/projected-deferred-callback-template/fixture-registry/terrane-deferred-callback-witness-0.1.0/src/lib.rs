pub fn produce<T, F>(callback: F) -> T
where
    F: Fn() -> T,
{
    callback()
}

pub fn transform<T, U, F>(value: T, callback: F) -> U
where
    F: Fn(T) -> U,
{
    callback(value)
}

pub fn sum_pair<F: Fn(i64) -> i64>(callback: F) -> i64 {
    callback(1) + callback(2)
}
