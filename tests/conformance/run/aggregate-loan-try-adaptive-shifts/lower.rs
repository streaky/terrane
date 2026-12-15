// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
static __TERRANE_F0_ADAPTIVE_COUNT: std::sync::LazyLock<terrane_int_support::Int> = std::sync::LazyLock::new(||
terrane_int_support::Int::from(2_i128));
static __TERRANE_F0_FIXED_COUNT: std::sync::LazyLock<i8> = std::sync::LazyLock::new(|| {
    1
});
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
fn trial(count: i8) {
    let mut source: Option<String> = None;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let mut result: terrane_int_support::Int;
    let mut moved: Option<String> = None;
    let _ = source.insert(String::from("before store"));
    loan = source.as_ref().expect("flow-proven available binding");
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    result = terrane_int_support::Int::from(9_i128);
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        '__terrane_pending_continue_0: {
            '__terrane_pending_break_0: {
                let __terrane_pending_value: () = '__terrane_pending_return_0: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                        '__terrane_normal_0: {
                            let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                                result = terrane_int_support::Int::from(3_i128)
                                    * (match terrane_int_support::Int::from(1_i128)
                                        .shift_left(&terrane_int_support::Int::from(count as i128))
                                    {
                                        Ok(value) => value,
                                        Err(error) => {
                                            break '__terrane_catch_0 __terrane_fresh_error(
                                                error,
                                                0 /* terrane-site: case.trn:23:24-23:34 */,
                                            );
                                        }
                                    } + terrane_int_support::Int::from(2_i128));
                                {
                                    let __terrane_shared_argument_0 = handle.clone();
                                    owned.remember(__terrane_shared_argument_0)
                                };
                                break '__terrane_normal_0;
                            };
                            if __terrane_error_0.kind
                                == TerraneErrorKind::NegativeShiftCount
                            {
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&result)
                                );
                                let _ = moved
                                    .insert(source.take().expect("flow-proven availability"));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                    .expect("flow-proven available binding"))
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
        "{}{}{}", terrane_scalar_support::scalar_text(&result), String::from(" "),
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned.items
        .length()))
    );
}
fn shift(value: terrane_int_support::Int, count: u8) -> terrane_int_support::Int {
    return value
        .shift_left(&terrane_int_support::Int::from(count as i128))
        .expect("proved infallible integer arithmetic");
}
fn apply(
    operation: std::sync::Arc<
        dyn Fn(terrane_int_support::Int, u8) -> terrane_int_support::Int + Send + Sync,
    >,
    value: terrane_int_support::Int,
    count: u8,
) -> terrane_int_support::Int {
    return operation(value.clone(), count);
}
fn observed_int(
    label: String,
    value: terrane_int_support::Int,
) -> terrane_int_support::Int {
    println!("{}", terrane_scalar_support::scalar_text(&label));
    return value.clone();
}
fn observed_count(label: String, value: i8) -> i8 {
    println!("{}", terrane_scalar_support::scalar_text(&label));
    return value;
}
fn reset_count(value: &mut terrane_int_support::Int) -> i8 {
    *value = terrane_int_support::Int::from(8_i128);
    return 1;
}
fn main() {
    let count: u8;
    let exact: terrane_int_support::Int;
    let previous: u8;
    let odd: i64;
    let far: u128;
    let tiny: i8;
    let step: i64;
    let signed: i16;
    let mut failure: Option<TerraneError> = None;
    let mut failure_2: Option<TerraneError> = None;
    let borrowed: &i16;
    let mut changing: terrane_int_support::Int;
    trial(-1);
    trial(2);
    count = 130;
    exact = apply(
        std::sync::Arc::new(shift),
        terrane_int_support::Int::from(1_i128),
        count,
    );
    println!("{}", terrane_scalar_support::scalar_text(&exact));
    previous = 129;
    println!(
        "{}", terrane_scalar_support::scalar_text(&(exact
        .shift_right(&terrane_int_support::Int::from(previous as i128))
        .expect("proved infallible integer arithmetic") +
        terrane_int_support::Int::from(1_i128)))
    );
    odd = -9;
    far = 340282366920938463463374607431768211455;
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(odd as
        i128).shift_right(&terrane_int_support::adaptive(&far))
        .expect("proved infallible integer arithmetic"))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(odd as
        i128).shift_right(&terrane_int_support::Int::from(previous as i128))
        .expect("proved infallible integer arithmetic"))
    );
    tiny = -9;
    step = 2;
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_int_support::fixed_shift_right(tiny,
        &step), 1 /* terrane-site: case.trn:64:12-64:24 */))
    );
    signed = 1;
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_int_support::fixed_shift_left(tiny,
        &signed), 2 /* terrane-site: case.trn:66:12-66:26 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(exact.clone()
        .shift_right(&terrane_int_support::Int::from(__terrane_raised(terrane_int_support::fixed_addition(__terrane_raised(terrane_int_support::fixed_shift_left(tiny,
        &signed), 3 /* terrane-site: case.trn:67:23-67:37 */), 19),
        4 /* terrane-site: case.trn:67:22-67:43 */) as i128)), 5 /* terrane-site: case.trn:67:12-67:44 */))
    );
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_raised_completion!(terrane_int_support::fixed_shift_right(tiny,
                &count), 6 /* terrane-site: case.trn:69:16-69:29 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_1 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_1) => {
                let mut __terrane_handled_1 = false;
                if !__terrane_handled_1 {
                    __terrane_handled_1 = true;
                    let _ = failure.insert(__terrane_error_1.clone());
                    {
                        let __terrane_print_value_0 = String::from(
                            "fixed count out of range ",
                        );
                        let __terrane_error_text_1 = failure
                            .as_ref()
                            .expect("flow-proven available binding")
                            .message();
                        println!(
                            "{}{}", __terrane_print_value_0, __terrane_error_text_1
                        );
                    };
                }
                if !__terrane_handled_1 {
                    return TerraneCompletion::Error(__terrane_error_1);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_1 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_2: TerraneCompletion<()> = (|| {
        let __terrane_try_2: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_raised_completion!(terrane_int_support::Int::from(odd
                as i128).shift_left(&terrane_int_support::adaptive(&far)),
                7 /* terrane-site: case.trn:73:16-73:26 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2 {
                    __terrane_handled_2 = true;
                    let _ = failure_2.insert(__terrane_error_2.clone());
                    {
                        let __terrane_print_value_2 = String::from(
                            "adaptive result too large ",
                        );
                        let __terrane_error_text_3 = failure_2
                            .as_ref()
                            .expect("flow-proven available binding")
                            .message();
                        println!(
                            "{}{}", __terrane_print_value_2, __terrane_error_text_3
                        );
                    };
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_2 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    borrowed = &signed;
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_int_support::Int::from(odd
        as i128).shift_right(&terrane_int_support::Int::from(borrowed.clone() as i128)),
        8 /* terrane-site: case.trn:77:12-77:27 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&(* __TERRANE_F0_ADAPTIVE_COUNT)
        .shift_left(&terrane_int_support::Int::from(* __TERRANE_F0_FIXED_COUNT as i128))
        .expect("proved infallible integer arithmetic"))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_int_support::fixed_shift_right_wrap(tiny,
        &* __TERRANE_F0_ADAPTIVE_COUNT), 9 /* terrane-site: case.trn:79:13-79:50 */))
    );
    changing = terrane_int_support::Int::from(3_i128);
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(changing.clone()
        .shift_left(&terrane_int_support::Int::from(reset_count(&mut changing) as i128)),
        10 /* terrane-site: case.trn:81:12-81:47 */))
    );
    println!("{}", terrane_scalar_support::scalar_text(&changing));
    let __terrane_completion_3: TerraneCompletion<()> = (|| {
        let __terrane_try_3: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_raised_completion!(terrane_int_support::Int::from(odd
                as i128)
                .shift_right(&terrane_int_support::Int::from(observed_count(String::from("negative adaptive count"),
                - 1) as i128)), 11 /* terrane-site: case.trn:84:16-84:70 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_3 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_3) => {
                let mut __terrane_handled_3 = false;
                if !__terrane_handled_3
                    && __terrane_error_3.kind == TerraneErrorKind::NegativeShiftCount
                {
                    __terrane_handled_3 = true;
                    println!("{}", String::from("adaptive right caught"));
                }
                if !__terrane_handled_3 {
                    return TerraneCompletion::Error(__terrane_error_3);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_3 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_4: TerraneCompletion<()> = (|| {
        let __terrane_try_4: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_raised_completion!(terrane_int_support::fixed_shift_left(tiny,
                &observed_int(String::from("negative fixed count"),
                terrane_int_support::Int::from(- 1_i128))), 12 /* terrane-site: case.trn:88:16-88:66 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_4 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_4) => {
                let mut __terrane_handled_4 = false;
                if !__terrane_handled_4
                    && __terrane_error_4.kind == TerraneErrorKind::NegativeShiftCount
                {
                    __terrane_handled_4 = true;
                    println!("{}", String::from("fixed left caught"));
                }
                if !__terrane_handled_4 {
                    return TerraneCompletion::Error(__terrane_error_4);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_4 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(observed_int(String::from("left"),
        terrane_int_support::Int::from(3_i128))
        .shift_left(&terrane_int_support::Int::from(observed_count(String::from("right"),
        2) as i128)), 13 /* terrane-site: case.trn:91:12-91:69 */))
    );
    let __terrane_completion_5: TerraneCompletion<()> = (|| {
        let __terrane_try_5: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&(__terrane_raised_completion!(observed_int(String::from("first"),
                terrane_int_support::Int::from(3_i128))
                .shift_left(&terrane_int_support::Int::from(observed_count(String::from("second"),
                - 1) as i128)), 14 /* terrane-site: case.trn:93:17-93:77 */) +
                observed_int(String::from("too late"),
                terrane_int_support::Int::from(1_i128))))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_5 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_5) => {
                let mut __terrane_handled_5 = false;
                if !__terrane_handled_5
                    && __terrane_error_5.kind == TerraneErrorKind::NegativeShiftCount
                {
                    __terrane_handled_5 = true;
                    println!("{}", String::from("nested shift caught"));
                }
                if !__terrane_handled_5 {
                    return TerraneCompletion::Error(__terrane_error_5);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_5 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
