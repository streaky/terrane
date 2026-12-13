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
            owned.remember(handle.clone());
            drop(owned);
            __terrane_empty
        };
        owned.remember(handle.clone());
    } else {
        loan = &source;
        bag = std::sync::Arc::new(
            TerraneSharedCell::new(
                terrane_collection_support::List::<&String>::new(vec![loan]),
            ),
        );
        handle = bag.clone();
        println!(
            "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from({
            let __terrane_value = handle.lock().expect("shared reference lock poisoned")
            .clone(); __terrane_value } .length()))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from({
            let __terrane_value = bag.lock().expect("reference lock poisoned").clone();
            __terrane_value } .length()))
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
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from({ let
        __terrane_value = handle.lock().expect("shared reference lock poisoned").clone();
        __terrane_value } .length()))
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
    } else {
        println!(
            "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from({
            let __terrane_value = bag.lock().expect("reference lock poisoned").clone();
            __terrane_value } .length()))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from({
            let __terrane_value = handle.lock().expect("shared reference lock poisoned")
            .clone(); __terrane_value } .length()))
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
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from({ let
        __terrane_value = bag.lock().expect("reference lock poisoned").clone();
        __terrane_value } .length()))
    );
    if flag {
        handle = bag.clone();
        println!(
            "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from({
            let __terrane_value = handle.lock().expect("shared reference lock poisoned")
            .clone(); __terrane_value } .length()))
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
            owned.remember(handle.clone());
            drop(owned);
            __terrane_empty
        };
        owned.remember(handle.clone());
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
            owned.remember(handle.clone());
            drop(owned);
            __terrane_empty
        };
        owned.remember(handle.clone());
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
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from({ let
        __terrane_value = bag.lock().expect("reference lock poisoned").clone();
        __terrane_value } .length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from({ let
        __terrane_value = handle.lock().expect("shared reference lock poisoned").clone();
        __terrane_value } .length()))
    );
    if flag {
        println!("{}", terrane_scalar_support::scalar_text(&* loan));
        println!(
            "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from({
            let __terrane_value = bag.lock().expect("reference lock poisoned").clone();
            __terrane_value } .length()))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from({
            let __terrane_value = handle.lock().expect("shared reference lock poisoned")
            .clone(); __terrane_value } .length()))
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
            owned.remember(handle.clone());
            drop(owned);
            __terrane_empty
        };
        owned.remember(handle.clone());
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
