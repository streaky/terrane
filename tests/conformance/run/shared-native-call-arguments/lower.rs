// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn reserve_argument(
    source: std::sync::Arc<TerraneSharedCell<http::HeaderMap<http::HeaderValue>>>,
    offset: terrane_int_support::Int,
) -> terrane_int_support::Int {
    let count: terrane_int_support::Int;
    count = {
        let __terrane_owner_1 = source.clone();
        let __terrane_call_result = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                __terrane_owner_1
                                    .lock()
                                    .expect("shared reference lock poisoned")
                                    .len(),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "http",
                                    "http::HeaderMap::len",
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
            0 /* terrane-site: src/main.trn:6:13-6:24 */,
        );
        __terrane_call_result
    };
    println!(
        "{}{}", String::from("reserve argument read: "),
        terrane_scalar_support::scalar_text(&count)
    );
    return &count + &offset;
}
fn inspect(
    value: std::sync::Arc<TerraneSharedCell<http::HeaderMap<http::HeaderValue>>>,
) {
    {
        let __terrane_owner_3 = value.clone();
        let __terrane_conversion_input_0 = {
            let __terrane_owner_5 = value.clone();
            let __terrane_call_result = __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    __terrane_owner_5
                                        .lock()
                                        .expect("shared reference lock poisoned")
                                        .len(),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "http",
                                        "http::HeaderMap::len",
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
                1 /* terrane-site: src/main.trn:11:21-11:31 */,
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
            1 /* terrane-site: src/main.trn:11:21-11:31 */,
        );
        let __terrane_native_input_0 = &mut __terrane_owner_3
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
                                    "http",
                                    "http::HeaderMap::reserve",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            2 /* terrane-site: src/main.trn:11:5-11:32 */,
        );
        __terrane_call_result
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_7 = value
        .clone(); let __terrane_call_result = __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(__terrane_owner_7.lock()
        .expect("shared reference lock poisoned").len()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload, "http",
        "http::HeaderMap::len")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from_u128(value as u128)) } } (),
        3 /* terrane-site: src/main.trn:12:13-12:23 */); __terrane_call_result })
    );
}
fn main() {
    let headers: std::sync::Arc<TerraneSharedCell<http::HeaderMap<http::HeaderValue>>>;
    let held: std::sync::Arc<TerraneSharedCell<http::HeaderMap<http::HeaderValue>>>;
    let alias: std::sync::Arc<TerraneSharedCell<http::HeaderMap<http::HeaderValue>>>;
    let capacity_before: terrane_int_support::Int;
    let observer: std::sync::Weak<TerraneSharedCell<http::HeaderMap<http::HeaderValue>>>;
    headers = std::sync::Arc::new(
        TerraneSharedCell::new({
            let mut headers = ::http::HeaderMap::new();
            headers.insert("x-value", ::http::HeaderValue::from_static("one"));
            headers
        }),
    );
    held = headers.clone();
    {
        let __terrane_owner_9 = held.clone();
        let __terrane_conversion_input_0 = {
            let __terrane_owner_11 = held.clone();
            let __terrane_call_result = __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    __terrane_owner_11
                                        .lock()
                                        .expect("shared reference lock poisoned")
                                        .len(),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "http",
                                        "http::HeaderMap::len",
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
                4 /* terrane-site: src/main.trn:20:20-20:29 */,
            );
            __terrane_call_result
        } + terrane_int_support::Int::from(1_i128);
        let __terrane_checked_native_input_0 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                Ok(
                    terrane_int_support::coerce::<usize>(&__terrane_conversion_input_0)
                        .map_err(|error| crate::TerraneForeignError(
                            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                        ))?,
                )
            }(),
            5 /* terrane-site: src/main.trn:20:19-20:34 */,
        );
        let __terrane_native_input_0 = &mut __terrane_owner_9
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
                                    "http",
                                    "http::HeaderMap::reserve",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            6 /* terrane-site: src/main.trn:20:5-20:34 */,
        );
        __terrane_call_result
    };
    alias = held.clone();
    capacity_before = {
        let __terrane_owner_13 = held.clone();
        let __terrane_call_result = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                __terrane_owner_13
                                    .lock()
                                    .expect("shared reference lock poisoned")
                                    .capacity(),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "http",
                                    "http::HeaderMap::capacity",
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
            7 /* terrane-site: src/main.trn:22:23-22:37 */,
        );
        __terrane_call_result
    };
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            {
                let __terrane_owner_15 = alias.clone();
                let __terrane_conversion_input_0 = reserve_argument(
                    held.clone(),
                    terrane_int_support::Int::from(-2_i128),
                );
                let __terrane_checked_native_input_0 = __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > {
                    Ok(terrane_int_support::coerce:: < usize >
                    (&__terrane_conversion_input_0).map_err(| error | crate
                    ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
                    ::TERRANE_NO_SITE))) ?) } (), 8 /* terrane-site: src/main.trn:24:25-24:51 */
                );
                let __terrane_call_result = __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > { { let _ = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok({ let _ = __terrane_owner_15
                    .lock().expect("shared reference lock poisoned")
                    .reserve(__terrane_checked_native_input_0); }) })) { Ok(result) =>
                    result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload, "http",
                    "http::HeaderMap::reserve")) }; Ok:: < _, crate ::TerraneForeignError
                    > (()) } } (), 9 /* terrane-site: src/main.trn:24:9-24:52 */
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
        "{}{}", String::from("negative reserve left capacity unchanged: "),
        terrane_scalar_support::scalar_text(&({ let __terrane_owner_17 = held.clone();
        let __terrane_call_result = __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(__terrane_owner_17.lock()
        .expect("shared reference lock poisoned").capacity()) })) { Ok(result) => result
        ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload, "http",
        "http::HeaderMap::capacity")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from_u128(value as u128)) } } (),
        10 /* terrane-site: src/main.trn:27:59-27:73 */); __terrane_call_result } ==
        capacity_before))
    );
    {
        let __terrane_owner_19 = alias.clone();
        let __terrane_conversion_input_0 = reserve_argument(
            held.clone(),
            capacity_before.clone(),
        );
        let __terrane_checked_native_input_0 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                Ok(
                    terrane_int_support::coerce::<usize>(&__terrane_conversion_input_0)
                        .map_err(|error| crate::TerraneForeignError(
                            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                        ))?,
                )
            }(),
            11 /* terrane-site: src/main.trn:28:21-28:60 */,
        );
        let __terrane_call_result = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = __terrane_owner_19
                                    .lock()
                                    .expect("shared reference lock poisoned")
                                    .reserve(__terrane_checked_native_input_0);
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "http",
                                    "http::HeaderMap::reserve",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            12 /* terrane-site: src/main.trn:28:5-28:61 */,
        );
        __terrane_call_result
    };
    println!(
        "{}{}", String::from("positive reserve grew capacity: "),
        terrane_scalar_support::scalar_text(&({ let __terrane_owner_21 = held.clone();
        let __terrane_call_result = __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(__terrane_owner_21.lock()
        .expect("shared reference lock poisoned").capacity()) })) { Ok(result) => result
        ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload, "http",
        "http::HeaderMap::capacity")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from_u128(value as u128)) } } (),
        13 /* terrane-site: src/main.trn:29:49-29:63 */); __terrane_call_result } >
        capacity_before))
    );
    {
        let __terrane_owner_23 = alias.clone();
        let __terrane_conversion_input_0 = {
            let __terrane_owner_25 = held.clone();
            let __terrane_call_result = __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    __terrane_owner_25
                                        .lock()
                                        .expect("shared reference lock poisoned")
                                        .len(),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "http",
                                        "http::HeaderMap::len",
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
                14 /* terrane-site: src/main.trn:30:21-30:30 */,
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
            14 /* terrane-site: src/main.trn:30:21-30:30 */,
        );
        let __terrane_native_input_0 = &mut __terrane_owner_23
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
                                    "http",
                                    "http::HeaderMap::reserve",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            15 /* terrane-site: src/main.trn:30:5-30:31 */,
        );
        __terrane_call_result
    };
    observer = std::sync::Arc::downgrade(&headers.clone());
    {
        let __terrane_owner_27 = observer.upgrade().expect("reference expired");
        let __terrane_conversion_input_0 = {
            let __terrane_owner_29 = alias.clone();
            let __terrane_call_result = __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    __terrane_owner_29
                                        .lock()
                                        .expect("shared reference lock poisoned")
                                        .len(),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "http",
                                        "http::HeaderMap::len",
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
                16 /* terrane-site: src/main.trn:32:24-32:34 */,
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
            16 /* terrane-site: src/main.trn:32:24-32:34 */,
        );
        let __terrane_native_input_0 = &mut __terrane_owner_27
            .lock()
            .expect("reference lock poisoned");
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
                                    "http",
                                    "http::HeaderMap::reserve",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            17 /* terrane-site: src/main.trn:32:5-32:35 */,
        );
        __terrane_call_result
    };
    inspect(held.clone());
    {
        let __terrane_owner_31 = observer.upgrade().expect("reference expired");
        let __terrane_call_result = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = __terrane_owner_31
                                    .lock()
                                    .expect("reference lock poisoned")
                                    .clear();
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "http",
                                    "http::HeaderMap::clear",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            18 /* terrane-site: src/main.trn:34:5-34:20 */,
        );
        __terrane_call_result
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_33 = held
        .clone(); let __terrane_call_result = __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(__terrane_owner_33.lock()
        .expect("shared reference lock poisoned").len()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload, "http",
        "http::HeaderMap::len")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from_u128(value as u128)) } } (),
        19 /* terrane-site: src/main.trn:35:13-35:22 */); __terrane_call_result })
    );
}
