// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct Helper {}
impl Helper {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn replace<TerraneType54>(
        &self,
        writer: &mut terrane_collection_support::List<TerraneType54>,
        item: TerraneType54,
    ) {
        *writer = terrane_collection_support::List::<TerraneType54>::new(vec![item]);
    }
    pub fn append<'loan_arg0, 'loan_arg1: 'loan_arg0, TerraneType54>(
        &self,
        writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
        item: &'loan_arg1 String,
        ignored: TerraneType54,
    ) {
        let _ = &ignored;
        {
            let __terrane_collection_argument_0 = item;
            writer.append(__terrane_collection_argument_0);
        };
    }
    pub fn forward<'loan_arg0, 'loan_arg1: 'loan_arg0, TerraneType54>(
        &self,
        writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
        item: &'loan_arg1 String,
        ignored: TerraneType54,
    ) {
        {
            let __terrane_shared_argument_0 = &mut *writer;
            let __terrane_shared_argument_1 = item;
            let __terrane_shared_argument_2 = ignored;
            self.append::<
                    TerraneType54,
                >(
                __terrane_shared_argument_0,
                __terrane_shared_argument_1,
                __terrane_shared_argument_2,
            )
        };
    }
    pub fn select<'loan_arg0: 'loan_result, 'loan_result, TerraneType54>(
        &self,
        retained: &'loan_arg0 String,
        ignored: TerraneType54,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = &ignored;
        return terrane_collection_support::List::<&String>::new(vec![retained]);
    }
    pub fn empty<TerraneType54>(
        &self,
        ignored: &String,
    ) -> terrane_collection_support::List<TerraneType54> {
        let _ = &ignored;
        return terrane_collection_support::List::<TerraneType54>::new(Vec::new());
    }
}
#[derive(Clone)]
pub struct Holder<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub value: Option<TerraneType54>,
}
impl<TerraneType54> Holder<TerraneType54> {
    pub fn terrane_construct() -> Self {
        Self {
            __terrane_phantom: std::marker::PhantomData,
            value: None,
        }
    }
    pub fn replace(
        &self,
        writer: &mut terrane_collection_support::List<TerraneType54>,
        item: TerraneType54,
    ) {
        *writer = terrane_collection_support::List::<TerraneType54>::new(vec![item]);
    }
}
fn main() {
    let worker: Helper;
    let source: String;
    let loan: &String;
    let mut bag: terrane_collection_support::List<&String>;
    let writer: &mut terrane_collection_support::List<&String>;
    let moved: String;
    let kept: String;
    let ignored: String;
    let kept_loan: &String;
    let ignored_loan: &String;
    let mut appended: terrane_collection_support::List<&String>;
    let append_writer: &mut terrane_collection_support::List<&String>;
    let selected: terrane_collection_support::List<&String>;
    let moved_ignored: String;
    let empty_source: String;
    let empty_loan: &String;
    let empty_result: terrane_collection_support::List<&String>;
    let moved_empty: String;
    let typed_worker: Holder<&String>;
    let typed_source: String;
    let typed_loan: &String;
    let mut typed_bag: terrane_collection_support::List<&String>;
    let typed_writer: &mut terrane_collection_support::List<&String>;
    let moved_typed: String;
    worker = Helper::terrane_construct();
    source = String::from("replacement");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(Vec::new());
    writer = &mut bag;
    {
        let __terrane_shared_argument_0 = &mut *writer;
        let __terrane_shared_argument_1 = loan;
        worker
            .replace::<&String>(__terrane_shared_argument_0, __terrane_shared_argument_1)
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:34:16-34:17 */); __terrane_raised(bag
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:34:12-34:18 */) })
    );
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    kept = String::from("kept");
    ignored = String::from("ignored");
    kept_loan = &kept;
    ignored_loan = &ignored;
    appended = terrane_collection_support::List::<&String>::new(Vec::new());
    append_writer = &mut appended;
    {
        let __terrane_shared_argument_0 = &mut *append_writer;
        let __terrane_shared_argument_1 = kept_loan;
        let __terrane_shared_argument_2 = ignored_loan;
        worker
            .forward::<
                &String,
            >(
                __terrane_shared_argument_0,
                __terrane_shared_argument_1,
                __terrane_shared_argument_2,
            )
    };
    selected = {
        let __terrane_shared_argument_0 = ignored_loan;
        let __terrane_shared_argument_1 = kept_loan;
        worker
            .select::<&String>(__terrane_shared_argument_1, __terrane_shared_argument_0)
    };
    moved_ignored = ignored;
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:47:21-47:22 */); __terrane_raised(appended
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:47:12-47:23 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        4 /* terrane-site: case.trn:48:21-48:22 */); __terrane_raised(selected
        .get_or_error(__terrane_index), 5 /* terrane-site: case.trn:48:12-48:23 */) })
    );
    println!("{}", terrane_scalar_support::scalar_text(&moved_ignored));
    empty_source = String::from("empty");
    empty_loan = &empty_source;
    empty_result = {
        let __terrane_shared_argument_0 = empty_loan;
        worker.empty::<&String>(__terrane_shared_argument_0)
    };
    moved_empty = empty_source;
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(empty_result
        .length()))
    );
    println!("{}", terrane_scalar_support::scalar_text(&moved_empty));
    typed_worker = Holder::<&String>::terrane_construct();
    typed_source = String::from("typed");
    typed_loan = &typed_source;
    typed_bag = terrane_collection_support::List::<&String>::new(Vec::new());
    typed_writer = &mut typed_bag;
    {
        let __terrane_shared_argument_0 = &mut *typed_writer;
        let __terrane_shared_argument_1 = typed_loan;
        typed_worker.replace(__terrane_shared_argument_0, __terrane_shared_argument_1)
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        6 /* terrane-site: case.trn:64:22-64:23 */); __terrane_raised(typed_bag
        .get_or_error(__terrane_index), 7 /* terrane-site: case.trn:64:12-64:24 */) })
    );
    moved_typed = typed_source;
    println!("{}", terrane_scalar_support::scalar_text(&moved_typed));
}
