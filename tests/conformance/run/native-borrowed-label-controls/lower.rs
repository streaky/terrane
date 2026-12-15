// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    let owned: Holder;
    let borrowed: Holder;
    owned = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),
        0 /* terrane-site: src/main.trn:6:13-6:25 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &owned { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 1 /* terrane-site: src/main.trn:7:13-7:29 */) } as u128) })
    );
    borrowed = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),
        2 /* terrane-site: src/main.trn:8:16-8:28 */,
    );
    observe(&borrowed);
}
fn observe(value: &Holder) {
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &* value { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 3 /* terrane-site: src/main.trn:12:13-12:29 */) } as u128) })
    );
}
