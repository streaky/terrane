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
    source = String::from("first");
    loop {
        owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
        if flag {
            moved = source;
            println!("{}", terrane_scalar_support::scalar_text(&moved));
            source = String::from("second");
        } else {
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
        }
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
            .items.length()))
        );
        break;
    }
    if flag {
        println!("{}", terrane_scalar_support::scalar_text(&source));
    }
}
fn main() {
    trial(true);
    trial(false);
}
