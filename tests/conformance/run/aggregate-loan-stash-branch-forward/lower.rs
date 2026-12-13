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
fn keep<'loan_arg0: 'loan_arg1, 'loan_arg1: 'loan_arg0>(
    items: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
    >,
    stash: &mut terrane_collection_support::List<
        std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_arg1 String>>,
        >,
    >,
) -> terrane_int_support::Int {
    println!("{}", String::from("kept"));
    {
        let __terrane_collection_argument_0 = items.clone();
        stash.append(__terrane_collection_argument_0);
    };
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
fn forward<'loan_arg0: 'loan_arg1, 'loan_arg1: 'loan_arg0>(
    stash: &mut terrane_collection_support::List<
        std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
        >,
    >,
    items: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_arg1 String>>,
    >,
) -> terrane_int_support::Int {
    return keep(items.clone(), &mut *stash);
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
    let mut stash: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let moved: String;
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    println!(
        "{}", terrane_scalar_support::scalar_text(&forward(&mut stash, handle.clone()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&forward(&mut stash, handle.clone()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(stash
        .length()))
    );
    if flag {
        let loan;
        loan = &source;
        let bag;
        bag = std::sync::Arc::new(
            TerraneSharedCell::new(
                terrane_collection_support::List::<&String>::new(vec![loan]),
            ),
        );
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
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_0 =
            __terrane_raised(owned.items
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:33:16-33:30 */)), 0 /* terrane-site: case.trn:33:16-33:30 */); __terrane_raised(__terrane_owner_0.lock()
            .expect("shared reference lock poisoned")
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            1 /* terrane-site: case.trn:33:16-33:33 */)), 1 /* terrane-site: case.trn:33:16-33:33 */) })
        );
    } else {
        moved = source;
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
