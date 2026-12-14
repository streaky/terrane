// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn snapshot(stash: &mut terrane_collection_support::List<String>) {
    let source: String;
    let loan: &String;
    source = String::from("copied");
    loan = &source;
    {
        let __terrane_collection_argument_0 = loan.clone();
        stash.append(__terrane_collection_argument_0);
    };
}
fn remember<'loan_arg0: 'loan_arg1, 'loan_arg1: 'loan_arg0>(
    items: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
    >,
    stash: &mut terrane_collection_support::List<
        std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_arg1 String>>,
        >,
    >,
) {
    {
        let __terrane_collection_argument_0 = items.clone();
        stash.append(__terrane_collection_argument_0);
    };
}
fn local() {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut stash: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    source = String::from("local");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    remember(bag.clone(), &mut stash);
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_0 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:19:18-19:19 */); __terrane_raised(stash
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:19:12-19:20 */) };
        { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:19:21-19:22 */);
        __terrane_raised(__terrane_owner_0.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        3 /* terrane-site: case.trn:19:12-19:23 */) } })
    );
}
fn main() {
    let mut stash: terrane_collection_support::List<String>;
    local();
    stash = terrane_collection_support::List::<String>::new(Vec::new());
    snapshot(&mut stash);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        4 /* terrane-site: case.trn:25:18-25:19 */); __terrane_raised(stash
        .get_or_error(__terrane_index), 5 /* terrane-site: case.trn:25:12-25:20 */) })
    );
}
