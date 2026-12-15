// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn make(present: bool) -> Option<Holder> {
    if present {
        return Some(
            __terrane_raised(
                terrane_static_trn_486f6c646572_new(),
                0 /* terrane-site: src/main.trn:7:12-7:24 */,
            ),
        );
    }
    return None;
}
fn main() {
    let y: Option<Holder>;
    y = make(true);
    if (&y).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&{
            terrane_int_support::Int::from_u128(match &match &y { Some(value) => value, _
            => unreachable!("flow-proven storage refinement") } { __terrane_receiver =>
            __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
            __terrane_receiver.label_len())).map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::label_len")), 1 /* terrane-site: src/main.trn:13:13-13:25 */) } as u128) })
        );
    }
}
