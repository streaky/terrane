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
fn trial(flag: bool) {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let extra: String;
    let extra_loan: &String;
    let moved: String;
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    extra = String::from("extra");
    extra_loan = &extra;
    {
        let __terrane_owner_0 = bag.clone();
        let __terrane_collection_argument_0 = extra_loan;
        __terrane_owner_0
            .lock()
            .expect("reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    if flag {
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    } else {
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
            let __terrane_owner_1 = bag.clone();
            let __terrane_collection_argument_0 = extra_loan;
            __terrane_owner_1
                .lock()
                .expect("reference lock poisoned")
                .append(__terrane_collection_argument_0);
        };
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
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_2 =
            __terrane_raised(owned.items
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:27:16-27:30 */)), 0 /* terrane-site: case.trn:27:16-27:30 */); __terrane_raised(__terrane_owner_2.lock()
            .expect("shared reference lock poisoned")
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            1 /* terrane-site: case.trn:27:16-27:33 */)), 1 /* terrane-site: case.trn:27:16-27:33 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_3 =
            __terrane_raised(owned.items
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            2 /* terrane-site: case.trn:28:16-28:30 */)), 2 /* terrane-site: case.trn:28:16-28:30 */); __terrane_raised(__terrane_owner_3.lock()
            .expect("shared reference lock poisoned")
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            3 /* terrane-site: case.trn:28:16-28:33 */)), 3 /* terrane-site: case.trn:28:16-28:33 */) })
        );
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
