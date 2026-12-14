// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
pub trait PickerProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn PickerProtocol>;
    fn separate_box(&self) -> Box<dyn PickerProtocol>;
    fn choose<'loan_arg0: 'loan_result, 'loan_arg1: 'loan_result, 'loan_result>(
        &self,
        first: &'loan_arg0 String,
        second: &'loan_arg1 String,
        unused: &String,
    ) -> terrane_collection_support::List<&'loan_result String>;
    fn keep<'loan_arg0, 'loan_arg1: 'loan_arg0, 'loan_arg2: 'loan_arg0>(
        &self,
        writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
        first: &'loan_arg1 String,
        second: &'loan_arg2 String,
        unused: &String,
    );
}
impl Clone for Box<dyn PickerProtocol> {
    fn clone(&self) -> Self {
        PickerProtocol::clone_box(&**self)
    }
}
pub struct Picker(Box<dyn PickerProtocol>);
impl Clone for Picker {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl Picker {
    pub fn choose<'loan_arg0: 'loan_result, 'loan_arg1: 'loan_result, 'loan_result>(
        &self,
        first: &'loan_arg0 String,
        second: &'loan_arg1 String,
        unused: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        self.0.choose(first, second, unused)
    }
    pub fn keep<'loan_arg0, 'loan_arg1: 'loan_arg0, 'loan_arg2: 'loan_arg0>(
        &self,
        writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
        first: &'loan_arg1 String,
        second: &'loan_arg2 String,
        unused: &String,
    ) {
        self.0.keep(writer, first, second, unused)
    }
}
#[derive(Clone)]
pub struct Left {}
impl Left {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn choose<'loan_arg0: 'loan_result, 'loan_result>(
        &self,
        first: &'loan_arg0 String,
        second: &String,
        unused: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = (&second, &unused);
        return terrane_collection_support::List::<&String>::new(vec![first]);
    }
    pub fn keep<'loan_arg0, 'loan_arg2: 'loan_arg0>(
        &self,
        writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
        first: &String,
        second: &'loan_arg2 String,
        unused: &String,
    ) {
        let _ = (&first, &unused);
        {
            let __terrane_collection_argument_0 = second;
            writer.append(__terrane_collection_argument_0);
        };
    }
}
impl PickerProtocol for Left {
    fn clone_box(&self) -> Box<dyn PickerProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn PickerProtocol> {
        Box::new(self.clone())
    }
    fn choose<'loan_arg0: 'loan_result, 'loan_arg1: 'loan_result, 'loan_result>(
        &self,
        first: &'loan_arg0 String,
        second: &'loan_arg1 String,
        unused: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        Left::choose(&*self, first, second, unused)
    }
    fn keep<'loan_arg0, 'loan_arg1: 'loan_arg0, 'loan_arg2: 'loan_arg0>(
        &self,
        writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
        first: &'loan_arg1 String,
        second: &'loan_arg2 String,
        unused: &String,
    ) {
        Left::keep(&*self, writer, first, second, unused)
    }
}
impl From<Left> for Picker {
    fn from(value: Left) -> Self {
        Self(Box::new(value))
    }
}
#[derive(Clone)]
pub struct Right {}
impl Right {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn choose<'loan_arg1: 'loan_result, 'loan_result>(
        &self,
        first: &String,
        second: &'loan_arg1 String,
        unused: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = (&first, &unused);
        return terrane_collection_support::List::<&String>::new(vec![second]);
    }
    pub fn keep<'loan_arg0, 'loan_arg1: 'loan_arg0>(
        &self,
        writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
        first: &'loan_arg1 String,
        second: &String,
        unused: &String,
    ) {
        let _ = (&second, &unused);
        {
            let __terrane_collection_argument_0 = first;
            writer.append(__terrane_collection_argument_0);
        };
    }
}
impl PickerProtocol for Right {
    fn clone_box(&self) -> Box<dyn PickerProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn PickerProtocol> {
        Box::new(self.clone())
    }
    fn choose<'loan_arg0: 'loan_result, 'loan_arg1: 'loan_result, 'loan_result>(
        &self,
        first: &'loan_arg0 String,
        second: &'loan_arg1 String,
        unused: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        Right::choose(&*self, first, second, unused)
    }
    fn keep<'loan_arg0, 'loan_arg1: 'loan_arg0, 'loan_arg2: 'loan_arg0>(
        &self,
        writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
        first: &'loan_arg1 String,
        second: &'loan_arg2 String,
        unused: &String,
    ) {
        Right::keep(&*self, writer, first, second, unused)
    }
}
impl From<Right> for Picker {
    fn from(value: Right) -> Self {
        Self(Box::new(value))
    }
}
fn trial(worker: Picker) {
    let one: String;
    let two: String;
    let spare: String;
    let first: &String;
    let second: &String;
    let ignored: &String;
    let chosen: terrane_collection_support::List<&String>;
    let mut saved: terrane_collection_support::List<&String>;
    let moved: String;
    one = String::from("one");
    two = String::from("two");
    spare = String::from("unused");
    first = &one;
    second = &two;
    ignored = &spare;
    chosen = {
        let __terrane_shared_argument_0 = second;
        let __terrane_shared_argument_1 = ignored;
        let __terrane_shared_argument_2 = first;
        worker
            .choose(
                __terrane_shared_argument_2,
                __terrane_shared_argument_0,
                __terrane_shared_argument_1,
            )
    };
    saved = terrane_collection_support::List::<&String>::new(Vec::new());
    {
        let __terrane_shared_argument_0 = &mut saved;
        let __terrane_shared_argument_1 = first;
        let __terrane_shared_argument_2 = second;
        let __terrane_shared_argument_3 = ignored;
        worker
            .keep(
                __terrane_shared_argument_0,
                __terrane_shared_argument_1,
                __terrane_shared_argument_2,
                __terrane_shared_argument_3,
            )
    };
    moved = spare;
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:34:19-34:20 */); __terrane_raised(chosen
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:34:12-34:21 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:35:18-35:19 */); __terrane_raised(saved
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:35:12-35:20 */) })
    );
    println!("{}", terrane_scalar_support::scalar_text(&moved));
}
fn main() {
    let a: Picker;
    let b: Picker;
    a = <Picker>::from(Left::terrane_construct());
    b = <Picker>::from(Right::terrane_construct());
    trial(a);
    trial(b);
}
