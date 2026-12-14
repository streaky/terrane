// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
pub trait KeeperProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn KeeperProtocol>;
    fn separate_box(&self) -> Box<dyn KeeperProtocol>;
    fn keep(
        &self,
        writer: &mut terrane_collection_support::List<&String>,
        value: &String,
    );
}
impl Clone for Box<dyn KeeperProtocol> {
    fn clone(&self) -> Self {
        KeeperProtocol::clone_box(&**self)
    }
}
pub struct Keeper(Box<dyn KeeperProtocol>);
impl Clone for Keeper {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl Keeper {
    pub fn keep(
        &self,
        writer: &mut terrane_collection_support::List<&String>,
        value: &String,
    ) {
        self.0.keep(writer, value)
    }
}
#[derive(Clone)]
pub struct ParentStorage {}
impl ParentStorage {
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
#[derive(Clone)]
pub enum Parent {
    Own(ParentStorage),
    Child(Child),
}
impl Parent {
    pub fn terrane_construct() -> Self {
        Self::Own(ParentStorage::terrane_construct())
    }
    pub fn keep<'loan_arg0, 'loan_arg1: 'loan_arg0>(
        &self,
        writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
        value: &'loan_arg1 String,
    ) {
        match self {
            Self::Own(value_) => value_.keep(writer, value),
            Self::Child(value_) => value_.keep(writer, value),
        }
    }
}
#[derive(Clone)]
pub struct Child {}
impl Child {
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
impl KeeperProtocol for Child {
    fn clone_box(&self) -> Box<dyn KeeperProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn KeeperProtocol> {
        Box::new(self.clone())
    }
    fn keep(
        &self,
        writer: &mut terrane_collection_support::List<&String>,
        value: &String,
    ) {
        Child::keep(&*self, writer, value)
    }
}
impl From<Child> for Keeper {
    fn from(value: Child) -> Self {
        Self(Box::new(value))
    }
}
#[derive(Clone)]
pub struct Independent {}
impl Independent {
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
impl KeeperProtocol for Independent {
    fn clone_box(&self) -> Box<dyn KeeperProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn KeeperProtocol> {
        Box::new(self.clone())
    }
    fn keep(
        &self,
        writer: &mut terrane_collection_support::List<&String>,
        value: &String,
    ) {
        Independent::keep(&*self, writer, value)
    }
}
impl From<Independent> for Keeper {
    fn from(value: Independent) -> Self {
        Self(Box::new(value))
    }
}
#[derive(Clone)]
pub struct DirectStorage<'loan_fields> {
    pub items: terrane_collection_support::List<&'loan_fields String>,
}
impl<'loan_fields> DirectStorage<'loan_fields> {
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
#[derive(Clone)]
pub enum Direct<'loan_fields> {
    Own(DirectStorage<'loan_fields>),
    InheritedStorage(InheritedStorage<'loan_fields>),
}
impl<'loan_fields> Direct<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self::Own(DirectStorage::terrane_construct())
    }
    pub fn remember<'loan_arg0: 'loan_fields>(&mut self, value: &'loan_arg0 String) {
        match self {
            Self::Own(value_) => value_.remember(value),
            Self::InheritedStorage(value_) => value_.remember(value),
        }
    }
    pub fn terrane_field_items(
        &self,
    ) -> &terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &value.items,
            Self::InheritedStorage(value) => &value.items,
        }
    }
    pub fn terrane_field_items_mut(
        &mut self,
    ) -> &mut terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &mut value.items,
            Self::InheritedStorage(value) => &mut value.items,
        }
    }
}
#[derive(Clone)]
pub struct InheritedStorage<'loan_fields> {
    pub items: terrane_collection_support::List<&'loan_fields String>,
}
impl<'loan_fields> InheritedStorage<'loan_fields> {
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
#[derive(Clone)]
pub struct Shadow {
    pub items: String,
}
impl Shadow {
    pub fn terrane_construct() -> Self {
        Self {
            items: String::from("overridden"),
        }
    }
}
fn trial(receiver: Keeper) {
    let original: String;
    let unused: String;
    let loan: &String;
    let mut saved: terrane_collection_support::List<&String>;
    original = String::from("original");
    unused = String::from("unused");
    loan = &original;
    saved = terrane_collection_support::List::<&String>::new(vec![loan]);
    {
        let __terrane_shared_argument_0 = &mut saved;
        let __terrane_shared_argument_1 = &unused;
        receiver.keep(__terrane_shared_argument_0, __terrane_shared_argument_1)
    };
    println!("{}", terrane_scalar_support::scalar_text(&unused));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:40:18-40:19 */); __terrane_raised(saved
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:40:12-40:20 */) })
    );
}
fn trial_storage(receiver: InheritedStorage<'_>) {
    let mut receiver: InheritedStorage<'_> = receiver;
    let owner: String;
    owner = String::from("inherited");
    {
        let __terrane_shared_argument_0 = &owner;
        receiver.remember(__terrane_shared_argument_0)
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:45:27-45:28 */); __terrane_raised(receiver.items
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:45:12-45:29 */) })
    );
}
fn main() {
    let owner: String;
    let mut composed: Direct<'_>;
    let overridden: Shadow;
    trial(<Keeper>::from(Child::terrane_construct()));
    trial(<Keeper>::from(Independent::terrane_construct()));
    owner = String::from("composed");
    composed = Direct::terrane_construct();
    {
        let __terrane_shared_argument_0 = &owner;
        composed.remember(__terrane_shared_argument_0)
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        4 /* terrane-site: case.trn:53:27-53:28 */); __terrane_raised(composed
        .terrane_field_items().get_or_error(__terrane_index), 5 /* terrane-site: case.trn:53:12-53:29 */) })
    );
    trial_storage(InheritedStorage::terrane_construct());
    overridden = Shadow::terrane_construct();
    println!("{}", terrane_scalar_support::scalar_text(&overridden.items));
}
