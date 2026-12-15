// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn selected<TerraneType54, TerraneType55>(
    ignored: TerraneType55,
    value: TerraneType54,
) -> TerraneType54 {
    let _ = &ignored;
    return value;
}
fn main() {
    let y: terrane_query_witness::Holder;
    y = {
        let __terrane_shared_argument_0 = __terrane_raised(
            terrane_static_trn_486f6c646572_new(),
            0 /* terrane-site: src/main.trn:9:26-9:38 */,
        );
        let __terrane_shared_argument_1 = __terrane_raised(
            terrane_static_trn_4f74686572_new(),
            1 /* terrane-site: src/main.trn:9:52-9:63 */,
        );
        selected(__terrane_shared_argument_1, __terrane_shared_argument_0)
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &y { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 2 /* terrane-site: src/main.trn:10:11-10:23 */) } as u128) })
    );
}
