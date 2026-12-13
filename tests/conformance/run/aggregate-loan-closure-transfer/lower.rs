// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn main() {
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let read: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let moved: String;
    source = String::from("transferred");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    read = {
        let bag = bag.clone();
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return terrane_int_support::Int::from(bag.length())
                + terrane_int_support::Int::from(3_i128);
        })
    };
    callbacks = terrane_collection_support::List::<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >::new(vec![read]);
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(callbacks
        .length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_0 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:13:13-13:25 */); let __terrane_index_place_1 =
        __terrane_raised(callbacks.get(__terrane_index_0).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_index_0)),
        0 /* terrane-site: case.trn:13:13-13:25 */); __terrane_index_place_1() })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_2 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: case.trn:14:13-14:25 */); let __terrane_index_place_3 =
        __terrane_raised(callbacks.get(__terrane_index_2).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_index_2)),
        1 /* terrane-site: case.trn:14:13-14:25 */); __terrane_index_place_3() })
    );
    drop(callbacks);
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
}
