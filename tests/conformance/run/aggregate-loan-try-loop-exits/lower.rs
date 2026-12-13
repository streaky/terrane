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
    let source: String;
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
    source = String::from("moved");
    loan = &source;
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
                let __terrane_completion_0: TerraneCompletion<()> = '__terrane_completion_0: {
                    if index == terrane_int_support::Int::from(1_i128) {
                        break '__terrane_pending_continue_0;
                    }
                    if index > terrane_int_support::Int::from(2_i128) {
                        if !store {
                            let _ = moved.insert(source);
                            println!(
                                "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                .expect("flow-proven available binding"))
                            );
                            break '__terrane_completion_0 TerraneCompletion::Break;
                        }
                        owned.remember(handle.clone());
                        println!(
                            "{}{}", String::from("stored "),
                            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                            .items.length()))
                        );
                        break '__terrane_completion_0 TerraneCompletion::Return(());
                    }
                    println!("{}", String::from("normal"));
                    println!(
                        "{}{}", String::from("finally "),
                        terrane_scalar_support::scalar_text(&index)
                    );
                    break '__terrane_after_0;
                };
                println!(
                    "{}{}", String::from("finally "),
                    terrane_scalar_support::scalar_text(&index)
                );
                match __terrane_completion_0 {
                    TerraneCompletion::Return(value) => return value,
                    TerraneCompletion::Break => break '__terrane_break_0,
                    _ => __terrane_generated_defect("unexpected inline try completion"),
                }
            }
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
    let source: String;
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
    source = String::from("nested move");
    loan = &source;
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
                    let __terrane_completion_1: TerraneCompletion<
                        terrane_int_support::Int,
                    > = '__terrane_completion_1: {
                        #[allow(unused_labels, unreachable_code)]
                        '__terrane_after_2: {
                            '__terrane_pending_continue_2: {
                                let __terrane_completion_2: TerraneCompletion<
                                    terrane_int_support::Int,
                                > = '__terrane_completion_2: {
                                    '__terrane_normal_2: {
                                        let __terrane_error_2: TerraneError = '__terrane_catch_2: {
                                            if index == terrane_int_support::Int::from(0_i128) {
                                                break '__terrane_catch_2 TerraneError::raised(
                                                    TerraneErrorKind::CoercionError,
                                                    0 /* terrane-site: case.trn:48:21-48:41 */,
                                                );
                                            }
                                            if index == terrane_int_support::Int::from(1_i128) {
                                                let _ = moved.insert(source);
                                                println!(
                                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                                    .expect("flow-proven available binding"))
                                                );
                                                break '__terrane_completion_2 TerraneCompletion::Break;
                                            }
                                            owned.remember(handle.clone());
                                            println!(
                                                "{}{}", String::from("nested store "),
                                                terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                                                .items.length()))
                                            );
                                            break '__terrane_completion_2 TerraneCompletion::Return(
                                                terrane_int_support::Int::from(100_i128),
                                            );
                                        };
                                        if __terrane_error_2.kind == TerraneErrorKind::CoercionError
                                        {
                                            println!("{}", String::from("caught"));
                                            break '__terrane_pending_continue_2;
                                        }
                                        break '__terrane_completion_2 TerraneCompletion::Error(
                                            __terrane_error_2,
                                        );
                                    }
                                };
                                println!(
                                    "{}{}", String::from("inner finally "),
                                    terrane_scalar_support::scalar_text(&index)
                                );
                                match __terrane_completion_2 {
                                    TerraneCompletion::Return(value) => {
                                        break '__terrane_completion_1 TerraneCompletion::Return(
                                            value,
                                        );
                                    }
                                    TerraneCompletion::Error(error) => {
                                        break '__terrane_completion_1 TerraneCompletion::Error(
                                            error,
                                        );
                                    }
                                    TerraneCompletion::Break => {
                                        break '__terrane_completion_1 TerraneCompletion::Break;
                                    }
                                    _ => {
                                        __terrane_generated_defect(
                                            "unexpected inline try completion",
                                        )
                                    }
                                }
                            }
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
                    match __terrane_completion_1 {
                        TerraneCompletion::Return(value) => return value,
                        TerraneCompletion::Error(error) => __terrane_uncaught(error),
                        TerraneCompletion::Break => break '__terrane_break_1,
                        _ => {
                            __terrane_generated_defect(
                                "unexpected inline try completion",
                            )
                        }
                    }
                }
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
