// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn main() {
    let mut source: terrane_collection_support::List<String>;
    let loan: &terrane_collection_support::List<String>;
    let bag: terrane_collection_support::List<&terrane_collection_support::List<String>>;
    source = terrane_collection_support::List::<String>::new(vec![String::from("a")]);
    loan = &source;
    bag = terrane_collection_support::List::<
        &terrane_collection_support::List<String>,
    >::new(vec![loan]);
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(bag
        .length()))
    );
    {
        let __terrane_collection_argument_0 = String::from("b");
        source.append(__terrane_collection_argument_0);
    };
    {
        let __terrane_collection_argument_0 = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            0 /* terrane-site: case.trn:11:5-11:23 */,
        );
        let __terrane_collection_argument_1 = String::from("z");
        __terrane_raised(
            source.set(__terrane_collection_argument_0, __terrane_collection_argument_1),
            0 /* terrane-site: case.trn:11:5-11:23 */,
        );
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: case.trn:12:19-12:20 */); __terrane_raised(source
        .get_or_error(__terrane_index), 2 /* terrane-site: case.trn:12:12-12:21 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
        3 /* terrane-site: case.trn:13:19-13:20 */); __terrane_raised(source
        .get_or_error(__terrane_index), 4 /* terrane-site: case.trn:13:12-13:21 */) })
    );
}
