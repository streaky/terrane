// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn wrap<'loan_arg0: 'loan_result, 'loan_result: 'loan_arg0>(
    items: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
    >,
) -> terrane_collection_support::List<
    std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_result String>>,
    >,
> {
    return terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(vec![items.clone()]);
}
fn main() {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let stash: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    stash = wrap(handle.clone());
    {
        let __terrane_owner_0 = bag.clone();
        let __terrane_collection_argument_0 = loan;
        __terrane_owner_0
            .lock()
            .expect("reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_1 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:15:18-15:19 */); __terrane_raised(stash
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:15:12-15:20 */) };
        let __terrane_read_guard_2 = __terrane_owner_1.lock()
        .expect("shared reference lock poisoned");
        terrane_int_support::Int::from(__terrane_read_guard_2.length()) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_3 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:16:18-16:19 */); __terrane_raised(stash
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:16:12-16:20 */) };
        { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
        4 /* terrane-site: case.trn:16:21-16:22 */);
        __terrane_raised(__terrane_owner_3.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        5 /* terrane-site: case.trn:16:12-16:23 */) } })
    );
}
