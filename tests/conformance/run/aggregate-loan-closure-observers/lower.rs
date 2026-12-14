// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn empty() {
    let bag: terrane_collection_support::List<&String>;
    let callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    bag = terrane_collection_support::List::<&String>::new(Vec::new());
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
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(observer
        .length()))
    );
    drop(callbacks);
}
fn empty_mutable() {
    let bag: terrane_collection_support::List<&String>;
    let mut callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observer: &mut terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    bag = terrane_collection_support::List::<&String>::new(Vec::new());
    callbacks = terrane_collection_support::List::<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >::new(
        vec![
            { let bag = bag.clone(); std::boxed::Box::new(move | | ->
            terrane_int_support::Int { return terrane_int_support::Int::from(bag
            .length()); }) }
        ],
    );
    observer = &mut callbacks;
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(observer
        .length()))
    );
    drop(callbacks);
}
fn main() {
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let mut callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let alias: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let writer: &mut terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let moved: String;
    empty();
    empty_mutable();
    source = String::from("released");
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
    alias = observer;
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(alias
        .length()))
    );
    writer = &mut callbacks;
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(writer
        .length()))
    );
    drop(callbacks);
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
}
