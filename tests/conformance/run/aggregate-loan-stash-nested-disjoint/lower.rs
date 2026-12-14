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
    pub sibling: terrane_collection_support::List<terrane_int_support::Int>,
    pub marker: terrane_int_support::Int,
    pub title: String,
}
impl<'loan_fields> Inner<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            stash: terrane_collection_support::List::<
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&String>>,
                >,
            >::new(Vec::new()),
            sibling: terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(
                vec![
                    terrane_int_support::Int::from(4_i128),
                    terrane_int_support::Int::from(5_i128)
                ],
            ),
            marker: terrane_int_support::Int::from(17_i128),
            title: String::from("sibling"),
        }
    }
}
#[derive(Clone)]
pub struct Outer<'loan_fields> {
    pub __trn_696e: Inner<'loan_fields>,
    pub other: terrane_collection_support::List<terrane_int_support::Int>,
}
impl<'loan_fields> Outer<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            __trn_696e: Inner::terrane_construct(),
            other: terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(vec![terrane_int_support::Int::from(3_i128)]),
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
    let mut b: Outer<'_>;
    let __terrane_field_994;
    let __terrane_field_1146;
    let __terrane_field_810;
    let moved: String;
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    b = Outer::terrane_construct();
    __terrane_field_994 = &b.__trn_696e.marker;
    __terrane_field_1146 = &b.__trn_696e.sibling;
    __terrane_field_810 = &b.other;
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from((*
        __terrane_field_810).length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&keep(bag.clone(), &mut b.__trn_696e
        .stash))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_2 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:35:23-35:24 */); __terrane_raised(b.__trn_696e
        .stash.get_or_error(__terrane_index), 1 /* terrane-site: case.trn:35:12-35:25 */) }; { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:35:26-35:27 */);
        __terrane_raised(__terrane_owner_2.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        3 /* terrane-site: case.trn:35:12-35:28 */) } })
    );
    if flag {
        moved = source;
        println!("{}", terrane_scalar_support::scalar_text(&moved));
        println!(
            "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from((*
            __terrane_field_810).length()))
        );
        println!("{}", terrane_scalar_support::scalar_text(&* __terrane_field_994));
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
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from((*
        __terrane_field_1146).length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn direct_store(flag: bool) {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut b: Outer<'_>;
    let __terrane_field_1537;
    let __terrane_field_1564;
    let __terrane_field_1501;
    let moved: String;
    let message: String;
    source = String::from("stored");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    if flag {
        b = Outer::terrane_construct();
        __terrane_field_1537 = &b.__trn_696e.marker;
        __terrane_field_1564 = &b.__trn_696e.sibling;
        __terrane_field_1501 = &b.__trn_696e.title;
    } else {
        return ();
    }
    {
        let __terrane_collection_argument_0 = handle.clone();
        b.__trn_696e.stash.append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_3 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        4 /* terrane-site: case.trn:58:23-58:24 */); __terrane_raised(b.__trn_696e
        .stash.get_or_error(__terrane_index), 5 /* terrane-site: case.trn:58:12-58:25 */) }; { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        6 /* terrane-site: case.trn:58:26-58:27 */);
        __terrane_raised(__terrane_owner_3.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        7 /* terrane-site: case.trn:58:12-58:28 */) } })
    );
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    message = (*__terrane_field_1501).clone();
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&message), String::from(" "),
        terrane_scalar_support::scalar_text(&((* __terrane_field_1537).clone() +
        terrane_int_support::Int::from(1_i128)))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from((*
        __terrane_field_1564).length()))
    );
}
fn main() {
    trial(true);
    trial(false);
    direct_store(false);
    direct_store(true);
}
