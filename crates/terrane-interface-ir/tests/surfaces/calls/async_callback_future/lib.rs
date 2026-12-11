use std::future::Future;

pub async fn apply_async<F, Fut>(value: String, callback: F) -> String
where
    F: Fn(String) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = String> + Send + 'static,
{
    callback(value).await
}
