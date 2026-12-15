// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
#[derive(Clone)]
pub struct Maker {}
impl Maker {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn make(&self) -> Holder {
        return __terrane_raised(
            terrane_static_trn_486f6c646572_new(),
            0 /* terrane-site: src/main.trn:7:12-7:24 */,
        );
    }
}
fn observe(maker: &Maker) {
    let y: Holder;
    y = (*maker).make();
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &y { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 1 /* terrane-site: src/main.trn:11:11-11:23 */) } as u128) })
    );
}
fn main() {
    let maker: Maker;
    maker = Maker::terrane_construct();
    observe(&maker);
}
