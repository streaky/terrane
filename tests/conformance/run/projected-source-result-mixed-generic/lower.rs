// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn keep<TerraneType54>(value: TerraneType54, unrelated: Holder) -> TerraneType54 {
    let _ = &unrelated;
    return value;
}
fn main() {
    let y: terrane_query_witness::Other;
    y = keep(
        __terrane_raised(
            terrane_static_trn_4f74686572_new(),
            0 /* terrane-site: src/main.trn:9:14-9:25 */,
        ),
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),
            1 /* terrane-site: src/main.trn:9:29-9:41 */,
        ),
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &y { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.other_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Other::other_len")), 2 /* terrane-site: src/main.trn:10:11-10:23 */) } as u128) })
    );
}
