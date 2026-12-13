// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn main() {
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let moved: String;
    source = String::from("indexed");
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
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_0 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:11:13-11:25 */); let __terrane_index_place_1 =
        __terrane_raised(callbacks.get(__terrane_index_0).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_index_0)),
        0 /* terrane-site: case.trn:11:13-11:25 */); __terrane_index_place_1() })
    );
    drop(callbacks);
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
}
