// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn traced(value: terrane_int_support::Int) -> terrane_int_support::Int {
    println!(
        "{}{}", String::from("argument: "), terrane_scalar_support::scalar_text(&value)
    );
    return value.clone();
}
fn main() {
    let counter: std::sync::Arc<TerraneSharedCell<ReserveCounter>>;
    let held: std::sync::Arc<TerraneSharedCell<ReserveCounter>>;
    let alias: std::sync::Arc<TerraneSharedCell<ReserveCounter>>;
    counter = std::sync::Arc::new(
        TerraneSharedCell::new(
            ::terrane_reserve_counter_witness::ReserveCounter::default(),
        ),
    );
    held = counter.clone();
    alias = held.clone();
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            {
                let __terrane_owner_0 = alias.clone();
                let __terrane_arg_0 = __terrane_raised_completion!(
                    terrane_int_support::coerce:: < usize > (&({ let __terrane_owner_1 =
                    held.clone(); terrane_int_support::Int::from_u128(match
                    &__terrane_owner_1.lock().expect("shared reference lock poisoned") {
                    __terrane_receiver =>
                    __terrane_raised_completion!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                    __terrane_receiver.invocations())).map_err(| payload | crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-reserve-counter-witness",
                    "terrane_reserve_counter_witness::ReserveCounter::invocations")),
                    0 /* terrane-site: src/main.trn:15:25-15:42 */) } as u128) } -
                    terrane_int_support::Int::from(1_i128))), 1 /* terrane-site: src/main.trn:15:24-15:47 */
                );
                match &mut __terrane_owner_0
                    .lock()
                    .expect("shared reference lock poisoned")
                {
                    __terrane_receiver => {
                        __terrane_raised_completion!(
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                            __terrane_receiver.reserve(__terrane_arg_0,))).map_err(|
                            payload | crate ::__terrane_dependency_panic(payload,
                            "terrane-reserve-counter-witness",
                            "terrane_reserve_counter_witness::ReserveCounter::reserve")),
                            2 /* terrane-site: src/main.trn:15:9-15:47 */
                        )
                    }
                }
            };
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
                    && __terrane_error_0.kind
                        == TerraneErrorKind::IntegerConversionOverflow
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("negative reserve rejected"));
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
    println!(
        "{}{}", String::from("after rejected reserve: "),
        terrane_scalar_support::scalar_text(&{ let __terrane_owner_2 = held.clone();
        terrane_int_support::Int::from_u128(match &__terrane_owner_2.lock()
        .expect("shared reference lock poisoned") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.invocations())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-reserve-counter-witness",
        "terrane_reserve_counter_witness::ReserveCounter::invocations")),
        3 /* terrane-site: src/main.trn:18:41-18:58 */) } as u128) })
    );
    {
        let __terrane_owner_3 = alias.clone();
        let __terrane_arg_0 = __terrane_raised(
            terrane_int_support::coerce::<
                usize,
            >(
                &{
                    let __terrane_owner_4 = held.clone();
                    terrane_int_support::Int::from_u128(
                        match &__terrane_owner_4
                            .lock()
                            .expect("shared reference lock poisoned")
                        {
                            __terrane_receiver => {
                                __terrane_raised(
                                    std::panic::catch_unwind(
                                            std::panic::AssertUnwindSafe(|| {
                                                __terrane_receiver.invocations()
                                            }),
                                        )
                                        .map_err(|payload| crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-reserve-counter-witness",
                                            "terrane_reserve_counter_witness::ReserveCounter::invocations",
                                        )),
                                    4 /* terrane-site: src/main.trn:19:21-19:38 */,
                                )
                            }
                        } as u128,
                    )
                },
            ),
            4 /* terrane-site: src/main.trn:19:21-19:38 */,
        );
        match &mut __terrane_owner_3.lock().expect("shared reference lock poisoned") {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| {
                                __terrane_receiver.reserve(__terrane_arg_0)
                            }),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-reserve-counter-witness",
                            "terrane_reserve_counter_witness::ReserveCounter::reserve",
                        )),
                    5 /* terrane-site: src/main.trn:19:5-19:39 */,
                )
            }
        }
    };
    println!(
        "{}{}", String::from("after reserving zero: "),
        terrane_scalar_support::scalar_text(&{ let __terrane_owner_5 = held.clone();
        terrane_int_support::Int::from_u128(match &__terrane_owner_5.lock()
        .expect("shared reference lock poisoned") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.invocations())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-reserve-counter-witness",
        "terrane_reserve_counter_witness::ReserveCounter::invocations")),
        6 /* terrane-site: src/main.trn:20:39-20:56 */) } as u128) })
    );
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            {
                let __terrane_owner_6 = alias.clone();
                let __terrane_arg_1 = __terrane_raised_completion!(
                    terrane_int_support::coerce:: < u16 >
                    (&traced(terrane_int_support::Int::from(- 1_i128))),
                    7 /* terrane-site: src/main.trn:22:29-22:41 */
                );
                let __terrane_arg_0 = __terrane_raised_completion!(
                    terrane_int_support::coerce:: < u8 >
                    (&traced(terrane_int_support::Int::from(9_i128))),
                    8 /* terrane-site: src/main.trn:22:50-22:61 */
                );
                let __terrane_arg_2 = true;
                match &mut __terrane_owner_6
                    .lock()
                    .expect("shared reference lock poisoned")
                {
                    __terrane_receiver => {
                        __terrane_raised_completion!(
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                            __terrane_receiver.record(__terrane_arg_0, __terrane_arg_1,
                            __terrane_arg_2,))).map_err(| payload | crate
                            ::__terrane_dependency_panic(payload,
                            "terrane-reserve-counter-witness",
                            "terrane_reserve_counter_witness::ReserveCounter::record")),
                            9 /* terrane-site: src/main.trn:22:9-22:77 */
                        )
                    }
                }
            };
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
                    && __terrane_error_1.kind
                        == TerraneErrorKind::IntegerConversionOverflow
                {
                    __terrane_handled_1 = true;
                    println!(
                        "{}{}", String::from("after rejected first operand: "),
                        terrane_scalar_support::scalar_text(&{ let __terrane_owner_7 =
                        held.clone(); terrane_int_support::Int::from_u128(match
                        &__terrane_owner_7.lock()
                        .expect("shared reference lock poisoned") { __terrane_receiver =>
                        __terrane_raised_completion!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                        __terrane_receiver.invocations())).map_err(| payload | crate
                        ::__terrane_dependency_panic(payload,
                        "terrane-reserve-counter-witness",
                        "terrane_reserve_counter_witness::ReserveCounter::invocations")),
                        10 /* terrane-site: src/main.trn:24:51-24:68 */) } as u128) })
                    );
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
    {
        let __terrane_owner_8 = alias.clone();
        let __terrane_arg_1 = __terrane_raised(
            terrane_int_support::coerce::<
                u16,
            >(&traced(terrane_int_support::Int::from(4_i128))),
            11 /* terrane-site: src/main.trn:25:25-25:36 */,
        );
        let __terrane_arg_0 = __terrane_raised(
            terrane_int_support::coerce::<
                u8,
            >(&traced(terrane_int_support::Int::from(3_i128))),
            12 /* terrane-site: src/main.trn:25:45-25:56 */,
        );
        let __terrane_arg_2 = true;
        match &mut __terrane_owner_8.lock().expect("shared reference lock poisoned") {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| {
                                __terrane_receiver
                                    .record(__terrane_arg_0, __terrane_arg_1, __terrane_arg_2)
                            }),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-reserve-counter-witness",
                            "terrane_reserve_counter_witness::ReserveCounter::record",
                        )),
                    13 /* terrane-site: src/main.trn:25:5-25:72 */,
                )
            }
        }
    };
    println!(
        "{}{}", String::from("reordered result: "),
        terrane_scalar_support::scalar_text(&{ let __terrane_owner_9 = held.clone();
        terrane_int_support::Int::from_u128(match &__terrane_owner_9.lock()
        .expect("shared reference lock poisoned") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.invocations())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-reserve-counter-witness",
        "terrane_reserve_counter_witness::ReserveCounter::invocations")),
        14 /* terrane-site: src/main.trn:26:35-26:52 */) } as u128) })
    );
}
