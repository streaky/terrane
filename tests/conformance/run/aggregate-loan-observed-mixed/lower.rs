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
fn reverse(flag: bool) {
    let mut source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let moved: String;
    source = String::from("old");
    let _ = &source;
    source = String::from("direct");
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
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
    } else {
        loan = &source;
        bag = std::sync::Arc::new(
            TerraneSharedCell::new(
                terrane_collection_support::List::<&String>::new(vec![loan]),
            ),
        );
        handle = bag.clone();
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_0 = &handle;
            let __terrane_read_guard_1 = __terrane_owner_0.lock()
            .expect("shared reference lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_1.length()) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_2 = &bag;
            let __terrane_read_guard_3 = __terrane_owner_2.lock()
            .expect("reference lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_3.length()) })
        );
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn both(flag: bool) {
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
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_4 = &handle; let
        __terrane_read_guard_5 = __terrane_owner_4.lock()
        .expect("shared reference lock poisoned");
        terrane_int_support::Int::from(__terrane_read_guard_5.length()) })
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
    } else {
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_6 = &bag;
            let __terrane_read_guard_7 = __terrane_owner_6.lock()
            .expect("reference lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_7.length()) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_8 = &handle;
            let __terrane_read_guard_9 = __terrane_owner_8.lock()
            .expect("shared reference lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_9.length()) })
        );
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn partial(flag: bool) {
    let mut source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let moved: String;
    source = String::from("old");
    let _ = &source;
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_10 = &bag; let
        __terrane_read_guard_11 = __terrane_owner_10.lock()
        .expect("reference lock poisoned");
        terrane_int_support::Int::from(__terrane_read_guard_11.length()) })
    );
    if flag {
        handle = bag.clone();
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_12 =
            &handle; let __terrane_read_guard_13 = __terrane_owner_12.lock()
            .expect("shared reference lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_13.length()) })
        );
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
        let handle;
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
}
fn direct(flag: bool) {
    let mut source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let moved: String;
    source = String::from("old");
    let _ = &source;
    source = String::from("direct");
    loan = &source;
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    println!("{}", terrane_scalar_support::scalar_text(&* loan));
    if flag {
        let loan;
        loan = &source;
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
    } else {
        println!("{}", terrane_scalar_support::scalar_text(&* loan));
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn all(flag: bool) {
    let mut source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let moved: String;
    source = String::from("old");
    let _ = &source;
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    println!("{}", terrane_scalar_support::scalar_text(&* loan));
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_14 = &bag; let
        __terrane_read_guard_15 = __terrane_owner_14.lock()
        .expect("reference lock poisoned");
        terrane_int_support::Int::from(__terrane_read_guard_15.length()) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_16 = &handle;
        let __terrane_read_guard_17 = __terrane_owner_16.lock()
        .expect("shared reference lock poisoned");
        terrane_int_support::Int::from(__terrane_read_guard_17.length()) })
    );
    if flag {
        println!("{}", terrane_scalar_support::scalar_text(&* loan));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_18 = &bag;
            let __terrane_read_guard_19 = __terrane_owner_18.lock()
            .expect("reference lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_19.length()) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_20 =
            &handle; let __terrane_read_guard_21 = __terrane_owner_20.lock()
            .expect("shared reference lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_21.length()) })
        );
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
        let handle;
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
}
fn main() {
    reverse(true);
    reverse(false);
    both(true);
    both(false);
    partial(true);
    partial(false);
    direct(true);
    direct(false);
    all(true);
    all(false);
}
