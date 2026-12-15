// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn convert(value: terrane_int_support::Int) -> Holder {
    let _ = &value;
    return __terrane_raised(
        terrane_static_trn_486f6c646572_new(),
        0 /* terrane-site: src/main.trn:7:12-7:24 */,
    );
}
fn apply<TerraneType54, TerraneType55>(
    value: TerraneType54,
    transform: std::sync::Arc<dyn Fn(TerraneType54) -> TerraneType55 + Send + Sync>,
) -> TerraneType55 {
    return transform(value);
}
fn main() {
    let value: Holder;
    value = apply(terrane_int_support::Int::from(1_i128), std::sync::Arc::new(convert));
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &value { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 1 /* terrane-site: src/main.trn:14:13-14:29 */) } as u128) })
    );
}
