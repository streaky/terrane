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
    let bag: terrane_collection_support::List<&String>;
    let mut stash: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    source = String::from("local");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    remember(std::sync::Arc::new(TerraneSharedCell::new(bag)), &mut stash);
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_0 =
        __terrane_raised(stash
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:19:12-19:20 */)), 0 /* terrane-site: case.trn:19:12-19:20 */); __terrane_raised(__terrane_owner_0.lock()
        .expect("shared reference lock poisoned")
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: case.trn:19:12-19:23 */)), 1 /* terrane-site: case.trn:19:12-19:23 */) })
    );
}
fn main() {
    let mut stash: terrane_collection_support::List<String>;
    local();
    stash = terrane_collection_support::List::<String>::new(Vec::new());
    snapshot(&mut stash);
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(stash
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:25:12-25:20 */)), 2 /* terrane-site: case.trn:25:12-25:20 */))
    );
}
