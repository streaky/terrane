// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct Holder<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub items: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<TerraneType54>>,
    >,
}
impl<TerraneType54> Holder<TerraneType54> {
    pub fn terrane_construct() -> Self {
        Self {
            __terrane_phantom: std::marker::PhantomData,
            items: terrane_collection_support::List::<
                std::sync::Arc<TerraneSharedCell<TerraneType54>>,
            >::new(Vec::new()),
        }
    }
    pub fn remember(&mut self, value: std::sync::Arc<TerraneSharedCell<TerraneType54>>) {
        {
            let __terrane_collection_argument_0 = value.clone();
            self.items.append(__terrane_collection_argument_0);
        };
    }
}
fn count(
    items: std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
) -> terrane_int_support::Int {
    println!("{}", String::from("counting"));
    return terrane_int_support::Int::from(
        {
            let __terrane_value = items
                .lock()
                .expect("shared reference lock poisoned")
                .clone();
            __terrane_value
        }
            .length(),
    );
}
fn trial(flag: bool) {
    let extra: String;
    let extra_loan: &String;
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let moved: String;
    extra = String::from("extra");
    extra_loan = &extra;
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    {
        let __terrane_owner_0 = bag.clone();
        let __terrane_collection_argument_0 = extra_loan;
        __terrane_owner_0
            .lock()
            .expect("reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    println!("{}", terrane_scalar_support::scalar_text(&count(handle.clone())));
    {
        let __terrane_owner_1 = bag.clone();
        let __terrane_collection_argument_0 = loan;
        __terrane_owner_1
            .lock()
            .expect("reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    {
        let __terrane_owner_2 = bag.clone();
        let __terrane_collection_argument_0 = extra_loan;
        __terrane_owner_2
            .lock()
            .expect("reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    println!("{}", terrane_scalar_support::scalar_text(&count(bag.clone())));
    if flag {
        let loan;
        loan = &source;
        let bag;
        bag = std::sync::Arc::new(
            TerraneSharedCell::new(
                terrane_collection_support::List::<&String>::new(vec![loan]),
            ),
        );
        let extra_loan;
        extra_loan = &extra;
        {
            let __terrane_owner_3 = bag.clone();
            let __terrane_collection_argument_0 = extra_loan;
            __terrane_owner_3
                .lock()
                .expect("reference lock poisoned")
                .append(__terrane_collection_argument_0);
        };
        {
            let __terrane_owner_4 = bag.clone();
            let __terrane_collection_argument_0 = loan;
            __terrane_owner_4
                .lock()
                .expect("reference lock poisoned")
                .append(__terrane_collection_argument_0);
        };
        {
            let __terrane_owner_5 = bag.clone();
            let __terrane_collection_argument_0 = extra_loan;
            __terrane_owner_5
                .lock()
                .expect("reference lock poisoned")
                .append(__terrane_collection_argument_0);
        };
        let handle;
        handle = bag.clone();
        owned = {
            let __terrane_empty = owned;
            let mut owned = Holder::<
                terrane_collection_support::List<&String>,
            >::terrane_construct();
            owned.remember(handle.clone());
            drop(owned);
            __terrane_empty
        };
        owned.remember(handle.clone());
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_6 =
            __terrane_raised(owned.items
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:33:20-33:34 */)), 0 /* terrane-site: case.trn:33:20-33:34 */); __terrane_raised(__terrane_owner_6.lock()
            .expect("shared reference lock poisoned")
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            1 /* terrane-site: case.trn:33:20-33:37 */)), 1 /* terrane-site: case.trn:33:20-33:37 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_7 =
            __terrane_raised(owned.items
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            2 /* terrane-site: case.trn:34:20-34:34 */)), 2 /* terrane-site: case.trn:34:20-34:34 */); __terrane_raised(__terrane_owner_7.lock()
            .expect("shared reference lock poisoned")
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            3 /* terrane-site: case.trn:34:20-34:37 */)), 3 /* terrane-site: case.trn:34:20-34:37 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_8 =
            __terrane_raised(owned.items
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            4 /* terrane-site: case.trn:35:20-35:34 */)), 4 /* terrane-site: case.trn:35:20-35:34 */); __terrane_raised(__terrane_owner_8.lock()
            .expect("shared reference lock poisoned")
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(2_i128)),
            5 /* terrane-site: case.trn:35:20-35:37 */)), 5 /* terrane-site: case.trn:35:20-35:37 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_9 =
            __terrane_raised(owned.items
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            6 /* terrane-site: case.trn:36:20-36:34 */)), 6 /* terrane-site: case.trn:36:20-36:34 */); __terrane_raised(__terrane_owner_9.lock()
            .expect("shared reference lock poisoned")
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(3_i128)),
            7 /* terrane-site: case.trn:36:20-36:37 */)), 7 /* terrane-site: case.trn:36:20-36:37 */) })
        );
    } else {
        moved = extra;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn main() {
    trial(true);
    trial(false);
}
