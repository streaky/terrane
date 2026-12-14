// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct HolderStorage<'loan_fields> {
    pub items: terrane_collection_support::List<
        std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_fields String>>,
        >,
    >,
}
impl<'loan_fields> HolderStorage<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            items: terrane_collection_support::List::<
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&String>>,
                >,
            >::new(Vec::new()),
        }
    }
    pub fn remember<'loan_arg0: 'loan_fields>(
        &mut self,
        value: std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
        >,
    )
    where
        'loan_fields: 'loan_arg0,
    {
        {
            let __terrane_collection_argument_0 = value.clone();
            self.items.append(__terrane_collection_argument_0);
        };
    }
}
#[derive(Clone)]
pub enum Holder<'loan_fields> {
    Own(HolderStorage<'loan_fields>),
    Child(Child<'loan_fields>),
}
impl<'loan_fields> Holder<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self::Own(HolderStorage::terrane_construct())
    }
    pub fn remember<'loan_arg0: 'loan_fields>(
        &mut self,
        value: std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
        >,
    )
    where
        'loan_fields: 'loan_arg0,
    {
        match self {
            Self::Own(value_) => value_.remember(value),
            Self::Child(value_) => value_.remember(value),
        }
    }
    pub fn terrane_field_items(
        &self,
    ) -> &terrane_collection_support::List<
        std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_fields String>>,
        >,
    > {
        match self {
            Self::Own(value) => &value.items,
            Self::Child(value) => &value.items,
        }
    }
    pub fn terrane_field_items_mut(
        &mut self,
    ) -> &mut terrane_collection_support::List<
        std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_fields String>>,
        >,
    > {
        match self {
            Self::Own(value) => &mut value.items,
            Self::Child(value) => &mut value.items,
        }
    }
}
#[derive(Clone)]
pub struct Child<'loan_fields> {
    pub items: terrane_collection_support::List<
        std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_fields String>>,
        >,
    >,
}
impl<'loan_fields> Child<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            items: terrane_collection_support::List::<
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&String>>,
                >,
            >::new(Vec::new()),
        }
    }
    pub fn remember<'loan_arg0: 'loan_fields>(
        &mut self,
        value: std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
        >,
    )
    where
        'loan_fields: 'loan_arg0,
    {
        {
            let __terrane_collection_argument_0 = value.clone();
            self.items.append(__terrane_collection_argument_0);
        };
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
fn trial(flag: bool) {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Child<'_>;
    let mut stash: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let view: &mut terrane_collection_support::List<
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
    owned = Child::terrane_construct();
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    println!("{}", terrane_scalar_support::scalar_text(&keep(bag.clone(), &mut stash)));
    view = &mut stash;
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(view
        .length()))
    );
    if flag {
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
    } else {
        owned = {
            let __terrane_empty = owned;
            let mut owned = Child::terrane_construct();
            {
                let __terrane_shared_argument_0 = handle.clone();
                owned.remember(__terrane_shared_argument_0)
            };
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                .items.length()))
            );
            drop(owned);
            __terrane_empty
        };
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
