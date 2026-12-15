// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn pick<'a, TerraneType54>(value: &'a TerraneType54) -> &'a TerraneType54 {
    return value;
}
fn main() {
    let h: Holder;
    let y: &terrane_query_witness::Holder;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),
        0 /* terrane-site: src/main.trn:9:7-9:19 */,
    );
    y = pick(&h);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &* y { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 1 /* terrane-site: src/main.trn:11:11-11:23 */) } as u128) })
    );
}
