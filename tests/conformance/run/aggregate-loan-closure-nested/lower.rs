// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn main() {
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let read: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let twice: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let thrice: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let moved: String;
    source = String::from("nested");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    read = {
        let bag = bag.clone();
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return terrane_int_support::Int::from(bag.length());
        })
    };
    twice = {
        let read = &*read;
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return read() + read();
        })
    };
    thrice = {
        let read = &*read;
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return read() + read() + read();
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&twice()));
    drop(twice);
    println!("{}", terrane_scalar_support::scalar_text(&read()));
    println!("{}", terrane_scalar_support::scalar_text(&thrice()));
    drop(thrice);
    drop(read);
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
}
