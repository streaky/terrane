// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: parents/base.trn
// Namespace: parents
async fn first() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(11_i128);
}
async fn second() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(22_i128);
}
#[derive(Clone)]
pub struct Base {}
impl Base {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub async fn inherited(&self) -> terrane_int_support::Int {
        let mut pending: std::pin::Pin<
            Box<dyn Future<Output = terrane_int_support::Int> + Send + '_>,
        >;
        let before: terrane_int_support::Int;
        let after: terrane_int_support::Int;
        pending = Box::pin(first());
        before = __terrane_await(pending).await;
        pending = Box::pin(second());
        after = __terrane_await(pending).await;
        return &before + &after;
    }
    pub async fn __terrane_shared_async_inherited(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) -> terrane_int_support::Int {
        let mut pending: std::pin::Pin<
            Box<dyn Future<Output = terrane_int_support::Int> + Send + '_>,
        >;
        let before: terrane_int_support::Int;
        let after: terrane_int_support::Int;
        pending = Box::pin(first());
        before = __terrane_await(pending).await;
        pending = Box::pin(second());
        after = __terrane_await(pending).await;
        return &before + &after;
    }
}
// Source: src/main.trn
// Namespace: app
async fn third() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(30_i128);
}
async fn fourth() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(40_i128);
}
#[derive(Clone)]
pub struct Leaf {}
impl Leaf {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub async fn inherited(&self) -> terrane_int_support::Int {
        let mut pending: std::pin::Pin<
            Box<dyn Future<Output = terrane_int_support::Int> + Send + '_>,
        >;
        let before: terrane_int_support::Int;
        let after: terrane_int_support::Int;
        pending = Box::pin(first());
        before = __terrane_await(pending).await;
        pending = Box::pin(second());
        after = __terrane_await(pending).await;
        return &before + &after;
    }
    pub async fn __terrane_shared_async_inherited(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) -> terrane_int_support::Int {
        let mut pending: std::pin::Pin<
            Box<dyn Future<Output = terrane_int_support::Int> + Send + '_>,
        >;
        let before: terrane_int_support::Int;
        let after: terrane_int_support::Int;
        pending = Box::pin(first());
        before = __terrane_await(pending).await;
        pending = Box::pin(second());
        after = __terrane_await(pending).await;
        return &before + &after;
    }
    pub async fn own(&self) -> terrane_int_support::Int {
        let mut pending: std::pin::Pin<
            Box<dyn Future<Output = terrane_int_support::Int> + Send + '_>,
        >;
        let before: terrane_int_support::Int;
        let after: terrane_int_support::Int;
        pending = Box::pin(third());
        before = __terrane_await(pending).await;
        pending = Box::pin(fourth());
        after = __terrane_await(pending).await;
        return &before + &after;
    }
    pub async fn __terrane_shared_async_own(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) -> terrane_int_support::Int {
        let mut pending: std::pin::Pin<
            Box<dyn Future<Output = terrane_int_support::Int> + Send + '_>,
        >;
        let before: terrane_int_support::Int;
        let after: terrane_int_support::Int;
        pending = Box::pin(third());
        before = __terrane_await(pending).await;
        pending = Box::pin(fourth());
        after = __terrane_await(pending).await;
        return &before + &after;
    }
}
fn main() {
    __terrane_run(async move {
        let value: Leaf;
        value = Leaf::terrane_construct();
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_await((&value)
            .inherited()). await)
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_await((&value).own()).
            await)
        );
    });
}
