// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn main() {
    let source: String;
    let loan: &String;
    let mut bag: terrane_collection_support::List<&String>;
    let writer: &mut terrane_collection_support::List<&String>;
    source = String::from("a");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(Vec::new());
    writer = &mut bag;
    {
        let __terrane_collection_argument_0 = loan;
        writer.append(__terrane_collection_argument_0);
    };
    {
        let __terrane_collection_argument_0 = loan;
        writer.append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(writer
        .length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
        0 /* terrane-site: case.trn:13:16-13:17 */); __terrane_raised(bag
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:13:12-13:18 */) })
    );
}
