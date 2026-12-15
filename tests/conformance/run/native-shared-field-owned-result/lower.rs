// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
pub struct Wrapped {
    pub inner: Option<Holder>,
}
impl Wrapped {
    pub fn terrane_construct(inner: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None };
        __terrane_constructed_value.construct(inner);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
    }
}
fn go(w: std::sync::Arc<TerraneSharedCell<Wrapped>>) {
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_0 = w.clone();
        terrane_int_support::Int::from_u128(match &__terrane_owner_0.lock()
        .expect("shared reference lock poisoned").inner.as_ref()
        .expect("required field initialized") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 0 /* terrane-site: src/main.trn:12:13-12:31 */) } as u128) })
    );
    {
        let __terrane_owner_1 = w.clone();
        match &mut __terrane_owner_1
            .lock()
            .expect("shared reference lock poisoned")
            .inner
            .as_mut()
            .expect("required field initialized")
        {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),
                    1 /* terrane-site: src/main.trn:13:5-13:18 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_2 = w.clone();
        terrane_int_support::Int::from_u128(match &__terrane_owner_2.lock()
        .expect("shared reference lock poisoned").inner.as_ref()
        .expect("required field initialized") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 2 /* terrane-site: src/main.trn:14:13-14:31 */) } as u128) })
    );
}
fn main() {
    let w: std::sync::Arc<TerraneSharedCell<Wrapped>>;
    w = std::sync::Arc::new(
        TerraneSharedCell::new(
            Wrapped::terrane_construct(
                __terrane_raised(
                    terrane_static_trn_486f6c646572_new(),
                    3 /* terrane-site: src/main.trn:17:28-17:40 */,
                ),
            ),
        ),
    );
    go(w.clone());
}
