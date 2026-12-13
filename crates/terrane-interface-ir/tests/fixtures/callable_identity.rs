pub fn separate<L: Fn(i64) -> i64, R: Fn(i64) -> i64>(left: L, right: R) -> i64 {
    right(left(0))
}

pub fn correlated<F: Fn(i64) -> i64>(left: F, right: F) -> i64 {
    right(left(0))
}

pub async fn correlated_future<L, R, Fut>(left: L, right: R) -> i64
where
    L: FnOnce() -> Fut,
    R: FnOnce() -> Fut,
    Fut: Future<Output = i64>,
{
    left().await + right().await
}

pub fn shared_once(callback: std::sync::Arc<dyn FnOnce()>) {
    drop(callback);
}

pub fn dependent_trait_object<F: Fn()>(first: F, second: Box<dyn Fn(F)>) {
    second(first);
}
