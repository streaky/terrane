use std::future::Future;

pub async fn open_async<T, F, Fut>(value: T, callback: F) -> T
where
    F: FnOnce(T) -> Fut,
    Fut: Future<Output = T>,
{
    callback(value).await
}
