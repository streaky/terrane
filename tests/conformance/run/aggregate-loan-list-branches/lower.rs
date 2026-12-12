// Generated deterministically by Terrane <version>.
// Source: case.trn
// Namespace: app
fn trial(flag: bool) {
    let source: String;
    let loan: &String;
    let mut owned: terrane_collection_support::List<&String>;
    let moved: String;
    source = String::from("direct");
    loan = &source;
    owned = terrane_collection_support::List::<&String>::new(Vec::new());
    if flag {
        owned = terrane_collection_support::List::<&String>::new(Vec::new());
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    } else {
        {
            let __terrane_collection_argument_0 = loan;
            owned.append(__terrane_collection_argument_0);
        };
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .length()))
    );
}
fn main() {
    trial(true);
    trial(false);
}
