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
fn arm_read_then_retarget(flag: bool) {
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
    let mut view: &terrane_collection_support::List<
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
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    println!("{}", terrane_scalar_support::scalar_text(&keep(bag.clone(), &mut stash)));
    view = &stash;
    let mut __terrane_length_651 = view.length();
    spare = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    if flag {
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(view
            .length()))
        );
        view = &spare;
        __terrane_length_651 = view.length();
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
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(view
            .length()))
        );
        view = &spare;
        __terrane_length_651 = view.length();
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
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(__terrane_length_651))
    );
}
fn one_arm_correlated(flag: bool) {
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
    let mut view: &terrane_collection_support::List<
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
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    println!("{}", terrane_scalar_support::scalar_text(&keep(bag.clone(), &mut stash)));
    view = &stash;
    let mut __terrane_length_1344 = view.length();
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_2 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:49:17-49:18 */); __terrane_raised((* view)
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:49:12-49:19 */) };
        { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:49:20-49:21 */);
        __terrane_raised(__terrane_owner_2.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        3 /* terrane-site: case.trn:49:12-49:22 */) } })
    );
    spare = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    if flag {
        view = &spare;
        __terrane_length_1344 = view.length();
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
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(__terrane_length_1344))
    );
}
fn one_arm_correlated_discarded(flag: bool) {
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
    let mut view: &terrane_collection_support::List<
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
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    println!("{}", terrane_scalar_support::scalar_text(&keep(bag.clone(), &mut stash)));
    view = &stash;
    let mut __terrane_length_1990 = view.length();
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_3 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        4 /* terrane-site: case.trn:71:17-71:18 */); __terrane_raised((* view)
        .get_or_error(__terrane_index), 5 /* terrane-site: case.trn:71:12-71:19 */) };
        { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        6 /* terrane-site: case.trn:71:20-71:21 */);
        __terrane_raised(__terrane_owner_3.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        7 /* terrane-site: case.trn:71:12-71:22 */) } })
    );
    spare = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    if flag {
        view = &spare;
        __terrane_length_1990 = view.length();
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    } else {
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
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(__terrane_length_1990))
    );
}
fn main() {
    arm_read_then_retarget(true);
    arm_read_then_retarget(false);
    one_arm_correlated(true);
    one_arm_correlated(false);
    one_arm_correlated_discarded(true);
    one_arm_correlated_discarded(false);
}
