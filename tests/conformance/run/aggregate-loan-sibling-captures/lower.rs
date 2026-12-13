// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn literal_siblings() {
    let bag: terrane_collection_support::List<&String>;
    let callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let first_reader: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let other_callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let second_reader: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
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
    first_reader = {
        let observer = observer;
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return terrane_int_support::Int::from((*observer).length());
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&first_reader()));
    drop(first_reader);
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(callbacks
        .length()))
    );
    drop(callbacks);
    other_callbacks = terrane_collection_support::List::<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >::new(
        vec![
            { let bag = bag.clone(); std::boxed::Box::new(move | | ->
            terrane_int_support::Int { return terrane_int_support::Int::from(bag
            .length()); }) }
        ],
    );
    let observer = &other_callbacks;
    second_reader = {
        let observer = observer;
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return terrane_int_support::Int::from((*observer).length());
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&second_reader()));
    drop(second_reader);
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(other_callbacks
        .length()))
    );
    drop(other_callbacks);
}
fn siblings(first: bool, second: bool) {
    let first_bag: terrane_collection_support::List<&String>;
    let first_callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let observer: &terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let read_first: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let source: String;
    let loan: &String;
    let second_bag: terrane_collection_support::List<&String>;
    let second_callbacks: terrane_collection_support::List<
        std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
    >;
    let read_second: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    if first {
        first_bag = terrane_collection_support::List::<&String>::new(Vec::new());
        first_callbacks = terrane_collection_support::List::<
            std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
        >::new(
            vec![
                { let first_bag = first_bag.clone(); std::boxed::Box::new(move | | ->
                terrane_int_support::Int { return
                terrane_int_support::Int::from(first_bag.length()); }) }
            ],
        );
        observer = &first_callbacks;
        read_first = {
            let observer = observer;
            std::boxed::Box::new(move || -> terrane_int_support::Int {
                return terrane_int_support::Int::from((*observer).length());
            })
        };
        println!("{}", terrane_scalar_support::scalar_text(&read_first()));
        drop(read_first);
        drop(first_callbacks);
    }
    if second {
        source = String::from("second");
        loan = &source;
        second_bag = terrane_collection_support::List::<&String>::new(vec![loan]);
        second_callbacks = terrane_collection_support::List::<
            std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>,
        >::new(
            vec![
                { let second_bag = second_bag.clone(); std::boxed::Box::new(move | | ->
                terrane_int_support::Int { return
                terrane_int_support::Int::from(second_bag.length()); }) }
            ],
        );
        let observer = &second_callbacks;
        read_second = {
            let observer = observer;
            std::boxed::Box::new(move || -> terrane_int_support::Int {
                return terrane_int_support::Int::from((*observer).length())
                    + terrane_int_support::Int::from(10_i128);
            })
        };
        println!("{}", terrane_scalar_support::scalar_text(&read_second()));
        drop(read_second);
        drop(second_callbacks);
    }
}
fn joined_capture(replace: bool) {
    let first: String;
    let second: String;
    let mut observer: &String;
    let read: std::boxed::Box<dyn Fn() -> String + '_>;
    first = String::from("initial");
    second = String::from("replacement");
    observer = &first;
    if replace {
        observer = &second;
    }
    read = {
        let observer = observer;
        std::boxed::Box::new(move || -> String {
            return observer.clone();
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&read()));
    drop(read);
}
fn main() {
    literal_siblings();
    siblings(true, true);
    siblings(false, true);
    siblings(true, false);
    joined_capture(false);
    joined_capture(true);
}
