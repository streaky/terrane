// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: helpers/maker.trn
// Namespace: helpers
fn make() -> Holder {
    return __terrane_raised(
        terrane_static_trn_486f6c646572_new(),
        0 /* terrane-site: helpers/maker.trn:6:10-6:17 */,
    );
}
// Source: src/main.trn
// Namespace: app
fn same(h: Holder) -> Holder {
    return h;
}
fn main() {
    let y: Holder;
    y = same(make());
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &y { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 1 /* terrane-site: src/main.trn:11:11-11:23 */) } as u128) })
    );
}
