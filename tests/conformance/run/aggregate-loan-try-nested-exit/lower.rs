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
    let mut source: Option<String> = None;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let mut moved: Option<String> = None;
    let _ = source.insert(String::from("direct"));
    loan = source.as_ref().expect("flow-proven available binding");
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        '__terrane_pending_continue_0: {
            '__terrane_pending_break_0: {
                let __terrane_pending_value: () = '__terrane_pending_return_0: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                        #[allow(unused_labels, unreachable_code)]
                        '__terrane_after_1: {
                            '__terrane_pending_continue_1: {
                                '__terrane_pending_break_1: {
                                    let __terrane_pending_value: () = '__terrane_pending_return_1: {
                                        let __terrane_pending_error: TerraneError = '__terrane_pending_error_1: {
                                            if flag {
                                                let _ = moved
                                                    .insert(source.take().expect("flow-proven availability"));
                                                println!(
                                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                                    .expect("flow-proven available binding"))
                                                );
                                                break '__terrane_pending_return_1 ();
                                            }
                                            {
                                                let __terrane_shared_argument_0 = handle.clone();
                                                owned.remember(__terrane_shared_argument_0)
                                            };
                                            println!("{}", terrane_scalar_support::scalar_text(&7));
                                            break '__terrane_after_1;
                                        };
                                    };
                                    println!("{}", terrane_scalar_support::scalar_text(&7));
                                    break '__terrane_pending_return_0 __terrane_pending_value;
                                };
                            };
                        }
                        println!(
                            "{}",
                            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                            .items.length()))
                        );
                        println!("{}", terrane_scalar_support::scalar_text(&8));
                        break '__terrane_after_0;
                    };
                };
                println!("{}", terrane_scalar_support::scalar_text(&8));
                return __terrane_pending_value;
            };
        };
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_0 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:29:24-29:25 */); __terrane_raised(owned.items
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:29:12-29:26 */) };
        { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:29:27-29:28 */);
        __terrane_raised(__terrane_owner_0.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        3 /* terrane-site: case.trn:29:12-29:29 */) } })
    );
}
fn main() {
    trial(true);
    trial(false);
}
