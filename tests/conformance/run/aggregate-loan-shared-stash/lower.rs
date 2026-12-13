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
    return terrane_int_support::Int::from(
        {
            let __terrane_value = items
                .lock()
                .expect("shared reference lock poisoned")
                .clone();
            __terrane_value
        }
            .length(),
    );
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
}
