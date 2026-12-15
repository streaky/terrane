// Generated deterministically by Terrane <version>.
#[path = "lower.authored/rust/direct_macro.rs"]
mod direct_macro;
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn accepts_direct_owner(value: GeneratedValue) {
    let _ = &value;
}
fn main() {
    let facade_value: GeneratedValue;
    let direct_value: i64;
    facade_value = __terrane_raised(
        terrane_static_trn_47656e65726174656456616c7565_standard(),
        0 /* terrane-site: src/main.trn:9:20-9:45 */,
    );
    direct_value = crate::direct_macro::answer();
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ terrane_int_support::Int::from(match
        &facade_value { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.value())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-reexport-facade-witness",
        "terrane_reexport_facade_witness::GeneratedValue::value")), 1 /* terrane-site: src/main.trn:12:13-12:32 */) } as i128) })
    );
    println!("{}", terrane_scalar_support::scalar_text(&direct_value));
    accepts_direct_owner(facade_value);
}
