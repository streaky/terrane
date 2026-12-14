// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct Holder {
    pub left: terrane_collection_support::List<String>,
    pub right: terrane_collection_support::List<String>,
}
impl Holder {
    pub fn terrane_construct() -> Self {
        Self {
            left: terrane_collection_support::List::<
                String,
            >::new(vec![String::from("a")]),
            right: terrane_collection_support::List::<
                String,
            >::new(vec![String::from("b")]),
        }
    }
}
fn branches(flag: bool) {
    let mut source: terrane_collection_support::List<String>;
    let loan: &terrane_collection_support::List<String>;
    let bag: terrane_collection_support::List<&terrane_collection_support::List<String>>;
    source = terrane_collection_support::List::<String>::new(vec![String::from("a")]);
    loan = &source;
    bag = terrane_collection_support::List::<
        &terrane_collection_support::List<String>,
    >::new(vec![loan]);
    if flag {
        {
            let __terrane_collection_argument_0 = String::from("b");
            source.append(__terrane_collection_argument_0);
        };
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(source
            .length()))
        );
    } else {
        println!(
            "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(bag
            .length()))
        );
    }
}
fn main() {
    let mut source: Holder;
    let loan: &terrane_collection_support::List<String>;
    let bag: terrane_collection_support::List<&terrane_collection_support::List<String>>;
    source = Holder::terrane_construct();
    loan = &source.left;
    bag = terrane_collection_support::List::<
        &terrane_collection_support::List<String>,
    >::new(vec![loan]);
    {
        let __terrane_collection_argument_0 = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            0 /* terrane-site: case.trn:23:5-23:29 */,
        );
        let __terrane_collection_argument_1 = String::from("z");
        __terrane_raised(
            source
                .right
                .set(__terrane_collection_argument_0, __terrane_collection_argument_1),
            0 /* terrane-site: case.trn:23:5-23:29 */,
        );
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(bag
        .length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: case.trn:25:25-25:26 */); __terrane_raised(source.right
        .get_or_error(__terrane_index), 2 /* terrane-site: case.trn:25:12-25:27 */) })
    );
    branches(true);
    branches(false);
}
