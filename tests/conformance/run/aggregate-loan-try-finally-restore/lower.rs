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
fn trial(fail: bool) {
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
    let _ = source.insert(String::from("restored"));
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
                        '__terrane_normal_0: {
                            let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                                #[allow(unused_labels, unreachable_code)]
                                '__terrane_after_1: {
                                    '__terrane_pending_continue_1: {
                                        '__terrane_pending_break_1: {
                                            let __terrane_pending_value: () = '__terrane_pending_return_1: {
                                                let __terrane_pending_error: TerraneError = '__terrane_pending_error_1: {
                                                    {
                                                        let __terrane_shared_argument_0 = handle.clone();
                                                        owned.remember(__terrane_shared_argument_0)
                                                    };
                                                    if fail {
                                                        break '__terrane_pending_error_1 TerraneError::raised(
                                                            TerraneErrorKind::ArithmeticOverflow,
                                                            0 /* terrane-site: case.trn:22:17-22:42 */,
                                                        );
                                                    }
                                                    println!(
                                                        "{}",
                                                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                                                        .items.length()))
                                                    );
                                                    owned = Holder::<
                                                        terrane_collection_support::List<&String>,
                                                    >::terrane_construct();
                                                    let _ = &owned;
                                                    break '__terrane_after_1;
                                                };
                                                println!(
                                                    "{}",
                                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                                                    .items.length()))
                                                );
                                                owned = Holder::<
                                                    terrane_collection_support::List<&String>,
                                                >::terrane_construct();
                                                let _ = &owned;
                                                break '__terrane_catch_0 __terrane_pending_error;
                                            };
                                        };
                                    };
                                }
                                break '__terrane_normal_0;
                            };
                            if __terrane_error_0.kind
                                == TerraneErrorKind::ArithmeticOverflow
                            {
                                let _ = moved
                                    .insert(source.take().expect("flow-proven availability"));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                    .expect("flow-proven available binding"))
                                );
                                println!(
                                    "{}",
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                                    .items.length()))
                                );
                                break '__terrane_pending_return_0 ();
                            }
                            break '__terrane_pending_error_0 __terrane_error_0;
                        }
                        break '__terrane_after_0;
                    };
                    __terrane_uncaught(__terrane_pending_error);
                };
                return __terrane_pending_value;
            };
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
