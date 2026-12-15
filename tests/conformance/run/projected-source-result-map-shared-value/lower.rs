// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn get<TerraneType54>(
    values: terrane_collection_support::Map<
        String,
        std::sync::Arc<TerraneSharedCell<TerraneType54>>,
    >,
) -> std::sync::Arc<TerraneSharedCell<TerraneType54>> {
    return {
        let __terrane_key = &String::from("item");
        __terrane_raised(
            values.get_or_error(__terrane_key),
            0 /* terrane-site: src/main.trn:9:12-9:26 */,
        )
    }
        .clone();
}
fn main() {
    let values: terrane_collection_support::Map<
        String,
        std::sync::Arc<TerraneSharedCell<Holder>>,
    >;
    let value: std::sync::Arc<TerraneSharedCell<terrane_query_witness::Holder>>;
    values = terrane_collection_support::Map::<
        String,
        std::sync::Arc<TerraneSharedCell<Holder>>,
    >::new(
        vec![
            terrane_collection_support::Entry::new(String::from("item"),
            std::sync::Arc::new(TerraneSharedCell::new(__terrane_raised(terrane_static_trn_486f6c646572_new(),
            1 /* terrane-site: src/main.trn:12:70-12:82 */))))
        ],
    );
    value = get(values).clone();
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_0 = value
        .clone(); terrane_int_support::Int::from_u128(match &__terrane_owner_0.lock()
        .expect("shared reference lock poisoned") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 2 /* terrane-site: src/main.trn:14:13-14:29 */) } as u128) })
    );
}
