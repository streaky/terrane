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
    pub fn remember_then_fail(
        &mut self,
        value: std::sync::Arc<TerraneSharedCell<TerraneType54>>,
    ) -> Result<(), TerraneError> {
        {
            let __terrane_collection_argument_0 = value.clone();
            self.items.append(__terrane_collection_argument_0);
        };
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,
                0 /* terrane-site: case.trn:14:9-14:29 */,
            ),
        );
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
fn closure_dead(flag: bool) {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let mut stash: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let view: &terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let spare: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let observe: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let moved: String;
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    println!("{}", terrane_scalar_support::scalar_text(&keep(bag.clone(), &mut stash)));
    view = &stash;
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_2 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: case.trn:30:17-30:18 */); __terrane_raised((* view)
        .get_or_error(__terrane_index), 2 /* terrane-site: case.trn:30:12-30:19 */) };
        { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        3 /* terrane-site: case.trn:30:20-30:21 */);
        __terrane_raised(__terrane_owner_2.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        4 /* terrane-site: case.trn:30:12-30:22 */) } })
    );
    spare = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    observe = {
        let view = view;
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return terrane_int_support::Int::from(view.length());
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&observe()));
    drop(observe);
    let view = &spare;
    if flag {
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
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(view
        .length()))
    );
}
fn closure_after_retarget(flag: bool) {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let mut stash: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let view: &terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let spare: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let observe: std::boxed::Box<dyn Fn() -> terrane_int_support::Int + '_>;
    let moved: String;
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    println!("{}", terrane_scalar_support::scalar_text(&keep(bag.clone(), &mut stash)));
    view = &stash;
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_3 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        5 /* terrane-site: case.trn:55:17-55:18 */); __terrane_raised((* view)
        .get_or_error(__terrane_index), 6 /* terrane-site: case.trn:55:12-55:19 */) };
        { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        7 /* terrane-site: case.trn:55:20-55:21 */);
        __terrane_raised(__terrane_owner_3.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        8 /* terrane-site: case.trn:55:12-55:22 */) } })
    );
    spare = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    let view = &spare;
    observe = {
        let view = view;
        std::boxed::Box::new(move || -> terrane_int_support::Int {
            return terrane_int_support::Int::from(view.length());
        })
    };
    if flag {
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
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
    println!("{}", terrane_scalar_support::scalar_text(&observe()));
    drop(observe);
}
fn lender_replace(flag: bool) {
    let mut source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let mut stash: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let view: &terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    let spare: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    source = String::from("direct");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    stash = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    println!("{}", terrane_scalar_support::scalar_text(&keep(bag.clone(), &mut stash)));
    view = &stash;
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_4 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        9 /* terrane-site: case.trn:79:17-79:18 */); __terrane_raised((* view)
        .get_or_error(__terrane_index), 10 /* terrane-site: case.trn:79:12-79:19 */)
        }; { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        11 /* terrane-site: case.trn:79:20-79:21 */);
        __terrane_raised(__terrane_owner_4.lock()
        .expect("shared reference lock poisoned").get_or_error(__terrane_index),
        12 /* terrane-site: case.trn:79:12-79:22 */) } })
    );
    spare = terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
    let view = &spare;
    if flag {
        source = String::from("replaced");
        println!("{}", terrane_scalar_support::scalar_text(&source));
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
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(view
        .length()))
    );
}
fn sink_try(flag: bool) {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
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
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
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
        #[allow(unused_labels, unreachable_code)]
        '__terrane_after_0: {
            '__terrane_pending_continue_0: {
                '__terrane_pending_break_0: {
                    let __terrane_pending_value: () = '__terrane_pending_return_0: {
                        let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                            owned = {
                                let __terrane_empty = owned;
                                let mut owned = Holder::<
                                    terrane_collection_support::List<&String>,
                                >::terrane_construct();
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
                            println!("{}", terrane_scalar_support::scalar_text(&4));
                            break '__terrane_after_0;
                        };
                    };
                };
            };
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn interrupted_reset(count: terrane_int_support::Int) -> Result<(), TerraneError> {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    source = String::from("retained");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_1: {
        '__terrane_pending_continue_1: {
            '__terrane_pending_break_1: {
                let __terrane_pending_value: () = '__terrane_pending_return_1: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_1: {
                        '__terrane_normal_1: {
                            let __terrane_error_1: TerraneError = '__terrane_catch_1: {
                                {
                                    let __terrane_shared_argument_0 = handle.clone();
                                    owned.remember(__terrane_shared_argument_0)
                                };
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&match
                                    terrane_int_support::Int::from(1_i128).shift_left(&count) {
                                    Ok(value) => value, Err(error) => { break '__terrane_catch_1
                                    __terrane_fresh_error(error, 13 /* terrane-site: case.trn:122:17-122:27 */); } })
                                );
                                owned = Holder::<
                                    terrane_collection_support::List<&String>,
                                >::terrane_construct();
                                break '__terrane_normal_1;
                            };
                            if __terrane_error_1.kind
                                == TerraneErrorKind::NegativeShiftCount
                            {
                                println!(
                                    "{}{}", String::from("before reset "),
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                                    .items.length()))
                                );
                                break '__terrane_normal_1;
                            }
                            break '__terrane_pending_error_1 __terrane_error_1;
                        }
                        println!(
                            "{}{}", String::from("final "),
                            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                            .items.length()))
                        );
                        break '__terrane_after_1;
                    };
                    println!(
                        "{}{}", String::from("final "),
                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                        .items.length()))
                    );
                    return Err(__terrane_pending_error);
                };
            };
        };
    }
    Ok(())
}
fn interrupted_writer() {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    source = String::from("retained");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_2: {
        '__terrane_pending_continue_2: {
            '__terrane_pending_break_2: {
                let __terrane_pending_value: () = '__terrane_pending_return_2: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_2: {
                        '__terrane_normal_2: {
                            let __terrane_error_2: TerraneError = '__terrane_catch_2: {
                                {
                                    let __terrane_shared_argument_0 = handle.clone();
                                    match owned.remember_then_fail(__terrane_shared_argument_0)
                                    {
                                        Ok(value) => value,
                                        Err(error) => {
                                            break '__terrane_catch_2 __terrane_trace_error(
                                                error,
                                                14 /* terrane-site: case.trn:136:9-136:41 */,
                                            );
                                        }
                                    }
                                };
                                owned = Holder::<
                                    terrane_collection_support::List<&String>,
                                >::terrane_construct();
                                let _ = &owned;
                                break '__terrane_normal_2;
                            };
                            if __terrane_error_2.kind == TerraneErrorKind::CoercionError
                            {
                                println!(
                                    "{}{}", String::from("writer "),
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                                    .items.length()))
                                );
                                break '__terrane_normal_2;
                            }
                            break '__terrane_pending_error_2 __terrane_error_2;
                        }
                        break '__terrane_after_2;
                    };
                    __terrane_uncaught(__terrane_pending_error);
                };
            };
        };
    }
}
fn main() {
    closure_dead(true);
    closure_dead(false);
    closure_after_retarget(true);
    closure_after_retarget(false);
    lender_replace(true);
    lender_replace(false);
    sink_try(true);
    sink_try(false);
    __terrane_traced(
        interrupted_reset(terrane_int_support::Int::from(-1_i128)),
        15 /* terrane-site: case.trn:150:5-150:26 */,
    );
    __terrane_traced(
        interrupted_reset(terrane_int_support::Int::from(2_i128)),
        16 /* terrane-site: case.trn:151:5-151:25 */,
    );
    interrupted_writer();
}
