// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
#[derive(Clone)]
pub struct TerraneNsAppBoxIdentity2F61707000426F78<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub value: Option<TerraneType54>,
}
impl<TerraneType54> TerraneNsAppBoxIdentity2F61707000426F78<TerraneType54> {
    pub fn terrane_construct(value: TerraneType54) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_phantom: std::marker::PhantomData,
            value: None,
        };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: TerraneType54) {
        {
            let __terrane_value: TerraneType54 = value;
            self.value = Some(__terrane_value);
        }
    }
    pub fn take(mut self) -> TerraneType54 {
        return self.value.take().expect("required field initialized");
    }
}
fn unbox<TerraneType54>(
    __trn_626f78: TerraneNsAppBoxIdentity2F61707000426F78<TerraneType54>,
) -> TerraneType54 {
    return __trn_626f78.take();
}
fn main() {
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_owner_0 =
        unbox(TerraneNsAppBoxIdentity2F61707000426F78:: < Holder >
        ::terrane_construct(__terrane_raised(terrane_static_trn_486f6c646572_new(),
        0 /* terrane-site: src/main.trn:16:47-16:59 */)));
        terrane_int_support::Int::from_u128(match &__terrane_receiver_owner_0 {
        __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 1 /* terrane-site: src/main.trn:16:11-16:73 */) } as u128) })
    );
}
