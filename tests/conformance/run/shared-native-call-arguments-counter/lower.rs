// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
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
                let __terrane_owner_1 = alias.clone();
                let __terrane_conversion_input_0 = {
                    let __terrane_owner_3 = held.clone();
                    let __terrane_call_result = __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { { let value =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
                        -> Result < _, crate ::TerraneForeignError > {
                        Ok(__terrane_owner_3.lock()
                        .expect("shared reference lock poisoned").invocations()) })) {
                        Ok(result) => result ?, Err(payload) => return Err(crate
                        ::__terrane_dependency_panic(payload,
                        "terrane-reserve-counter-witness",
                        "terrane_reserve_counter_witness::ReserveCounter::invocations"))
                        }; Ok:: < _, crate ::TerraneForeignError >
                        (terrane_int_support::Int::from_u128(value as u128)) } } (),
                        0 /* terrane-site: src/main.trn:11:25-11:42 */
                    );
                    __terrane_call_result
                } - terrane_int_support::Int::from(1_i128);
                let __terrane_checked_native_input_0 = __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > {
                    Ok(terrane_int_support::coerce:: < usize >
                    (&__terrane_conversion_input_0).map_err(| error | crate
                    ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
                    ::TERRANE_NO_SITE))) ?) } (), 1 /* terrane-site: src/main.trn:11:24-11:47 */
                );
                let __terrane_native_input_0 = &mut __terrane_owner_1
                    .lock()
                    .expect("shared reference lock poisoned");
                let __terrane_call_result = __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > { { let _ = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok({ let _ =
                    __terrane_native_input_0.reserve(__terrane_checked_native_input_0);
                    }) })) { Ok(result) => result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-reserve-counter-witness",
                    "terrane_reserve_counter_witness::ReserveCounter::reserve")) }; Ok::
                    < _, crate ::TerraneForeignError > (()) } } (), 2 /* terrane-site: src/main.trn:11:9-11:47 */
                );
                __terrane_call_result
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
        terrane_scalar_support::scalar_text(&{ let __terrane_owner_5 = held.clone(); let
        __terrane_call_result = __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(__terrane_owner_5.lock()
        .expect("shared reference lock poisoned").invocations()) })) { Ok(result) =>
        result ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-reserve-counter-witness",
        "terrane_reserve_counter_witness::ReserveCounter::invocations")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 3 /* terrane-site: src/main.trn:14:41-14:58 */);
        __terrane_call_result })
    );
    {
        let __terrane_owner_7 = alias.clone();
        let __terrane_conversion_input_0 = {
            let __terrane_owner_9 = held.clone();
            let __terrane_call_result = __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    __terrane_owner_9
                                        .lock()
                                        .expect("shared reference lock poisoned")
                                        .invocations(),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-reserve-counter-witness",
                                        "terrane_reserve_counter_witness::ReserveCounter::invocations",
                                    ),
                                );
                            }
                        };
                        Ok::<
                            _,
                            crate::TerraneForeignError,
                        >(terrane_int_support::Int::from_u128(value as u128))
                    }
                }(),
                4 /* terrane-site: src/main.trn:15:21-15:38 */,
            );
            __terrane_call_result
        };
        let __terrane_checked_native_input_0 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                Ok(
                    terrane_int_support::coerce::<usize>(&__terrane_conversion_input_0)
                        .map_err(|error| crate::TerraneForeignError(
                            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                        ))?,
                )
            }(),
            4 /* terrane-site: src/main.trn:15:21-15:38 */,
        );
        let __terrane_native_input_0 = &mut __terrane_owner_7
            .lock()
            .expect("shared reference lock poisoned");
        let __terrane_call_result = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = __terrane_native_input_0
                                    .reserve(__terrane_checked_native_input_0);
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-reserve-counter-witness",
                                    "terrane_reserve_counter_witness::ReserveCounter::reserve",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            5 /* terrane-site: src/main.trn:15:5-15:39 */,
        );
        __terrane_call_result
    };
    println!(
        "{}{}", String::from("after reserving zero: "),
        terrane_scalar_support::scalar_text(&{ let __terrane_owner_11 = held.clone(); let
        __terrane_call_result = __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(__terrane_owner_11.lock()
        .expect("shared reference lock poisoned").invocations()) })) { Ok(result) =>
        result ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-reserve-counter-witness",
        "terrane_reserve_counter_witness::ReserveCounter::invocations")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 6 /* terrane-site: src/main.trn:16:39-16:56 */);
        __terrane_call_result })
    );
}
