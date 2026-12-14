// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn store<'loan_arg0: 'loan_result, 'loan_result, TerraneType54>(
    value: &'loan_arg0 TerraneType54,
) -> terrane_collection_support::List<&'loan_result TerraneType54> {
    return terrane_collection_support::List::<&TerraneType54>::new(vec![value]);
}
fn main() {
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observers: terrane_collection_support::List<
        &terrane_collection_support::List<
            std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
        >,
    >;
    let moved: String;
    let word: String;
    let labels: terrane_collection_support::List<&String>;
    source = String::from("captured");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    callbacks = terrane_collection_support::List::<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >::new(
        vec![
            { let bag = bag.clone(); std::boxed::Box::new(move | | ->
            terrane_int_support::Int { return terrane_int_support::Int::from(bag
            .length()); }) }
        ],
    );
    observer = &callbacks;
    observers = store(observer);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_0 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:16:12-16:24 */); let __terrane_index_place_1 =
        __terrane_raised(observers.get(__terrane_index_0).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_index_0)),
        0 /* terrane-site: case.trn:16:12-16:24 */);
        terrane_int_support::Int::from(__terrane_index_place_1.length()) })
    );
    drop(callbacks);
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    word = String::from("plain");
    labels = store(&word);
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: case.trn:22:19-22:20 */); __terrane_raised(labels
        .get_or_error(__terrane_index), 2 /* terrane-site: case.trn:22:12-22:21 */) })
    );
}
