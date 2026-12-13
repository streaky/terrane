// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: contracts/model.trn
// Namespace: contracts
#[derive(Clone)]
pub struct Parent {}
impl Parent {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn keep(
        &self,
        writer: &mut terrane_collection_support::List<&String>,
        value: &String,
    ) {
        let _ = (&writer, &value);
        return ();
    }
}
// Source: implementations/model.trn
// Namespace: implementations
#[derive(Clone)]
pub struct Child {}
impl Child {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn keep<'loan_arg0, 'loan_arg1: 'loan_arg0>(
        &self,
        writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
        value: &'loan_arg1 String,
    ) {
        {
            let __terrane_collection_argument_0 = value;
            writer.append(__terrane_collection_argument_0);
        };
    }
}
// Source: src/main.trn
// Namespace: app
fn main() {
    let original: String;
    let extra: String;
    let first: &String;
    let mut saved: terrane_collection_support::List<&String>;
    let receiver: Parent;
    let separate: Child;
    let mut other: terrane_collection_support::List<&String>;
    original = String::from("original");
    extra = String::from("extra");
    first = &original;
    saved = terrane_collection_support::List::<&String>::new(vec![first]);
    receiver = Parent::terrane_construct();
    receiver.keep(&mut saved, &extra);
    println!("{}", terrane_scalar_support::scalar_text(&extra));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(saved
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: src/main.trn:15:12-15:20 */)), 0 /* terrane-site: src/main.trn:15:12-15:20 */))
    );
    separate = Child::terrane_construct();
    other = terrane_collection_support::List::<&String>::new(Vec::new());
    separate.keep(&mut other, &original);
    println!(
        "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(other
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: src/main.trn:19:12-19:20 */)), 1 /* terrane-site: src/main.trn:19:12-19:20 */))
    );
}
