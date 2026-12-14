// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn callback() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(7_i128);
}
fn main() {
    let defaulted: witness::Builder<()>;
    let attached: witness::Builder<()>;
    let concrete: DefaultOnly<Infallible>;
    let mut selected: witness::Builder<bool>;
    let explicit: witness::Builder<bool>;
    let flagged: witness::Builder<bool>;
    let other: witness::Builder<bool>;
    let make: std::sync::Arc<dyn Fn() -> Builder<bool> + Send + Sync>;
    let make_default: std::sync::Arc<dyn Fn() -> witness::Builder<bool> + Send + Sync>;
    let make_string: std::sync::Arc<dyn Fn() -> witness::Builder<bool> + Send + Sync>;
    defaulted = __terrane_raised(
        terrane_static_trn_4275696c646572_new::<()>(),
        0 /* terrane-site: src/main.trn:10:25-10:38 */,
    );
    attached = {
        let __terrane_native_input_0 = defaulted;
        let __terrane_conversion_input_0 = {
            let __terrane_conversion_input_0 = TerraneConsumingCallable::new(move |
                (): ()|
            callback());
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    witness::make_lane::<
                                        _,
                                        (),
                                    >({
                                        let callback = __terrane_conversion_input_0;
                                        move || {
                                            {
                                                let callback_value = callback.call(());
                                                (|| Ok::<
                                                    _,
                                                    crate::TerraneForeignError,
                                                >(
                                                    terrane_int_support::coerce::<i64>(&callback_value)
                                                        .map_err(|error| crate::TerraneForeignError(
                                                            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                                                        ))?,
                                                ))()
                                                    .unwrap_or_else(|error| std::panic::resume_unwind(
                                                        std::boxed::Box::new(error.render()),
                                                    ))
                                            }
                                        }
                                    }),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-native-cached-result-witness",
                                        "witness::make_lane",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                1 /* terrane-site: src/main.trn:11:35-11:54 */,
            )
        };
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                __terrane_native_input_0
                                    .attach(__terrane_conversion_input_0),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-native-cached-result-witness",
                                    "witness::Builder::attach",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            2 /* terrane-site: src/main.trn:11:16-11:55 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&attached).value()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-native-cached-result-witness", "witness::Builder::value")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value)))
        } } (), 3 /* terrane-site: src/main.trn:12:13-12:28 */))
    );
    concrete = __terrane_raised(
        terrane_static_trn_44656661756c744f6e6c79_new(),
        4 /* terrane-site: src/main.trn:13:28-13:45 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&concrete).value()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-native-cached-result-witness", "witness::DefaultOnly::value")) }; Ok:: <
        _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (), 5 /* terrane-site: src/main.trn:14:13-14:28 */))
    );
    selected = __terrane_raised(
        bool_builder(),
        6 /* terrane-site: src/main.trn:15:32-15:45 */,
    );
    selected = {
        let __terrane_native_input_0 = selected;
        let __terrane_conversion_input_0 = {
            let __terrane_conversion_input_0 = TerraneConsumingCallable::new(move |
                (): ()|
            callback());
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    witness::make_lane::<
                                        _,
                                        bool,
                                    >({
                                        let callback = __terrane_conversion_input_0;
                                        move || {
                                            {
                                                let callback_value = callback.call(());
                                                (|| Ok::<
                                                    _,
                                                    crate::TerraneForeignError,
                                                >(
                                                    terrane_int_support::coerce::<i64>(&callback_value)
                                                        .map_err(|error| crate::TerraneForeignError(
                                                            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                                                        ))?,
                                                ))()
                                                    .unwrap_or_else(|error| std::panic::resume_unwind(
                                                        std::boxed::Box::new(error.render()),
                                                    ))
                                            }
                                        }
                                    }),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-native-cached-result-witness",
                                        "witness::make_lane",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                7 /* terrane-site: src/main.trn:16:34-16:53 */,
            )
        };
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                __terrane_native_input_0
                                    .attach(__terrane_conversion_input_0),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-native-cached-result-witness",
                                    "witness::Builder::attach",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            8 /* terrane-site: src/main.trn:16:16-16:54 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&selected).value()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-native-cached-result-witness", "witness::Builder::value")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value)))
        } } (), 9 /* terrane-site: src/main.trn:17:13-17:28 */))
    );
    explicit = __terrane_raised(
        terrane_static_trn_4275696c646572_new::<bool>(),
        10 /* terrane-site: src/main.trn:18:16-18:39 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        explicit; __terrane_raised(flag_value(__terrane_conversion_input_0),
        11 /* terrane-site: src/main.trn:19:13-19:33 */) })
    );
    flagged = __terrane_raised(
        terrane_static_trn_4275696c646572_flagged::<()>(),
        12 /* terrane-site: src/main.trn:20:15-20:32 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        flagged; __terrane_raised(flag_value(__terrane_conversion_input_0),
        13 /* terrane-site: src/main.trn:21:13-21:32 */) })
    );
    other = __terrane_raised(
        terrane_static_trn_4275696c646572_flagged::<bool>(),
        14 /* terrane-site: src/main.trn:22:13-22:40 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        other; __terrane_raised(flag_value(__terrane_conversion_input_0),
        15 /* terrane-site: src/main.trn:23:13-23:30 */) })
    );
    make = std::sync::Arc::new(move || __terrane_raised(
        terrane_static_trn_4275696c646572_new::<bool>(),
        16 /* terrane-site: src/main.trn:24:12-24:34 */,
    ));
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        make(); __terrane_raised(flag_value(__terrane_conversion_input_0),
        17 /* terrane-site: src/main.trn:25:13-25:32 */) })
    );
    make_default = std::sync::Arc::new(move || __terrane_raised(
        terrane_static_trn_4275696c646572_flagged::<()>(),
        18 /* terrane-site: src/main.trn:26:20-26:36 */,
    ));
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        make_default(); __terrane_raised(flag_value(__terrane_conversion_input_0),
        19 /* terrane-site: src/main.trn:27:13-27:40 */) })
    );
    make_string = std::sync::Arc::new(move || __terrane_raised(
        terrane_static_trn_4275696c646572_flagged::<String>(),
        20 /* terrane-site: src/main.trn:28:19-28:47 */,
    ));
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        make_string(); __terrane_raised(flag_value(__terrane_conversion_input_0),
        21 /* terrane-site: src/main.trn:29:13-29:39 */) })
    );
}
