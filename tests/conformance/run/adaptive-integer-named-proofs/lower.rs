// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: app/main.trn
// Namespace: app
static __TERRANE_F0_BASE: std::sync::LazyLock<terrane_int_support::Int> = std::sync::LazyLock::new(||
terrane_int_support::Int::from(-1_i128));
static __TERRANE_F0_TWO: std::sync::LazyLock<terrane_int_support::Int> = std::sync::LazyLock::new(||
terrane_int_support::Int::from(2_i128));
static __TERRANE_F0_ZERO: std::sync::LazyLock<terrane_int_support::Int> = std::sync::LazyLock::new(||
&*__TERRANE_F0_TWO - &*__TERRANE_F0_TWO);
static __TERRANE_F0_NEGATIVE: std::sync::LazyLock<terrane_int_support::Int> = std::sync::LazyLock::new(||
&*__TERRANE_F0_BASE - &terrane_int_support::Int::from(1_i128));
static __TERRANE_F0_FIXED: std::sync::LazyLock<i8> = std::sync::LazyLock::new(|| 2);
static __TERRANE_F0_LIMIT: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| 3.5);
fn divide_infix(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return value
        .euclidean_div(&*__TERRANE_F0_TWO)
        .expect("proved infallible integer arithmetic");
}
fn divide_import(value: terrane_int_support::Int) -> terrane_int_support::Int {
    let quotient: terrane_int_support::Int;
    quotient = value
        .clone()
        .euclidean_div(&(*__TERRANE_F1_DIVISOR).clone())
        .expect("proved infallible integer arithmetic");
    return quotient.clone();
}
fn divide_local(value: terrane_int_support::Int) -> terrane_int_support::Int {
    let count: terrane_int_support::Int;
    count = &*__TERRANE_F0_NEGATIVE - &terrane_int_support::Int::from(1_i128);
    return value
        .clone()
        .euclidean_div(&(&count + &terrane_int_support::Int::from(1_i128)))
        .expect("proved infallible integer arithmetic");
}
fn remainder_constant(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return value
        .clone()
        .modulo(&(&terrane_int_support::Int::from(1_i128) + &*__TERRANE_F0_TWO))
        .expect("proved infallible integer arithmetic");
}
fn shift_small(value: terrane_int_support::Int) -> terrane_int_support::Int {
    let count: terrane_int_support::Int;
    count = !(*__TERRANE_F0_NEGATIVE).clone();
    return value
        .clone()
        .shift_left(
            &(&count
                + &terrane_int_support::Int::from(*__TERRANE_F1_FIXED_COUNT as i128)),
        )
        .expect("proved infallible integer arithmetic");
}
fn shift_zero_count(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return value
        .shift_left(&*__TERRANE_F0_ZERO)
        .expect("proved infallible integer arithmetic");
}
fn shift_zero() -> terrane_int_support::Int {
    return (*__TERRANE_F0_ZERO)
        .shift_left(&terrane_int_support::adaptive(&*__TERRANE_F1_HUGE))
        .expect("proved infallible integer arithmetic");
}
fn shift_right_far(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return value
        .shift_right(&terrane_int_support::adaptive(&*__TERRANE_F1_HUGE))
        .expect("proved infallible integer arithmetic");
}
fn remainder_fixed(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return value
        .clone()
        .modulo(
            &terrane_int_support::Int::from(
                __terrane_raised(
                    terrane_int_support::fixed_addition(*__TERRANE_F0_FIXED, 3),
                    0 /* terrane-site: app/main.trn:41:21-41:30 */,
                ) as i128,
            ),
        )
        .expect("proved infallible integer arithmetic");
}
fn shift_fixed(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return value
        .clone()
        .shift_left(
            &terrane_int_support::Int::from(
                __terrane_raised(
                    terrane_int_support::fixed_addition(*__TERRANE_F1_FIXED_COUNT, 3),
                    1 /* terrane-site: app/main.trn:44:22-44:37 */,
                ) as i128,
            ),
        )
        .expect("proved infallible integer arithmetic");
}
fn scale(input: f64, factor: i8) -> f64 {
    return input * factor as f64;
}
fn apply(
    operation: std::sync::Arc<
        dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
    >,
    value: terrane_int_support::Int,
) -> terrane_int_support::Int {
    return operation(value.clone());
}
fn main() {
    let zero_shift: std::sync::Arc<dyn Fn() -> terrane_int_support::Int + Send + Sync>;
    let value: i64;
    let mut two: Option<terrane_int_support::Int> = None;
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&apply(std::sync::Arc::new(divide_infix),
        terrane_int_support::Int::from(9_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&apply(std::sync::Arc::new(divide_import),
        terrane_int_support::Int::from(9_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&apply(std::sync::Arc::new(divide_local),
        terrane_int_support::Int::from(9_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&apply(std::sync::Arc::new(remainder_constant),
        terrane_int_support::Int::from(- 10_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&apply(std::sync::Arc::new(shift_small),
        terrane_int_support::Int::from(9_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&apply(std::sync::Arc::new(shift_zero_count),
        terrane_int_support::Int::from(9_i128)))
    );
    zero_shift = std::sync::Arc::new(shift_zero);
    println!("{}", terrane_scalar_support::scalar_text(&zero_shift()));
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&apply(std::sync::Arc::new(shift_right_far),
        terrane_int_support::Int::from(- 9_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&apply(std::sync::Arc::new(remainder_fixed),
        terrane_int_support::Int::from(10_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&apply(std::sync::Arc::new(shift_fixed),
        terrane_int_support::Int::from(10_i128)))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&scale(* __TERRANE_F0_LIMIT, *
        __TERRANE_F1_FIXED_COUNT))
    );
    value = 9;
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_raised_completion!(terrane_int_support::Int::from(value
                as i128).euclidean_div(&* __TERRANE_F0_ZERO), 2 /* terrane-site: app/main.trn:67:16-67:28 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0
                    && __terrane_error_0.kind == TerraneErrorKind::DivisionByZero
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("named zero divisor"));
                }
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_raised_completion!((*
                __TERRANE_F0_ZERO).shift_left(&* __TERRANE_F0_NEGATIVE),
                3 /* terrane-site: app/main.trn:71:16-71:32 */))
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
                if !__terrane_handled_1
                    && __terrane_error_1.kind == TerraneErrorKind::NegativeShiftCount
                {
                    __terrane_handled_1 = true;
                    println!("{}", String::from("zero still rejects a negative shift"));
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
                terrane_scalar_support::scalar_text(&__terrane_raised_completion!(terrane_int_support::Int::from(value
                as i128).shift_left(&terrane_int_support::adaptive(&*
                __TERRANE_F1_HUGE)), 4 /* terrane-site: app/main.trn:75:16-75:29 */))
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
                if !__terrane_handled_2
                    && __terrane_error_2.kind == TerraneErrorKind::ResourceError
                {
                    __terrane_handled_2 = true;
                    println!(
                        "{}", String::from("nonzero still rejects an oversized shift")
                    );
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
    let __terrane_completion_3: TerraneCompletion<()> = (|| {
        let __terrane_try_3: TerraneCompletion<()> = (|| {
            let _ = two.insert(terrane_int_support::Int::from(value as i128));
            let _ = &two;
            let _ = two.insert(terrane_int_support::Int::from(0_i128));
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_raised_completion!(terrane_int_support::Int::from(value
                as i128).euclidean_div(&* two.as_ref()
                .expect("flow-proven available binding")), 5 /* terrane-site: app/main.trn:81:16-81:27 */))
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
                    && __terrane_error_3.kind == TerraneErrorKind::DivisionByZero
                {
                    __terrane_handled_3 = true;
                    println!(
                        "{}",
                        String::from("mutable shadow does not borrow the namespace proof")
                    );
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
}
// Source: values/constants.trn
// Namespace: values
static __TERRANE_F1_BASE: std::sync::LazyLock<terrane_int_support::Int> = std::sync::LazyLock::new(||
terrane_int_support::Int::from(2_i128));
static __TERRANE_F1_DIVISOR: std::sync::LazyLock<terrane_int_support::Int> = std::sync::LazyLock::new(||
&*__TERRANE_F1_BASE + &terrane_int_support::Int::from(1_i128));
static __TERRANE_F1_FIXED_COUNT: std::sync::LazyLock<i8> = std::sync::LazyLock::new(|| {
    2
});
static __TERRANE_F1_HUGE: std::sync::LazyLock<u128> = std::sync::LazyLock::new(|| {
    340282366920938463463374607431768211455
});
