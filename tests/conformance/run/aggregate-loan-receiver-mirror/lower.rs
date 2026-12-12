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
    let owned: Holder<terrane_collection_support::List<&String>>;
    let moved: String;
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    if flag {
        owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    } else {
        owned = {
            let mut owned = Holder::<
                terrane_collection_support::List<&String>,
            >::terrane_construct();
            owned.remember(handle.clone());
            let __terrane_replacement = Holder::<
                terrane_collection_support::List<&String>,
            >::terrane_construct();
            drop(owned);
            __terrane_replacement
        };
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn reversed(flag: bool) {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let next_source: String;
    let next_loan: &String;
    let next_bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let next_handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let moved: String;
    source = String::from("reversed");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    next_source = String::from("next");
    next_loan = &next_source;
    next_bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![next_loan]),
        ),
    );
    next_handle = next_bag.clone();
    if flag {
        owned = {
            let mut owned = Holder::<
                terrane_collection_support::List<&String>,
            >::terrane_construct();
            owned.remember(handle.clone());
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                .items.length()))
            );
            let __terrane_replacement = Holder::<
                terrane_collection_support::List<&String>,
            >::terrane_construct();
            drop(owned);
            __terrane_replacement
        };
    } else {
        owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    }
    owned.remember(next_handle.clone());
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn main() {
    trial(true);
    trial(false);
    reversed(true);
    reversed(false);
}
