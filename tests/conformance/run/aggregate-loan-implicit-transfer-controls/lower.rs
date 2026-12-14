// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct Leaf<'loan_fields> {
    pub stash: terrane_collection_support::List<
        std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_fields String>>,
        >,
    >,
    pub title: String,
}
impl<'loan_fields> Leaf<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            stash: terrane_collection_support::List::<
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&String>>,
                >,
            >::new(Vec::new()),
            title: String::from("disjoint"),
        }
    }
}
#[derive(Clone)]
pub struct Holder<'loan_fields> {
    pub inside: Leaf<'loan_fields>,
}
impl<'loan_fields> Holder<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            inside: Leaf::terrane_construct(),
        }
    }
}
fn disjoint(flag: bool) {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut b: Holder<'_>;
    let __terrane_field_494;
    let moved: String;
    source = String::from("stored");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    if flag {
        b = Holder::terrane_construct();
        __terrane_field_494 = &b.inside.title;
    } else {
        return ();
    }
    {
        let __terrane_collection_argument_0 = handle.clone();
        b.inside.stash.append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_0 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:21:27-21:28 */); __terrane_raised(b.inside.stash
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:21:12-21:29 */) };
        { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:21:30-21:31 */);
        __terrane_raised(__terrane_owner_0.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        3 /* terrane-site: case.trn:21:12-21:32 */) } })
    );
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    println!("{}", terrane_scalar_support::scalar_text(&* __terrane_field_494));
}
fn main() {
    let source: String;
    let loan: &String;
    let observed: terrane_collection_support::List<&String>;
    let copied: String;
    let moved: String;
    source = String::from("reused");
    loan = &source;
    observed = terrane_collection_support::List::<&String>::new(vec![loan]);
    copied = source.clone();
    println!("{}", terrane_scalar_support::scalar_text(&copied));
    println!("{}", terrane_scalar_support::scalar_text(&source));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        4 /* terrane-site: case.trn:33:21-33:22 */); __terrane_raised(observed
        .get_or_error(__terrane_index), 5 /* terrane-site: case.trn:33:12-33:23 */) })
    );
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    disjoint(true);
    disjoint(false);
}
