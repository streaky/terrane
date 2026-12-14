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
    pub fn forward(
        &mut self,
        value: std::sync::Arc<TerraneSharedCell<TerraneType54>>,
        ignored: &String,
    ) {
        let _ = &ignored;
        {
            let __terrane_shared_argument_0 = value.clone();
            self.remember(__terrane_shared_argument_0)
        };
    }
}
fn store<TerraneType54>(
    target: &mut Holder<TerraneType54>,
    value: std::sync::Arc<TerraneSharedCell<TerraneType54>>,
    ignored: &String,
) {
    {
        let __terrane_shared_argument_0 = value.clone();
        let __terrane_shared_argument_1 = ignored;
        (*target).forward(__terrane_shared_argument_0, __terrane_shared_argument_1)
    };
}
fn main() {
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
    let retained: String;
    let unused: String;
    let retained_loan: &String;
    let unused_loan: &String;
    let retained_bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let retained_handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut backing: Holder<terrane_collection_support::List<&String>>;
    let writer: &mut Holder<terrane_collection_support::List<&String>>;
    let moved_unused: String;
    let moved_retained: String;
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
        let __terrane_shared_argument_0 = handle.clone();
        owned.remember(__terrane_shared_argument_0)
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    retained = String::from("retained");
    unused = String::from("unused");
    retained_loan = &retained;
    unused_loan = &unused;
    retained_bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![retained_loan]),
        ),
    );
    retained_handle = retained_bag.clone();
    backing = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    writer = &mut backing;
    store(&mut *writer, retained_handle.clone(), unused_loan);
    moved_unused = unused;
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(backing
        .items.length()))
    );
    moved_retained = retained;
    println!(
        "{}{}", terrane_scalar_support::scalar_text(&moved_unused),
        terrane_scalar_support::scalar_text(&moved_retained)
    );
}
