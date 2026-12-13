// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct Holder<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub value: Option<TerraneType54>,
}
impl<TerraneType54> Holder<TerraneType54> {
    pub fn terrane_construct(value: TerraneType54) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_phantom: std::marker::PhantomData,
            value: None,
        };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: TerraneType54) {
        {
            let __terrane_value: TerraneType54 = value;
            self.value = Some(__terrane_value);
        }
    }
}
fn main() {
    let first: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let count: terrane_int_support::Int;
    let first_moved: String;
    let old: String;
    let new: String;
    let old_loan: &String;
    let new_loan: &String;
    let mut retained: terrane_collection_support::List<&String>;
    let old_moved: String;
    first = String::from("first");
    loan = &first;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    count = terrane_int_support::Int::from(bag.length());
    first_moved = first;
    println!("{}", terrane_scalar_support::scalar_text(&count));
    println!("{}", terrane_scalar_support::scalar_text(&first_moved));
    old = String::from("old");
    new = String::from("new");
    old_loan = &old;
    new_loan = &new;
    retained = terrane_collection_support::List::<&String>::new(vec![old_loan]);
    let _ = &retained;
    retained = terrane_collection_support::List::<&String>::new(vec![new_loan]);
    old_moved = old;
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(retained
        .length()))
    );
    println!("{}", terrane_scalar_support::scalar_text(&old_moved));
    field_last_use();
    writer_last_use();
    closure_last_use();
}
fn field_last_use() {
    let source: String;
    let loan: &String;
    let empty: terrane_collection_support::List<&String>;
    let mut wrapped: Holder<terrane_collection_support::List<&String>>;
    let destination: String;
    source = String::from("field");
    loan = &source;
    empty = terrane_collection_support::List::<&String>::new(Vec::new());
    wrapped = Holder::<
        terrane_collection_support::List<&String>,
    >::terrane_construct(empty);
    {
        let __terrane_collection_argument_0 = loan;
        wrapped
            .value
            .as_mut()
            .expect("required field initialized")
            .append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(wrapped
        .value.as_ref().expect("required field initialized").length()))
    );
    destination = source;
    println!("{}", terrane_scalar_support::scalar_text(&destination));
}
fn writer_last_use() {
    let source: String;
    let loan: &String;
    let mut bag: terrane_collection_support::List<&String>;
    let writer: &mut terrane_collection_support::List<&String>;
    let destination: String;
    source = String::from("writer");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(Vec::new());
    writer = &mut bag;
    {
        let __terrane_collection_argument_0 = loan;
        writer.append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(bag
        .length()))
    );
    destination = source;
    println!("{}", terrane_scalar_support::scalar_text(&destination));
}
fn closure_last_use() {
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let read: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let destination: String;
    source = String::from("closure");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    read = {
        let bag = bag.clone();
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return terrane_int_support::Int::from(bag.length());
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&read()));
    drop(read);
    destination = source;
    println!("{}", terrane_scalar_support::scalar_text(&destination));
}
