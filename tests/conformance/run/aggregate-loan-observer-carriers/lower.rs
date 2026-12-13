// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn stored_observer() {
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
    observers = terrane_collection_support::List::<
        &terrane_collection_support::List<
            std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
        >,
    >::new(vec![observer]);
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from((*
        __terrane_raised(observers
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:11:12-11:24 */)), 0 /* terrane-site: case.trn:11:12-11:24 */)).length()))
    );
    drop(callbacks);
}
fn captured_observer() {
    let bag: terrane_collection_support::List<&String>;
    let callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let read: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let moved: terrane_collection_support::List<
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
    read = {
        let observer = observer;
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return terrane_int_support::Int::from((*observer).length());
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&read()));
    drop(read);
    moved = callbacks;
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(moved
        .length()))
    );
    drop(moved);
}
fn stored_lender() {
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
    let other_bag: terrane_collection_support::List<&String>;
    let other: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let moved: String;
    source = String::from("stored");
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
    observers = terrane_collection_support::List::<
        &terrane_collection_support::List<
            std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
        >,
    >::new(vec![observer]);
    other_bag = terrane_collection_support::List::<&String>::new(Vec::new());
    other = terrane_collection_support::List::<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >::new(
        vec![
            { let other_bag = other_bag.clone(); std::boxed::Box::new(move | | ->
            terrane_int_support::Int { return terrane_int_support::Int::from(other_bag
            .length()); }) }
        ],
    );
    let observer = &other;
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from((*
        __terrane_raised(observers
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: case.trn:36:12-36:24 */)), 1 /* terrane-site: case.trn:36:12-36:24 */)).length()))
    );
    drop(callbacks);
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from((*
        observer).length()))
    );
    drop(other);
}
fn captured_lender() {
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let mut callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observer: &mut terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let read: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let moved: String;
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
    observer = &mut callbacks;
    read = {
        let observer = &*observer;
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return terrane_int_support::Int::from((*observer).length());
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&read()));
    drop(read);
    drop(callbacks);
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
}
fn main() {
    stored_observer();
    captured_observer();
    stored_lender();
    captured_lender();
}
