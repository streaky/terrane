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
        let mut __terrane_constructed_value = Self {
            __terrane_phantom: std::marker::PhantomData,
            items: terrane_collection_support::List::<
                std::sync::Arc<TerraneSharedCell<TerraneType54>>,
            >::new(Vec::new()),
        };
        __terrane_constructed_value.construct();
        __terrane_constructed_value
    }
    pub fn construct(&mut self) {
        println!("{}", String::from("constructed"));
    }
    pub fn remember(&mut self, value: std::sync::Arc<TerraneSharedCell<TerraneType54>>) {
        println!("{}", String::from("remembered"));
        {
            let __terrane_collection_argument_0 = value.clone();
            self.items.append(__terrane_collection_argument_0);
        };
    }
}
fn count(values: terrane_collection_support::List<&String>) -> terrane_int_support::Int {
    return terrane_int_support::Int::from(values.length());
}
fn append_and_count(flag: bool) {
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
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    {
        let __terrane_owner_0 = bag.clone();
        let __terrane_collection_argument_0 = loan;
        __terrane_owner_0
            .lock()
            .expect("reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&count({ let __terrane_value = bag
        .lock().expect("reference lock poisoned").clone(); __terrane_value }))
    );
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
        {
            let __terrane_owner_1 = bag.clone();
            let __terrane_collection_argument_0 = loan;
            __terrane_owner_1
                .lock()
                .expect("reference lock poisoned")
                .append(__terrane_collection_argument_0);
        };
        handle = bag.clone();
        {
            let __terrane_shared_argument_0 = handle.clone();
            owned.remember(__terrane_shared_argument_0)
        };
        owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
        {
            let __terrane_shared_argument_0 = handle.clone();
            owned.remember(__terrane_shared_argument_0)
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_2 = { let
            __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:33:28-33:29 */); __terrane_raised(owned.items
            .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:33:16-33:30 */) }; let __terrane_read_guard_3 = __terrane_owner_2
            .lock().expect("shared reference lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_3.length()) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_4 = { let
            __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            2 /* terrane-site: case.trn:34:28-34:29 */); __terrane_raised(owned.items
            .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:34:16-34:30 */) }; { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            4 /* terrane-site: case.trn:34:31-34:32 */);
            __terrane_raised(__terrane_owner_4.lock()
            .expect("shared reference lock poisoned").get_or_error(__terrane_index),
            5 /* terrane-site: case.trn:34:16-34:33 */) } })
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn append_and_nest(flag: bool) {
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
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    {
        let __terrane_owner_5 = bag.clone();
        let __terrane_collection_argument_0 = loan;
        __terrane_owner_5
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
        {
            let __terrane_owner_6 = bag.clone();
            let __terrane_collection_argument_0 = loan;
            __terrane_owner_6
                .lock()
                .expect("reference lock poisoned")
                .append(__terrane_collection_argument_0);
        };
        handle = bag.clone();
        {
            let __terrane_shared_argument_0 = handle.clone();
            owned.remember(__terrane_shared_argument_0)
        };
        owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
        {
            let __terrane_shared_argument_0 = handle.clone();
            owned.remember(__terrane_shared_argument_0)
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_7 = { let
            __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            6 /* terrane-site: case.trn:52:32-52:33 */); __terrane_raised(owned.items
            .get_or_error(__terrane_index), 7 /* terrane-site: case.trn:52:20-52:34 */) }; let __terrane_read_guard_8 = __terrane_owner_7
            .lock().expect("shared reference lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_8.length()) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_9 = { let
            __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            8 /* terrane-site: case.trn:53:32-53:33 */); __terrane_raised(owned.items
            .get_or_error(__terrane_index), 9 /* terrane-site: case.trn:53:20-53:34 */) }; { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            10 /* terrane-site: case.trn:53:35-53:36 */);
            __terrane_raised(__terrane_owner_9.lock()
            .expect("shared reference lock poisoned").get_or_error(__terrane_index),
            11 /* terrane-site: case.trn:53:20-53:37 */) } })
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn count_and_nest(flag: bool) {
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
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    println!(
        "{}", terrane_scalar_support::scalar_text(&count({ let __terrane_value = bag
        .lock().expect("reference lock poisoned").clone(); __terrane_value }))
    );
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
        {
            let __terrane_shared_argument_0 = handle.clone();
            owned.remember(__terrane_shared_argument_0)
        };
        owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
        {
            let __terrane_shared_argument_0 = handle.clone();
            owned.remember(__terrane_shared_argument_0)
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_10 = { let
            __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            12 /* terrane-site: case.trn:71:32-71:33 */); __terrane_raised(owned.items
            .get_or_error(__terrane_index), 13 /* terrane-site: case.trn:71:20-71:34 */) }; let __terrane_read_guard_11 = __terrane_owner_10
            .lock().expect("shared reference lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_11.length()) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_12 = { let
            __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            14 /* terrane-site: case.trn:72:32-72:33 */); __terrane_raised(owned.items
            .get_or_error(__terrane_index), 15 /* terrane-site: case.trn:72:20-72:34 */) }; { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            16 /* terrane-site: case.trn:72:35-72:36 */);
            __terrane_raised(__terrane_owner_12.lock()
            .expect("shared reference lock poisoned").get_or_error(__terrane_index),
            17 /* terrane-site: case.trn:72:20-72:37 */) } })
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn append_count_and_nest(flag: bool) {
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
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    {
        let __terrane_owner_13 = bag.clone();
        let __terrane_collection_argument_0 = loan;
        __terrane_owner_13
            .lock()
            .expect("reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&count({ let __terrane_value = bag
        .lock().expect("reference lock poisoned").clone(); __terrane_value }))
    );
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
        {
            let __terrane_owner_14 = bag.clone();
            let __terrane_collection_argument_0 = loan;
            __terrane_owner_14
                .lock()
                .expect("reference lock poisoned")
                .append(__terrane_collection_argument_0);
        };
        handle = bag.clone();
        {
            let __terrane_shared_argument_0 = handle.clone();
            owned.remember(__terrane_shared_argument_0)
        };
        owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
        {
            let __terrane_shared_argument_0 = handle.clone();
            owned.remember(__terrane_shared_argument_0)
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_15 = { let
            __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            18 /* terrane-site: case.trn:91:32-91:33 */); __terrane_raised(owned.items
            .get_or_error(__terrane_index), 19 /* terrane-site: case.trn:91:20-91:34 */) }; let __terrane_read_guard_16 = __terrane_owner_15
            .lock().expect("shared reference lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_16.length()) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_17 = { let
            __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            20 /* terrane-site: case.trn:92:32-92:33 */); __terrane_raised(owned.items
            .get_or_error(__terrane_index), 21 /* terrane-site: case.trn:92:20-92:34 */) }; { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            22 /* terrane-site: case.trn:92:35-92:36 */);
            __terrane_raised(__terrane_owner_17.lock()
            .expect("shared reference lock poisoned").get_or_error(__terrane_index),
            23 /* terrane-site: case.trn:92:20-92:37 */) } })
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn main() {
    append_and_count(true);
    append_and_count(false);
    append_and_nest(true);
    append_and_nest(false);
    count_and_nest(true);
    count_and_nest(false);
    append_count_and_nest(true);
    append_count_and_nest(false);
}
