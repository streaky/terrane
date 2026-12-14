// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn main() {
    let source: String;
    let loan: &String;
    let other: terrane_collection_support::List<&String>;
    let mut bag: terrane_collection_support::List<String>;
    let destination: String;
    source = String::from("alpha");
    loan = &source;
    other = terrane_collection_support::List::<&String>::new(vec![loan]);
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(other
        .length()))
    );
    bag = terrane_collection_support::List::<String>::new(vec![String::from("seed")]);
    {
        let __terrane_collection_argument_0 = loan.clone();
        bag.append(__terrane_collection_argument_0);
    };
    destination = source;
    println!("{}", terrane_scalar_support::scalar_text(&destination));
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(bag
        .length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
        0 /* terrane-site: case.trn:15:16-15:17 */); __terrane_raised(bag
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:15:12-15:18 */) })
    );
}
