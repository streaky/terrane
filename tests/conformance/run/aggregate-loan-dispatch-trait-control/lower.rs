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
fn trial(receiver: Keeper) {
    let original: String;
    let unused: String;
    let loan: &String;
    let mut saved: terrane_collection_support::List<&String>;
    original = String::from("original");
    unused = String::from("unused");
    loan = &original;
    saved = terrane_collection_support::List::<&String>::new(vec![loan]);
    receiver.keep(&mut saved, &unused);
    println!("{}", terrane_scalar_support::scalar_text(&unused));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(saved
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:26:12-26:20 */)), 0 /* terrane-site: case.trn:26:12-26:20 */))
    );
}
fn main() {
    trial(<Keeper>::from(Child::terrane_construct()));
    trial(<Keeper>::from(Independent::terrane_construct()));
}
