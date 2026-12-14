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
fn repeated() {
    let mut i: terrane_int_support::Int;
    let mut source: String;
    let mut loan: &String;
    let mut bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut stash: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let mut moved: String;
    i = terrane_int_support::Int::from(0_i128);
    '__terrane_break_0: while i < terrane_int_support::Int::from(2_i128) {
        '__terrane_continue_0: {
            source = String::from("iteration");
            loan = &source;
            bag = std::sync::Arc::new(
                TerraneSharedCell::new(
                    terrane_collection_support::List::<&String>::new(vec![loan]),
                ),
            );
            handle = bag.clone();
            stash = terrane_collection_support::List::<
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&String>>,
                >,
            >::new(vec![handle.clone()]);
            println!(
                "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_2 = {
                let __terrane_index =
                __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                0 /* terrane-site: case.trn:16:22-16:23 */); __terrane_raised(stash
                .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:16:16-16:24 */) }; { let __terrane_index =
                __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                2 /* terrane-site: case.trn:16:25-16:26 */);
                __terrane_raised(__terrane_owner_2.lock()
                .expect("shared reference lock poisoned").get_or_error(__terrane_index),
                3 /* terrane-site: case.trn:16:16-16:27 */) } })
            );
            moved = source;
            println!(
                "{}{}{}", terrane_scalar_support::scalar_text(&moved), String::from(":"),
                terrane_scalar_support::scalar_text(&i)
            );
        }
        i = &i + &terrane_int_support::Int::from(1_i128);
    }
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
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    let _ = &handle;
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    println!("{}", terrane_scalar_support::scalar_text(&keep(bag.clone(), &mut stash)));
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(stash
        .length()))
    );
    repeated();
}
