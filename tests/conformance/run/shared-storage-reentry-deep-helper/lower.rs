// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: reentry-deep-helper
#[derive(Clone)]
pub struct Base {
    pub count: terrane_int_support::Int,
}
impl Base {
    pub fn terrane_construct() -> Self {
        Self {
            count: terrane_int_support::Int::from(5_i128),
        }
    }
    pub fn peek(
        &self,
        other: std::sync::Arc<TerraneSharedCell<Base>>,
    ) -> terrane_int_support::Int {
        return {
            let __terrane_snapshot = other
                .lock()
                .expect("shared reference lock poisoned")
                .count
                .clone();
            __terrane_snapshot
        };
    }
}
fn inner(
    first: std::sync::Arc<TerraneSharedCell<Base>>,
    second: std::sync::Arc<TerraneSharedCell<Base>>,
) -> terrane_int_support::Int {
    return {
        let __terrane_owner_1 = first.clone();
        let __terrane_shared_argument_0 = second.clone();
        let __terrane_shared_argument_1 = __terrane_shared_argument_0;
        let __terrane_call_result = __terrane_owner_1
            .lock()
            .expect("shared reference lock poisoned")
            .peek(__terrane_shared_argument_1);
        __terrane_call_result
    };
}
fn middle(
    left: std::sync::Arc<TerraneSharedCell<Base>>,
    right: std::sync::Arc<TerraneSharedCell<Base>>,
) -> terrane_int_support::Int {
    return {
        let __terrane_shared_argument_0 = right.clone();
        let __terrane_shared_argument_1 = left.clone();
        inner(__terrane_shared_argument_1, __terrane_shared_argument_0)
    };
}
fn outer(
    alpha: std::sync::Arc<TerraneSharedCell<Base>>,
    beta: std::sync::Arc<TerraneSharedCell<Base>>,
) -> terrane_int_support::Int {
    return {
        let __terrane_shared_argument_0 = beta.clone();
        let __terrane_shared_argument_1 = alpha.clone();
        middle(__terrane_shared_argument_1, __terrane_shared_argument_0)
    };
}
fn main() {
    let a: std::sync::Arc<TerraneSharedCell<Base>>;
    let held: std::sync::Arc<TerraneSharedCell<Base>>;
    a = std::sync::Arc::new(TerraneSharedCell::new(Base::terrane_construct()));
    held = a.clone();
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_shared_argument_0 =
        held.clone(); let __terrane_shared_argument_1 = held.clone();
        outer(__terrane_shared_argument_1, __terrane_shared_argument_0) })
    );
}
