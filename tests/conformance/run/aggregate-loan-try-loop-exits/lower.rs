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
fn trial(store: bool) {
    let mut source: Option<String> = None;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let mut index: terrane_int_support::Int;
    let mut moved: Option<String> = None;
    let _ = source.insert(String::from("moved"));
    loan = source.as_ref().expect("flow-proven available binding");
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    index = terrane_int_support::Int::from(0_i128);
    #[allow(unused_labels)]
    '__terrane_break_0: while index < terrane_int_support::Int::from(4_i128) {
        index = &index + &terrane_int_support::Int::from(1_i128);
        #[allow(unused_labels, unreachable_code)]
        '__terrane_after_0: {
            '__terrane_pending_continue_0: {
                '__terrane_pending_break_0: {
                    let __terrane_pending_value: () = '__terrane_pending_return_0: {
                        let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                            if index == terrane_int_support::Int::from(1_i128) {
                                break '__terrane_pending_continue_0;
                            }
                            if index > terrane_int_support::Int::from(2_i128) {
                                if !store {
                                    let _ = moved
                                        .insert(source.take().expect("flow-proven availability"));
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                        .expect("flow-proven available binding"))
                                    );
                                    break '__terrane_pending_break_0;
                                }
                                {
                                    let __terrane_shared_argument_0 = handle.clone();
                                    owned.remember(__terrane_shared_argument_0)
                                };
                                println!(
                                    "{}{}", String::from("stored "),
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                                    .items.length()))
                                );
                                break '__terrane_pending_return_0 ();
                            }
                            println!("{}", String::from("normal"));
                            println!(
                                "{}{}", String::from("finally "),
                                terrane_scalar_support::scalar_text(&index)
                            );
                            break '__terrane_after_0;
                        };
                    };
                    println!(
                        "{}{}", String::from("finally "),
                        terrane_scalar_support::scalar_text(&index)
                    );
                    return __terrane_pending_value;
                };
                println!(
                    "{}{}", String::from("finally "),
                    terrane_scalar_support::scalar_text(&index)
                );
                break '__terrane_break_0;
            };
            println!(
                "{}{}", String::from("finally "),
                terrane_scalar_support::scalar_text(&index)
            );
            continue '__terrane_break_0;
        }
        println!(
            "{}{}", String::from("after try "),
            terrane_scalar_support::scalar_text(&index)
        );
    }
    println!(
        "{}{}", String::from("after loop "), terrane_scalar_support::scalar_text(&index)
    );
}
fn nested(mode: terrane_int_support::Int) -> terrane_int_support::Int {
    let mut source: Option<String> = None;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let mut index: terrane_int_support::Int;
    let mut moved: Option<String> = None;
    let _ = source.insert(String::from("nested move"));
    loan = source.as_ref().expect("flow-proven available binding");
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    index = terrane_int_support::Int::from(0_i128);
    '__terrane_break_1: while index < terrane_int_support::Int::from(3_i128) {
        '__terrane_continue_1: {
            #[allow(unused_labels, unreachable_code)]
            '__terrane_after_1: {
                '__terrane_pending_continue_1: {
                    '__terrane_pending_break_1: {
                        let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_1: {
                            let __terrane_pending_error: TerraneError = '__terrane_pending_error_1: {
                                #[allow(unused_labels, unreachable_code)]
                                '__terrane_after_2: {
                                    '__terrane_pending_continue_2: {
                                        '__terrane_pending_break_2: {
                                            let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_2: {
                                                let __terrane_pending_error: TerraneError = '__terrane_pending_error_2: {
                                                    '__terrane_normal_2: {
                                                        let __terrane_error_2: TerraneError = '__terrane_catch_2: {
                                                            if index == terrane_int_support::Int::from(0_i128) {
                                                                break '__terrane_catch_2 TerraneError::raised(
                                                                    TerraneErrorKind::CoercionError,
                                                                    0 /* terrane-site: case.trn:48:21-48:41 */,
                                                                );
                                                            }
                                                            if index == terrane_int_support::Int::from(1_i128) {
                                                                let _ = moved
                                                                    .insert(source.take().expect("flow-proven availability"));
                                                                println!(
                                                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                                                    .expect("flow-proven available binding"))
                                                                );
                                                                break '__terrane_pending_break_2;
                                                            }
                                                            {
                                                                let __terrane_shared_argument_0 = handle.clone();
                                                                owned.remember(__terrane_shared_argument_0)
                                                            };
                                                            println!(
                                                                "{}{}", String::from("nested store "),
                                                                terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                                                                .items.length()))
                                                            );
                                                            break '__terrane_pending_return_2 terrane_int_support::Int::from(
                                                                100_i128,
                                                            );
                                                        };
                                                        if __terrane_error_2.kind == TerraneErrorKind::CoercionError
                                                        {
                                                            println!("{}", String::from("caught"));
                                                            break '__terrane_pending_continue_2;
                                                        }
                                                        break '__terrane_pending_error_2 __terrane_error_2;
                                                    }
                                                };
                                                println!(
                                                    "{}{}", String::from("inner finally "),
                                                    terrane_scalar_support::scalar_text(&index)
                                                );
                                                break '__terrane_pending_error_1 __terrane_pending_error;
                                            };
                                            println!(
                                                "{}{}", String::from("inner finally "),
                                                terrane_scalar_support::scalar_text(&index)
                                            );
                                            break '__terrane_pending_return_1 __terrane_pending_value;
                                        };
                                        println!(
                                            "{}{}", String::from("inner finally "),
                                            terrane_scalar_support::scalar_text(&index)
                                        );
                                        break '__terrane_pending_break_1;
                                    };
                                    println!(
                                        "{}{}", String::from("inner finally "),
                                        terrane_scalar_support::scalar_text(&index)
                                    );
                                    break '__terrane_pending_continue_1;
                                }
                            };
                            println!(
                                "{}{}", String::from("outer finally "),
                                terrane_scalar_support::scalar_text(&index)
                            );
                            if mode == terrane_int_support::Int::from(2_i128) {
                                break '__terrane_break_1;
                            }
                            if index > terrane_int_support::Int::from(0_i128)
                                && mode == terrane_int_support::Int::from(1_i128)
                            {
                                return &terrane_int_support::Int::from(200_i128) + &index;
                            }
                            __terrane_uncaught(__terrane_pending_error);
                        };
                        println!(
                            "{}{}", String::from("outer finally "),
                            terrane_scalar_support::scalar_text(&index)
                        );
                        if mode == terrane_int_support::Int::from(2_i128) {
                            break '__terrane_break_1;
                        }
                        if index > terrane_int_support::Int::from(0_i128)
                            && mode == terrane_int_support::Int::from(1_i128)
                        {
                            return &terrane_int_support::Int::from(200_i128) + &index;
                        }
                        return __terrane_pending_value;
                    };
                    println!(
                        "{}{}", String::from("outer finally "),
                        terrane_scalar_support::scalar_text(&index)
                    );
                    if mode == terrane_int_support::Int::from(2_i128) {
                        break '__terrane_break_1;
                    }
                    if index > terrane_int_support::Int::from(0_i128)
                        && mode == terrane_int_support::Int::from(1_i128)
                    {
                        return &terrane_int_support::Int::from(200_i128) + &index;
                    }
                    break '__terrane_break_1;
                };
                println!(
                    "{}{}", String::from("outer finally "),
                    terrane_scalar_support::scalar_text(&index)
                );
                if mode == terrane_int_support::Int::from(2_i128) {
                    break '__terrane_break_1;
                }
                if index > terrane_int_support::Int::from(0_i128)
                    && mode == terrane_int_support::Int::from(1_i128)
                {
                    return &terrane_int_support::Int::from(200_i128) + &index;
                }
                break '__terrane_continue_1;
            }
        }
        index = &index + &terrane_int_support::Int::from(1_i128);
    }
    return index.clone();
}
fn main() {
    trial(false);
    trial(true);
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&nested(terrane_int_support::Int::from(0_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&nested(terrane_int_support::Int::from(1_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&nested(terrane_int_support::Int::from(2_i128)))
    );
}
