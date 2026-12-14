// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: contracts/grand.trn
// Namespace: contracts
#[derive(Clone)]
pub struct GrandStorage<'loan_fields> {
    __terrane_loan: std::marker::PhantomData<&'loan_fields ()>,
}
impl<'loan_fields> GrandStorage<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            __terrane_loan: std::marker::PhantomData,
        }
    }
}
#[derive(Clone)]
pub enum Grand<'loan_fields> {
    Own(GrandStorage<'loan_fields>),
    Parent(Parent<'loan_fields>),
    Child(Child<'loan_fields>),
}
impl<'loan_fields> Grand<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self::Own(GrandStorage::terrane_construct())
    }
    pub fn terrane_static_describe() -> String {
        return String::from("grand");
    }
}
// Source: contracts/model.trn
// Namespace: contracts
#[derive(Clone)]
pub struct ParentStorage<'loan_fields> {
    pub items: terrane_collection_support::List<&'loan_fields String>,
}
impl<'loan_fields> ParentStorage<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            items: terrane_collection_support::List::<&String>::new(Vec::new()),
        }
    }
    pub fn keep(&mut self, value: &String, unused: &String) {
        let _ = (&value, &unused);
        return ();
    }
}
#[derive(Clone)]
pub enum Parent<'loan_fields> {
    Own(ParentStorage<'loan_fields>),
    Child(Child<'loan_fields>),
}
impl<'loan_fields> Parent<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self::Own(ParentStorage::terrane_construct())
    }
    pub fn terrane_static_describe() -> String {
        return String::from("grand");
    }
    pub fn keep<'loan_arg0: 'loan_fields>(
        &mut self,
        value: &'loan_arg0 String,
        unused: &String,
    ) {
        match self {
            Self::Own(value_) => value_.keep(value, unused),
            Self::Child(value_) => value_.keep(value, unused),
        }
    }
    pub fn terrane_field_items(
        &self,
    ) -> &terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &value.items,
            Self::Child(value) => &value.items,
        }
    }
    pub fn terrane_field_items_mut(
        &mut self,
    ) -> &mut terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &mut value.items,
            Self::Child(value) => &mut value.items,
        }
    }
}
// Source: implementations/model.trn
// Namespace: implementations
#[derive(Clone)]
pub struct Child<'loan_fields> {
    pub items: terrane_collection_support::List<&'loan_fields String>,
}
impl<'loan_fields> Child<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            items: terrane_collection_support::List::<&String>::new(Vec::new()),
        }
    }
    pub fn keep<'loan_arg0: 'loan_fields>(
        &mut self,
        value: &'loan_arg0 String,
        unused: &String,
    ) {
        let _ = &unused;
        {
            let __terrane_collection_argument_0 = value;
            self.items.append(__terrane_collection_argument_0);
        };
    }
    pub fn terrane_static_describe() -> String {
        return String::from("grand");
    }
}
fn make_parent<'loan_result>() -> Parent<'loan_result> {
    return Parent::Child(Child::terrane_construct());
}
// Source: src/main.trn
// Namespace: app
fn trial(receiver: Parent<'_>) {
    let mut receiver: Parent<'_> = receiver;
    let original: String;
    let unused: String;
    original = String::from("original");
    unused = String::from("unused");
    {
        let __terrane_shared_argument_0 = &original;
        let __terrane_shared_argument_1 = &unused;
        receiver.keep(__terrane_shared_argument_0, __terrane_shared_argument_1)
    };
    println!("{}", terrane_scalar_support::scalar_text(&unused));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: src/main.trn:11:27-11:28 */); __terrane_raised(receiver
        .terrane_field_items().get_or_error(__terrane_index), 1 /* terrane-site: src/main.trn:11:12-11:29 */) })
    );
}
fn main() {
    trial(make_parent());
    println!(
        "{}", terrane_scalar_support::scalar_text(&Parent::terrane_static_describe())
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&Child::terrane_static_describe())
    );
}
