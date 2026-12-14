// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct Parent {}
impl Parent {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn keep(&self, writer: &mut terrane_collection_support::List<&String>) {
        let empty: terrane_collection_support::List<&String>;
        empty = terrane_collection_support::List::<&String>::new(Vec::new());
        *writer = empty;
    }
}
fn last_use(x: Parent) {
    let a: String;
    let loan: &String;
    let mut saved: terrane_collection_support::List<&String>;
    let moved: String;
    a = String::from("dead holder");
    loan = &a;
    saved = terrane_collection_support::List::<&String>::new(vec![loan]);
    {
        let __terrane_shared_argument_0 = &mut saved;
        x.keep(__terrane_shared_argument_0)
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(saved
        .length()))
    );
    moved = a;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
}
fn replace_local(x: Parent) {
    let a: String;
    let b: String;
    let loan: &String;
    let fresh: &String;
    let mut saved: terrane_collection_support::List<&String>;
    let moved: String;
    a = String::from("replaced holder");
    b = String::from("fresh contents");
    loan = &a;
    fresh = &b;
    saved = terrane_collection_support::List::<&String>::new(vec![loan]);
    {
        let __terrane_shared_argument_0 = &mut saved;
        x.keep(__terrane_shared_argument_0)
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(saved
        .length()))
    );
    saved = terrane_collection_support::List::<&String>::new(vec![fresh]);
    moved = a;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:30:18-30:19 */); __terrane_raised(saved
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:30:12-30:20 */) })
    );
}
fn main() {
    let x: Parent;
    x = Parent::terrane_construct();
    last_use(x.clone());
    replace_local(x);
}
