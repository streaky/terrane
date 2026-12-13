// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn store<'loan_arg0, 'loan_arg1: 'loan_arg0, TerraneType54>(
    writer: &mut terrane_collection_support::List<&'loan_arg0 TerraneType54>,
    value: &'loan_arg1 TerraneType54,
) {
    *writer = terrane_collection_support::List::<&TerraneType54>::new(vec![value]);
}
fn append_observer() {
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let seed_bag: terrane_collection_support::List<&String>;
    let seed_callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let seed_observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let mut observers: terrane_collection_support::List<
        &terrane_collection_support::List<
            std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
        >,
    >;
    let moved: String;
    source = String::from("append");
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
    seed_bag = terrane_collection_support::List::<&String>::new(Vec::new());
    seed_callbacks = terrane_collection_support::List::<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >::new(
        vec![
            { let seed_bag = seed_bag.clone(); std::boxed::Box::new(move | | ->
            terrane_int_support::Int { return terrane_int_support::Int::from(seed_bag
            .length()); }) }
        ],
    );
    seed_observer = &seed_callbacks;
    observers = terrane_collection_support::List::<
        &terrane_collection_support::List<
            std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
        >,
    >::new(vec![seed_observer]);
    {
        let __terrane_collection_argument_0 = observer;
        observers.append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_0 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
        0 /* terrane-site: case.trn:21:12-21:24 */); let __terrane_index_place_1 =
        __terrane_raised(observers.get(__terrane_index_0).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_index_0)),
        0 /* terrane-site: case.trn:21:12-21:24 */);
        terrane_int_support::Int::from(__terrane_index_place_1.length()) })
    );
    drop(seed_callbacks);
    drop(callbacks);
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
}
fn store_observer() {
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let seed_bag: terrane_collection_support::List<&String>;
    let seed_callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let seed_observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let mut observers: terrane_collection_support::List<
        &terrane_collection_support::List<
            std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
        >,
    >;
    let moved: String;
    source = String::from("store");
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
    seed_bag = terrane_collection_support::List::<&String>::new(Vec::new());
    seed_callbacks = terrane_collection_support::List::<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >::new(
        vec![
            { let seed_bag = seed_bag.clone(); std::boxed::Box::new(move | | ->
            terrane_int_support::Int { return terrane_int_support::Int::from(seed_bag
            .length()); }) }
        ],
    );
    seed_observer = &seed_callbacks;
    observers = terrane_collection_support::List::<
        &terrane_collection_support::List<
            std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
        >,
    >::new(vec![seed_observer]);
    store(&mut observers, observer);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_2 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: case.trn:38:12-38:24 */); let __terrane_index_place_3 =
        __terrane_raised(observers.get(__terrane_index_2).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_index_2)),
        1 /* terrane-site: case.trn:38:12-38:24 */);
        terrane_int_support::Int::from(__terrane_index_place_3.length()) })
    );
    drop(seed_callbacks);
    drop(callbacks);
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
}
fn append_capture() {
    let seed_bag: terrane_collection_support::List<&String>;
    let seed_callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let seed_observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let mut observers: terrane_collection_support::List<
        &terrane_collection_support::List<
            std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
        >,
    >;
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let read: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let moved: String;
    seed_bag = terrane_collection_support::List::<&String>::new(Vec::new());
    seed_callbacks = terrane_collection_support::List::<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >::new(
        vec![
            { let seed_bag = seed_bag.clone(); std::boxed::Box::new(move | | ->
            terrane_int_support::Int { return terrane_int_support::Int::from(seed_bag
            .length()); }) }
        ],
    );
    seed_observer = &seed_callbacks;
    observers = terrane_collection_support::List::<
        &terrane_collection_support::List<
            std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
        >,
    >::new(vec![seed_observer]);
    source = String::from("capture");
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
    {
        let __terrane_collection_argument_0 = observer;
        observers.append(__terrane_collection_argument_0);
    };
    read = {
        let observers = observers.clone();
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return {
                let __terrane_index_4 = __terrane_raised(
                    terrane_collection_support::index_from_int(
                        &terrane_int_support::Int::from(1_i128),
                    ),
                    2 /* terrane-site: case.trn:56:16-56:28 */,
                );
                let __terrane_index_place_5 = __terrane_raised(
                    observers
                        .get(__terrane_index_4)
                        .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                            __terrane_index_4,
                        )),
                    2 /* terrane-site: case.trn:56:16-56:28 */,
                );
                terrane_int_support::Int::from(__terrane_index_place_5.length())
            };
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&read()));
    drop(read);
    drop(callbacks);
    drop(seed_callbacks);
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
}
fn main() {
    append_observer();
    store_observer();
    append_capture();
}
