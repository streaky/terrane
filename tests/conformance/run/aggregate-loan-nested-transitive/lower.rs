// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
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
pub struct Middle<'loan_fields, TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub inner: Holder<'loan_fields>,
    pub marker: Option<TerraneType54>,
}
impl<'loan_fields, TerraneType54> Middle<'loan_fields, TerraneType54> {
    pub fn terrane_construct() -> Self {
        Self {
            __terrane_phantom: std::marker::PhantomData,
            inner: Holder::terrane_construct(),
            marker: None,
        }
    }
}
#[derive(Clone)]
pub struct Outer<'loan_fields> {
    pub middle_value: Middle<'loan_fields, terrane_int_support::Int>,
    pub children: terrane_collection_support::List<Outer<'loan_fields>>,
}
impl<'loan_fields> Outer<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            middle_value: Middle::<terrane_int_support::Int>::terrane_construct(),
            children: terrane_collection_support::List::<Outer<'_>>::new(Vec::new()),
        }
    }
    pub fn remember<'loan_arg0: 'loan_fields>(&mut self, value: &'loan_arg0 String) {
        {
            let __terrane_collection_argument_0 = value;
            self.middle_value.inner.items.append(__terrane_collection_argument_0);
        };
    }
}
fn relay<'loan_arg0: 'loan_result, 'loan_result>(
    value: Outer<'loan_arg0>,
) -> Outer<'loan_result> {
    return value;
}
fn borrow_outer<'a, 'loan_arg0>(value: &'a Outer<'loan_arg0>) -> &'a Outer<'loan_arg0> {
    return value;
}
fn main() {
    let source: String;
    let loan: &String;
    let mut item: Outer<'_>;
    let relayed: Outer<'_>;
    let borrowed: &Outer<'_>;
    source = String::from("through several fields");
    loan = &source;
    item = Outer::terrane_construct();
    {
        let __terrane_shared_argument_0 = loan;
        item.remember(__terrane_shared_argument_0)
    };
    relayed = relay(item);
    borrowed = borrow_outer(&relayed);
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:32:46-32:47 */); __terrane_raised((* borrowed)
        .middle_value.inner.items.get_or_error(__terrane_index), 1 /* terrane-site: case.trn:32:12-32:48 */) }), String::from(" "),
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(borrowed
        .children.length()))
    );
}
