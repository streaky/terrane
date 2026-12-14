// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: references-provenance
fn main() {
    let values: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<terrane_int_support::Int>>,
    >;
    let owner: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<terrane_int_support::Int>>,
    >;
    let observer: std::sync::Weak<
        TerraneSharedCell<terrane_collection_support::List<terrane_int_support::Int>>,
    >;
    let owned: terrane_collection_support::List<terrane_int_support::Int>;
    let transferred: terrane_collection_support::List<terrane_int_support::Int>;
    values = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(vec![terrane_int_support::Int::from(1_i128)]),
        ),
    );
    owner = values.clone();
    observer = std::sync::Arc::downgrade(&values.clone());
    {
        let __terrane_owner_0 = owner.clone();
        let __terrane_collection_argument_0 = terrane_int_support::Int::from(2_i128);
        __terrane_owner_0
            .lock()
            .expect("shared reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    println!(
        "{}{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_1 = &values;
        let __terrane_read_guard_2 = __terrane_owner_1.lock()
        .expect("reference lock poisoned");
        terrane_int_support::Int::from(__terrane_read_guard_2.length()) }),
        terrane_scalar_support::scalar_text(&{ let __terrane_owner_3 = (&observer)
        .upgrade().expect("reference expired"); { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
        0 /* terrane-site: case.trn:9:34-9:35 */); __terrane_raised(__terrane_owner_3
        .lock().expect("reference lock poisoned").get_or_error(__terrane_index),
        1 /* terrane-site: case.trn:9:25-9:36 */) } })
    );
    owned = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(9_i128)]);
    transferred = owned;
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:12:22-12:23 */); __terrane_raised(transferred
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:12:10-12:24 */) })
    );
}
