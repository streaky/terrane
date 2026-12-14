// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn keep<'loan_arg0: 'loan_arg1, 'loan_arg1: 'loan_arg0>(
    items: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
    >,
    stash: &mut terrane_collection_support::List<
        std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_arg1 String>>,
        >,
    >,
) -> terrane_int_support::Int {
    {
        let __terrane_collection_argument_0 = items.clone();
        stash.append(__terrane_collection_argument_0);
    };
    return {
        let __terrane_owner_0 = &items;
        let __terrane_read_guard_1 = __terrane_owner_0
            .lock()
            .expect("shared reference lock poisoned");
        terrane_int_support::Int::from(__terrane_read_guard_1.length())
    };
}
fn forward<'loan_arg0: 'loan_arg1, 'loan_arg1: 'loan_arg0>(
    stash: &mut terrane_collection_support::List<
        std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
        >,
    >,
    items: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_arg1 String>>,
    >,
) -> terrane_int_support::Int {
    return keep(items.clone(), &mut *stash);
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
    let mut stash: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let writer: &mut terrane_collection_support::List<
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
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    writer = &mut stash;
    println!(
        "{}", terrane_scalar_support::scalar_text(&forward(&mut * writer, handle
        .clone()))
    );
    {
        let __terrane_owner_2 = bag.clone();
        let __terrane_collection_argument_0 = loan;
        __terrane_owner_2
            .lock()
            .expect("reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_3 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:21:18-21:19 */); __terrane_raised(stash
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:21:12-21:20 */) };
        let __terrane_read_guard_4 = __terrane_owner_3.lock()
        .expect("shared reference lock poisoned");
        terrane_int_support::Int::from(__terrane_read_guard_4.length()) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_5 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:22:18-22:19 */); __terrane_raised(stash
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:22:12-22:20 */) };
        { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
        4 /* terrane-site: case.trn:22:21-22:22 */);
        __terrane_raised(__terrane_owner_5.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        5 /* terrane-site: case.trn:22:12-22:23 */) } })
    );
    println!("{}", terrane_scalar_support::scalar_text(&keep(bag.clone(), &mut stash)));
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(stash
        .length()))
    );
}
