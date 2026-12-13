// Generated deterministically by Terrane <version>.
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct Holder<'loan_fields> {
    pub items: terrane_collection_support::List<&'loan_fields String>,
}
impl<'loan_fields> Holder<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            items: terrane_collection_support::List::<&String>::new(Vec::new()),
        }
    }
}
#[derive(Clone)]
pub struct Outer<'loan_fields> {
    pub inner: Holder<'loan_fields>,
}
impl<'loan_fields> Outer<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            inner: Holder::terrane_construct(),
        }
    }
}
fn main() {
    let source: String;
    let loan: &String;
    let mut item: Outer<'_>;
    source = String::from("hello");
    loan = &source;
    item = Outer::terrane_construct();
    {
        let __terrane_collection_argument_0 = loan;
        item.inner.items.append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(item
        .inner.items.length()))
    );
}
