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
    pub fn take(mut self) -> TerraneType54 {
        return self.value.take().expect("required field initialized");
    }
}
#[derive(Clone)]
pub struct Label {
    pub text: String,
}
impl Label {
    pub fn terrane_construct() -> Self {
        Self {
            text: String::from("label"),
        }
    }
    pub fn view<'loan_self: 'loan_result, 'loan_result>(
        &'loan_self self,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let loan: &String;
        loan = &self.text;
        return terrane_collection_support::List::<&String>::new(vec![loan]);
    }
}
fn main() {
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let owner: Holder<terrane_collection_support::List<&String>>;
    let result: terrane_collection_support::List<&String>;
    let moved: String;
    let label_value: Label;
    let view: terrane_collection_support::List<&String>;
    let moved_label: Label;
    source = String::from("source");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    owner = Holder::<terrane_collection_support::List<&String>>::terrane_construct(bag);
    result = owner.take();
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:27:19-27:20 */); __terrane_raised(result
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:27:12-27:21 */) })
    );
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    label_value = Label::terrane_construct();
    view = label_value.view();
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:33:17-33:18 */); __terrane_raised(view
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:33:12-33:19 */) })
    );
    moved_label = label_value;
    println!("{}", terrane_scalar_support::scalar_text(&moved_label.text));
}
