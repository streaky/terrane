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
    pub fn remember<'loan_arg0: 'loan_fields>(&mut self, value: &'loan_arg0 String) {
        {
            let __terrane_collection_argument_0 = value;
            self.items.append(__terrane_collection_argument_0);
        };
    }
}
fn trial(flag: bool) {
    let source: String;
    let loan: &String;
    let mut owned: Holder<'_>;
    let moved: String;
    source = String::from("direct");
    owned = Holder::terrane_construct();
    if flag {
        owned = Holder::terrane_construct();
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    } else {
        loan = &source;
        {
            let __terrane_shared_argument_0 = loan;
            owned.remember(__terrane_shared_argument_0)
        };
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn field(flag: bool) {
    let source: String;
    let loan: &String;
    let mut owned: Holder<'_>;
    let moved: String;
    source = String::from("direct");
    loan = &source;
    owned = Holder::terrane_construct();
    if flag {
        owned = Holder::terrane_construct();
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    } else {
        {
            let __terrane_collection_argument_0 = loan;
            owned.items.append(__terrane_collection_argument_0);
        };
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn main() {
    trial(true);
    trial(false);
    field(true);
    field(false);
}
