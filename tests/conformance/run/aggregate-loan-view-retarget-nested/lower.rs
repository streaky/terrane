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
    return {
        let __terrane_owner_0 = &items;
        let __terrane_read_guard_1 = __terrane_owner_0
            .lock()
            .expect("shared reference lock poisoned");
        terrane_int_support::Int::from(__terrane_read_guard_1.length())
    };
}
#[derive(Clone)]
pub struct Inner<'loan_fields> {
    pub stash: terrane_collection_support::List<
        std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_fields String>>,
        >,
    >,
}
impl<'loan_fields> Inner<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            stash: terrane_collection_support::List::<
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&String>>,
                >,
            >::new(Vec::new()),
        }
    }
}
#[derive(Clone)]
pub struct Outer<'loan_fields> {
    pub __trn_696e: Inner<'loan_fields>,
}
impl<'loan_fields> Outer<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            __trn_696e: Inner::terrane_construct(),
        }
    }
}
#[derive(Clone)]
pub struct TerraneNsAppBoxIdentity2F61707000626F78<'loan_fields> {
    pub middle: Outer<'loan_fields>,
}
impl<'loan_fields> TerraneNsAppBoxIdentity2F61707000626F78<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            middle: Outer::terrane_construct(),
        }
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
    let mut b: TerraneNsAppBoxIdentity2F61707000626F78<'_>;
    let view: &terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let spare: terrane_collection_support::List<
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
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    b = TerraneNsAppBoxIdentity2F61707000626F78::terrane_construct();
    println!(
        "{}", terrane_scalar_support::scalar_text(&keep(bag.clone(), &mut b.middle
        .__trn_696e.stash))
    );
    view = &b.middle.__trn_696e.stash;
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_2 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:34:17-34:18 */); __terrane_raised((* view)
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:34:12-34:19 */) };
        { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:34:20-34:21 */);
        __terrane_raised(__terrane_owner_2.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        3 /* terrane-site: case.trn:34:12-34:22 */) } })
    );
    spare = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    let view = &spare;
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
        handle = bag.clone();
        owned = {
            let __terrane_empty = owned;
            let mut owned = Holder::<
                terrane_collection_support::List<&String>,
            >::terrane_construct();
            {
                let __terrane_shared_argument_0 = handle.clone();
                owned.remember(__terrane_shared_argument_0)
            };
            drop(owned);
            __terrane_empty
        };
        {
            let __terrane_shared_argument_0 = handle.clone();
            owned.remember(__terrane_shared_argument_0)
        };
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(view
        .length()))
    );
}
fn main() {
    trial(true);
    trial(false);
}
