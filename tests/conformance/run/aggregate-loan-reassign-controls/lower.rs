// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn dead_loan() {
    let mut source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    source = String::from("before");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    println!(
        "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(bag
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:9:12-9:18 */)), 0 /* terrane-site: case.trn:9:12-9:18 */))
    );
    source = String::from("after");
    println!("{}", terrane_scalar_support::scalar_text(&source));
}
fn fresh_storage() {
    let mut source: String;
    let loan: &String;
    let mut bag: terrane_collection_support::List<&String>;
    let fresh_loan: &String;
    source = String::from("before");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    println!(
        "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(bag
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: case.trn:17:12-17:18 */)), 1 /* terrane-site: case.trn:17:12-17:18 */))
    );
    source = String::from("fresh");
    fresh_loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![fresh_loan]);
    println!(
        "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(bag
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:21:12-21:18 */)), 2 /* terrane-site: case.trn:21:12-21:18 */))
    );
}
fn disjoint_branches(flag: bool) {
    let mut source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    source = String::from("kept");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    if flag {
        source = String::from("changed");
        println!("{}", terrane_scalar_support::scalar_text(&source));
    } else {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(bag
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            3 /* terrane-site: case.trn:31:16-31:22 */)), 3 /* terrane-site: case.trn:31:16-31:22 */))
        );
    }
}
fn main() {
    dead_loan();
    fresh_storage();
    disjoint_branches(true);
    disjoint_branches(false);
}
