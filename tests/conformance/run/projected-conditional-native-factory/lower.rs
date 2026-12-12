// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn construct_without_await() -> Result<u32, TerraneError> {
    let endpoint: Listener;
    let maker: LocalMaker;
    let ticket: terrane_conditional_factory_witness::Ticket<
        terrane_conditional_factory_witness::Listener,
        terrane_conditional_factory_witness::LocalMaker,
        <terrane_conditional_factory_witness::LocalMaker as terrane_conditional_factory_witness::Make<
            &'static terrane_conditional_factory_witness::Listener,
        >>::Service,
    >;
    endpoint = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(20_i128);
        __terrane_raised_err(
            listener(__terrane_conversion_input_0),
            0 /* terrane-site: src/main.trn:7:16-7:28 */,
        )?
    };
    maker = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(3_i128);
        __terrane_raised_err(
            local_maker(__terrane_conversion_input_0),
            1 /* terrane-site: src/main.trn:8:13-8:27 */,
        )?
    };
    ticket = {
        let __terrane_conversion_input_0 = endpoint;
        let __terrane_conversion_input_1 = maker;
        __terrane_raised_err(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                terrane_conditional_factory_witness::prepare(
                                    __terrane_conversion_input_0,
                                    __terrane_conversion_input_1,
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-conditional-factory-witness",
                                    "terrane_conditional_factory_witness::prepare",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            2 /* terrane-site: src/main.trn:9:14-9:48 */,
        )?
    };
    return Ok(
        __terrane_raised_err(
            terrane_int_support::coerce::<
                u32,
            >(
                &__terrane_raised_err(
                    || -> Result<_, crate::TerraneForeignError> {
                        {
                            let value = match std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| -> Result<
                                    _,
                                    crate::TerraneForeignError,
                                > { Ok((&ticket).number()) }),
                            ) {
                                Ok(result) => result?,
                                Err(payload) => {
                                    return Err(
                                        crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-conditional-factory-witness",
                                            "terrane_conditional_factory_witness::Ticket::number",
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
                    3 /* terrane-site: src/main.trn:10:12-10:26 */,
                )?,
            ),
            3 /* terrane-site: src/main.trn:10:12-10:26 */,
        )?,
    );
}
fn main() {
    __terrane_run(async move {
        let direct_endpoint: Listener;
        let direct_maker: SendMaker;
        let direct: u32;
        let stored_endpoint: Listener;
        let stored_maker: SendMaker;
        let ticket: terrane_conditional_factory_witness::Ticket<
            terrane_conditional_factory_witness::Listener,
            terrane_conditional_factory_witness::SendMaker,
            <terrane_conditional_factory_witness::SendMaker as terrane_conditional_factory_witness::Make<
                &'static terrane_conditional_factory_witness::Listener,
            >>::Service,
        >;
        let stored: u32;
        let panic_endpoint: Listener;
        let panic_maker: SendMaker;
        let mut failure: Option<TerraneError> = None;
        let mut message: Option<String> = None;
        let error_endpoint: Listener;
        let error_maker: SendMaker;
        let error_ticket: terrane_conditional_factory_witness::Ticket<
            terrane_conditional_factory_witness::Listener,
            terrane_conditional_factory_witness::SendMaker,
            <terrane_conditional_factory_witness::SendMaker as terrane_conditional_factory_witness::Make<
                &'static terrane_conditional_factory_witness::Listener,
            >>::Service,
        >;
        let mut failure_2: Option<TerraneError> = None;
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_traced(construct_without_await(),
            4 /* terrane-site: src/main.trn:13:13-13:37 */))
        );
        direct_endpoint = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(30_i128);
            __terrane_raised(
                listener(__terrane_conversion_input_0),
                5 /* terrane-site: src/main.trn:15:23-15:35 */,
            )
        };
        direct_maker = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(7_i128);
            __terrane_raised(
                send_maker(__terrane_conversion_input_0),
                6 /* terrane-site: src/main.trn:16:20-16:33 */,
            )
        };
        direct = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &{
                    let __terrane_await_owner = {
                        let __terrane_conversion_input_0 = direct_endpoint;
                        let __terrane_conversion_input_1 = direct_maker;
                        __terrane_raised(
                            || -> Result<_, crate::TerraneForeignError> {
                                {
                                    let value = match std::panic::catch_unwind(
                                        std::panic::AssertUnwindSafe(|| -> Result<
                                            _,
                                            crate::TerraneForeignError,
                                        > {
                                            Ok(
                                                terrane_conditional_factory_witness::prepare(
                                                    __terrane_conversion_input_0,
                                                    __terrane_conversion_input_1,
                                                ),
                                            )
                                        }),
                                    ) {
                                        Ok(result) => result?,
                                        Err(payload) => {
                                            return Err(
                                                crate::__terrane_dependency_panic(
                                                    payload,
                                                    "terrane-conditional-factory-witness",
                                                    "terrane_conditional_factory_witness::prepare",
                                                ),
                                            );
                                        }
                                    };
                                    Ok::<_, crate::TerraneForeignError>(value)
                                }
                            }(),
                            7 /* terrane-site: src/main.trn:17:27-17:75 */,
                        )
                    };
                    __terrane_raised(
                        match crate::__terrane_dependency_into_future_unwind(
                                __terrane_await_owner,
                            )
                            .await
                        {
                            Ok(output) => {
                                match output {
                                    Ok(value) => {
                                        Ok(terrane_int_support::Int::from_u128(value as u128))
                                    }
                                    Err(error) => {
                                        Err(
                                            crate::TerraneForeignError(
                                                crate::TerraneError::custom_raised(
                                                    crate::TERRANE_DEPENDENCY_ERROR,
                                                    format!(
                                                        "Rust dependency `{}` member `{}` failed: {error}",
                                                        "terrane-conditional-factory-witness",
                                                        "terrane_conditional_factory_witness::prepare"
                                                    ),
                                                    crate::TERRANE_NO_SITE,
                                                ),
                                            ),
                                        )
                                    }
                                }
                            }
                            Err(payload) => {
                                Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-conditional-factory-witness",
                                        "terrane_conditional_factory_witness::prepare",
                                    ),
                                )
                            }
                        },
                        8 /* terrane-site: src/main.trn:17:21-17:75 */,
                    )
                },
            ),
            8 /* terrane-site: src/main.trn:17:21-17:75 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&direct));
        stored_endpoint = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(40_i128);
            __terrane_raised(
                listener(__terrane_conversion_input_0),
                9 /* terrane-site: src/main.trn:20:23-20:35 */,
            )
        };
        stored_maker = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(9_i128);
            __terrane_raised(
                send_maker(__terrane_conversion_input_0),
                10 /* terrane-site: src/main.trn:21:20-21:33 */,
            )
        };
        ticket = {
            let __terrane_conversion_input_0 = stored_endpoint;
            let __terrane_conversion_input_1 = stored_maker;
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    terrane_conditional_factory_witness::prepare(
                                        __terrane_conversion_input_0,
                                        __terrane_conversion_input_1,
                                    ),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-conditional-factory-witness",
                                        "terrane_conditional_factory_witness::prepare",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                11 /* terrane-site: src/main.trn:22:14-22:62 */,
            )
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&ticket).number()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-conditional-factory-witness",
            "terrane_conditional_factory_witness::Ticket::number")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 12 /* terrane-site: src/main.trn:23:13-23:27 */))
        );
        stored = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &{
                    let __terrane_await_owner = ticket;
                    __terrane_raised(
                        match crate::__terrane_dependency_into_future_unwind(
                                __terrane_await_owner,
                            )
                            .await
                        {
                            Ok(output) => {
                                match output {
                                    Ok(value) => {
                                        Ok(terrane_int_support::Int::from_u128(value as u128))
                                    }
                                    Err(error) => {
                                        Err(
                                            crate::TerraneForeignError(
                                                crate::TerraneError::custom_raised(
                                                    crate::TERRANE_DEPENDENCY_ERROR,
                                                    format!(
                                                        "Rust dependency `{}` member `{}` failed: {error}",
                                                        "terrane-conditional-factory-witness",
                                                        "terrane_conditional_factory_witness::prepare"
                                                    ),
                                                    crate::TERRANE_NO_SITE,
                                                ),
                                            ),
                                        )
                                    }
                                }
                            }
                            Err(payload) => {
                                Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-conditional-factory-witness",
                                        "terrane_conditional_factory_witness::prepare",
                                    ),
                                )
                            }
                        },
                        13 /* terrane-site: src/main.trn:24:21-24:33 */,
                    )
                },
            ),
            13 /* terrane-site: src/main.trn:24:21-24:33 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&stored));
        panic_endpoint = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(51_i128);
            __terrane_raised(
                listener(__terrane_conversion_input_0),
                14 /* terrane-site: src/main.trn:27:22-27:34 */,
            )
        };
        panic_maker = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(9_i128);
            __terrane_raised(
                send_maker(__terrane_conversion_input_0),
                15 /* terrane-site: src/main.trn:28:19-28:32 */,
            )
        };
        let __terrane_completion_0: TerraneCompletion<()> = async {
            let __terrane_try_0: TerraneCompletion<()> = async {
                {
                    let __terrane_await_owner = {
                        let __terrane_conversion_input_0 = panic_endpoint;
                        let __terrane_conversion_input_1 = panic_maker;
                        __terrane_raised_completion!(
                            | | -> Result < _, crate ::TerraneForeignError > { { let
                            value = match
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                            Result < _, crate ::TerraneForeignError > {
                            Ok(terrane_conditional_factory_witness::prepare(__terrane_conversion_input_0,
                            __terrane_conversion_input_1)) })) { Ok(result) => result ?,
                            Err(payload) => return Err(crate
                            ::__terrane_dependency_panic(payload,
                            "terrane-conditional-factory-witness",
                            "terrane_conditional_factory_witness::prepare")) }; Ok:: < _,
                            crate ::TerraneForeignError > (value) } } (),
                            16 /* terrane-site: src/main.trn:30:15-30:61 */
                        )
                    };
                    __terrane_raised_completion!(
                        match crate
                        ::__terrane_dependency_into_future_unwind(__terrane_await_owner).
                        await { Ok(output) => match output { Ok(_) => Ok(()), Err(error)
                        => Err(crate ::TerraneForeignError(crate
                        ::TerraneError::custom_raised(crate ::TERRANE_DEPENDENCY_ERROR,
                        format!("Rust dependency `{}` member `{}` failed: {error}",
                        "terrane-conditional-factory-witness",
                        "terrane_conditional_factory_witness::prepare"), crate
                        ::TERRANE_NO_SITE))) }, Err(payload) => Err(crate
                        ::__terrane_dependency_panic(payload,
                        "terrane-conditional-factory-witness",
                        "terrane_conditional_factory_witness::prepare")) },
                        17 /* terrane-site: src/main.trn:30:9-30:61 */
                    )
                };
                TerraneCompletion::Normal
            }
                .await;
            match __terrane_try_0 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_0) => {
                    let mut __terrane_handled_0 = false;
                    if !__terrane_handled_0
                        && __terrane_error_0.kind
                            == TerraneErrorKind::Custom(DescriptorId(1))
                    {
                        __terrane_handled_0 = true;
                        let _ = failure.insert(__terrane_error_0.clone());
                        let _ = message
                            .insert(
                                failure
                                    .as_ref()
                                    .expect("flow-proven available binding")
                                    .message()
                                    .to_owned(),
                            );
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_string_argument_0 = "factory IntoFuture witness";
                            message.as_ref().expect("flow-proven available binding")
                            .contains(std::convert::AsRef:: < str >
                            ::as_ref(&__terrane_string_argument_0)) })
                        );
                    }
                    if !__terrane_handled_0 {
                        return TerraneCompletion::Error(__terrane_error_0);
                    }
                }
            }
            TerraneCompletion::Normal
        }
            .await;
        match __terrane_completion_0 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break | TerraneCompletion::Continue => {
                __terrane_generated_defect("loop control escaped a non-loop try")
            }
        }
        error_endpoint = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(61_i128);
            __terrane_raised(
                listener(__terrane_conversion_input_0),
                18 /* terrane-site: src/main.trn:35:22-35:34 */,
            )
        };
        error_maker = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(9_i128);
            __terrane_raised(
                send_maker(__terrane_conversion_input_0),
                19 /* terrane-site: src/main.trn:36:19-36:32 */,
            )
        };
        error_ticket = {
            let __terrane_conversion_input_0 = error_endpoint;
            let __terrane_conversion_input_1 = error_maker;
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    terrane_conditional_factory_witness::prepare(
                                        __terrane_conversion_input_0,
                                        __terrane_conversion_input_1,
                                    ),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-conditional-factory-witness",
                                        "terrane_conditional_factory_witness::prepare",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                20 /* terrane-site: src/main.trn:37:20-37:66 */,
            )
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&error_ticket).number()) })) { Ok(result)
            => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-conditional-factory-witness",
            "terrane_conditional_factory_witness::Ticket::number")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 21 /* terrane-site: src/main.trn:38:13-38:33 */))
        );
        let __terrane_completion_1: TerraneCompletion<()> = async {
            let __terrane_try_1: TerraneCompletion<()> = async {
                {
                    let __terrane_await_owner = error_ticket;
                    __terrane_raised_completion!(
                        match crate
                        ::__terrane_dependency_into_future_unwind(__terrane_await_owner).
                        await { Ok(output) => match output { Ok(_) => Ok(()), Err(error)
                        => Err(crate ::TerraneForeignError(crate
                        ::TerraneError::custom_raised(crate ::TERRANE_DEPENDENCY_ERROR,
                        format!("Rust dependency `{}` member `{}` failed: {error}",
                        "terrane-conditional-factory-witness",
                        "terrane_conditional_factory_witness::prepare"), crate
                        ::TERRANE_NO_SITE))) }, Err(payload) => Err(crate
                        ::__terrane_dependency_panic(payload,
                        "terrane-conditional-factory-witness",
                        "terrane_conditional_factory_witness::prepare")) },
                        22 /* terrane-site: src/main.trn:40:9-40:27 */
                    )
                };
                TerraneCompletion::Normal
            }
                .await;
            match __terrane_try_1 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_1) => {
                    let mut __terrane_handled_1 = false;
                    if !__terrane_handled_1
                        && __terrane_error_1.kind
                            == TerraneErrorKind::Custom(DescriptorId(0))
                    {
                        __terrane_handled_1 = true;
                        let _ = failure_2.insert(__terrane_error_1.clone());
                        let _ = message
                            .insert(
                                failure_2
                                    .as_ref()
                                    .expect("flow-proven available binding")
                                    .message()
                                    .to_owned(),
                            );
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_string_argument_0 = "factory completion witness";
                            message.as_ref().expect("flow-proven available binding")
                            .contains(std::convert::AsRef:: < str >
                            ::as_ref(&__terrane_string_argument_0)) })
                        );
                    }
                    if !__terrane_handled_1 {
                        return TerraneCompletion::Error(__terrane_error_1);
                    }
                }
            }
            TerraneCompletion::Normal
        }
            .await;
        match __terrane_completion_1 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break | TerraneCompletion::Continue => {
                __terrane_generated_defect("loop control escaped a non-loop try")
            }
        }
    });
}
