// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn construct_without_await() -> Result<u32, TerraneError> {
    let endpoint: Listener;
    let maker: LocalMaker;
    let ticket: factory_witness::Ticket<
        factory_witness::Listener,
        factory_witness::LocalMaker,
        <factory_witness::LocalMaker as factory_witness::Make<
            &'static factory_witness::Listener,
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
                                factory_witness::prepare(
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
                                    "factory_witness::prepare",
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
                                            "factory_witness::Ticket::number",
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
#[allow(dead_code)]
async fn ready_factory() -> Result<u32, TerraneError> {
    let endpoint: Listener;
    let maker: SendMaker;
    let value: u32;
    endpoint = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(71_i128);
        __terrane_raised_err(
            listener(__terrane_conversion_input_0),
            4 /* terrane-site: src/main.trn:13:16-13:28 */,
        )?
    };
    maker = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(7_i128);
        __terrane_raised_err(
            send_maker(__terrane_conversion_input_0),
            5 /* terrane-site: src/main.trn:14:13-14:26 */,
        )?
    };
    value = __terrane_raised_err(
        terrane_int_support::coerce::<
            u32,
        >(
            &{
                let __terrane_await_owner = {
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
                                            factory_witness::prepare(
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
                                                "factory_witness::prepare",
                                            ),
                                        );
                                    }
                                };
                                Ok::<_, crate::TerraneForeignError>(value)
                            }
                        }(),
                        6 /* terrane-site: src/main.trn:15:26-15:60 */,
                    )?
                };
                __terrane_raised_err(
                    match __terrane_await(
                            crate::__terrane_dependency_into_future_unwind(
                                __terrane_await_owner,
                            ),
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
                                                    "factory_witness::Ticket::into_future"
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
                                    "factory_witness::Ticket::into_future",
                                ),
                            )
                        }
                    },
                    7 /* terrane-site: src/main.trn:15:20-15:60 */,
                )?
            },
        ),
        7 /* terrane-site: src/main.trn:15:20-15:60 */,
    )?;
    return Ok(value);
}
fn factory_await_boundary() -> bool {
    let result: bool;
    result = {
        use std::future::Future as _;
        use std::task::{Context, Poll, Waker};
        let task = ready_factory();
        let compact = std::mem::size_of_val(&task) < 4096;
        let mut future = std::pin::pin!(task);
        let mut cx = Context::from_waker(Waker::noop());
        compact && future.as_mut().poll(&mut cx).is_pending()
            && !factory_witness::take_upstream_poll()
            && future.as_mut().poll(&mut cx).is_pending()
            && factory_witness::take_upstream_poll()
            && matches!(future.as_mut().poll(&mut cx), Poll::Ready(Ok(78)))
    };
    return result;
}
fn main() {
    __terrane_run(async move {
        let direct_endpoint: Listener;
        let direct_maker: SendMaker;
        let direct_ticket: factory_witness::Ticket<
            factory_witness::Listener,
            factory_witness::SendMaker,
            <factory_witness::SendMaker as factory_witness::Make<
                &'static factory_witness::Listener,
            >>::Service,
        >;
        let direct: terrane_int_support::Int;
        let stored_endpoint: Listener;
        let stored_maker: SendMaker;
        let ticket: factory_witness::Ticket<
            factory_witness::Listener,
            factory_witness::SendMaker,
            <factory_witness::SendMaker as factory_witness::Make<
                &'static factory_witness::Listener,
            >>::Service,
        >;
        let loan: &factory_witness::Ticket<
            factory_witness::Listener,
            factory_witness::SendMaker,
            <factory_witness::SendMaker as factory_witness::Make<
                &'static factory_witness::Listener,
            >>::Service,
        >;
        let stored: u32;
        let panic_endpoint: Listener;
        let panic_maker: SendMaker;
        let mut failure: Option<TerraneError> = None;
        let mut message: Option<String> = None;
        let error_endpoint: Listener;
        let error_maker: SendMaker;
        let error_ticket: factory_witness::Ticket<
            factory_witness::Listener,
            factory_witness::SendMaker,
            <factory_witness::SendMaker as factory_witness::Make<
                &'static factory_witness::Listener,
            >>::Service,
        >;
        let mut failure_2: Option<TerraneError> = None;
        let seed: u32;
        let pending: factory_witness::Pending<u32>;
        let unprintable_endpoint: Listener;
        let unprintable_maker: SendMaker;
        let unprintable_ticket: factory_witness::UnprintableTicket<
            factory_witness::Listener,
            factory_witness::SendMaker,
            <factory_witness::SendMaker as factory_witness::Make<
                &'static factory_witness::Listener,
            >>::Service,
        >;
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_traced(construct_without_await(),
            8 /* terrane-site: src/main.trn:39:13-39:37 */))
        );
        direct_endpoint = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(30_i128);
            __terrane_raised(
                listener(__terrane_conversion_input_0),
                9 /* terrane-site: src/main.trn:41:23-41:35 */,
            )
        };
        direct_maker = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(7_i128);
            __terrane_raised(
                send_maker(__terrane_conversion_input_0),
                10 /* terrane-site: src/main.trn:42:20-42:33 */,
            )
        };
        direct_ticket = {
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
                                    factory_witness::prepare(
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
                                        "factory_witness::prepare",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                11 /* terrane-site: src/main.trn:43:21-43:69 */,
            )
        };
        direct = !{
            let __terrane_await_owner = direct_ticket;
            __terrane_raised(
                match __terrane_await(
                        crate::__terrane_dependency_into_future_unwind(
                            __terrane_await_owner,
                        ),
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
                                                "factory_witness::Ticket::into_future"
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
                                "factory_witness::Ticket::into_future",
                            ),
                        )
                    }
                },
                12 /* terrane-site: src/main.trn:44:16-44:35 */,
            )
        };
        println!("{}", terrane_scalar_support::scalar_text(&direct));
        stored_endpoint = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(40_i128);
            __terrane_raised(
                listener(__terrane_conversion_input_0),
                13 /* terrane-site: src/main.trn:47:23-47:35 */,
            )
        };
        stored_maker = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(9_i128);
            __terrane_raised(
                send_maker(__terrane_conversion_input_0),
                14 /* terrane-site: src/main.trn:48:20-48:33 */,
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
                                    factory_witness::prepare(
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
                                        "factory_witness::prepare",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                15 /* terrane-site: src/main.trn:49:14-49:62 */,
            )
        };
        loan = &ticket;
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&* loan).number()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-conditional-factory-witness",
            "factory_witness::Ticket::number")) }; Ok:: < _, crate ::TerraneForeignError
            > (terrane_int_support::Int::from_u128(value as u128)) } } (),
            16 /* terrane-site: src/main.trn:51:13-51:25 */))
        );
        stored = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &{
                    let __terrane_await_owner = ticket;
                    __terrane_raised(
                        match __terrane_await(
                                crate::__terrane_dependency_into_future_unwind(
                                    __terrane_await_owner,
                                ),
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
                                                        "factory_witness::Ticket::into_future"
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
                                        "factory_witness::Ticket::into_future",
                                    ),
                                )
                            }
                        },
                        17 /* terrane-site: src/main.trn:52:21-52:33 */,
                    )
                },
            ),
            17 /* terrane-site: src/main.trn:52:21-52:33 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&stored));
        panic_endpoint = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(51_i128);
            __terrane_raised(
                listener(__terrane_conversion_input_0),
                18 /* terrane-site: src/main.trn:55:22-55:34 */,
            )
        };
        panic_maker = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(9_i128);
            __terrane_raised(
                send_maker(__terrane_conversion_input_0),
                19 /* terrane-site: src/main.trn:56:19-56:32 */,
            )
        };
        let __terrane_completion_0: TerraneCompletion<()> = async {
            let __terrane_try_0: TerraneCompletion<()> = async {
                {
                    let __terrane_await_owner = {
                        let __terrane_conversion_input_1 = panic_endpoint;
                        let __terrane_conversion_input_2 = panic_maker;
                        __terrane_raised_completion!(
                            | | -> Result < _, crate ::TerraneForeignError > { { let
                            value = match
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                            Result < _, crate ::TerraneForeignError > {
                            Ok(factory_witness::prepare_again("alternate",
                            __terrane_conversion_input_1, __terrane_conversion_input_2))
                            })) { Ok(result) => result ?, Err(payload) => return
                            Err(crate ::__terrane_dependency_panic(payload,
                            "terrane-conditional-factory-witness",
                            "factory_witness::prepare_again")) }; Ok:: < _, crate
                            ::TerraneForeignError > (value) } } (),
                            20 /* terrane-site: src/main.trn:58:15-58:80 */
                        )
                    };
                    __terrane_raised_completion!(
                        match __terrane_await(crate
                        ::__terrane_dependency_into_future_unwind(__terrane_await_owner))
                        . await { Ok(output) => match output { Ok(_) => Ok(()),
                        Err(error) => Err(crate ::TerraneForeignError(crate
                        ::TerraneError::custom_raised(crate ::TERRANE_DEPENDENCY_ERROR,
                        format!("Rust dependency `{}` member `{}` failed: {error}",
                        "terrane-conditional-factory-witness",
                        "factory_witness::Ticket::into_future"), crate
                        ::TERRANE_NO_SITE))) }, Err(payload) => Err(crate
                        ::__terrane_dependency_panic(payload,
                        "terrane-conditional-factory-witness",
                        "factory_witness::Ticket::into_future")) },
                        21 /* terrane-site: src/main.trn:58:9-58:80 */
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
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_string_argument_0 =
                            "factory_witness::Ticket::into_future"; message.as_ref()
                            .expect("flow-proven available binding")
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
                22 /* terrane-site: src/main.trn:64:22-64:34 */,
            )
        };
        error_maker = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(9_i128);
            __terrane_raised(
                send_maker(__terrane_conversion_input_0),
                23 /* terrane-site: src/main.trn:65:19-65:32 */,
            )
        };
        error_ticket = {
            let __terrane_conversion_input_1 = error_endpoint;
            let __terrane_conversion_input_2 = error_maker;
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    factory_witness::prepare_again(
                                        "alternate",
                                        __terrane_conversion_input_1,
                                        __terrane_conversion_input_2,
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
                                        "factory_witness::prepare_again",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                24 /* terrane-site: src/main.trn:66:20-66:85 */,
            )
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&error_ticket).number()) })) { Ok(result)
            => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-conditional-factory-witness",
            "factory_witness::Ticket::number")) }; Ok:: < _, crate ::TerraneForeignError
            > (terrane_int_support::Int::from_u128(value as u128)) } } (),
            25 /* terrane-site: src/main.trn:67:13-67:33 */))
        );
        let __terrane_completion_1: TerraneCompletion<()> = async {
            let __terrane_try_1: TerraneCompletion<()> = async {
                {
                    let __terrane_await_owner = error_ticket;
                    __terrane_raised_completion!(
                        match __terrane_await(crate
                        ::__terrane_dependency_into_future_unwind(__terrane_await_owner))
                        . await { Ok(output) => match output { Ok(_) => Ok(()),
                        Err(error) => Err(crate ::TerraneForeignError(crate
                        ::TerraneError::custom_raised(crate ::TERRANE_DEPENDENCY_ERROR,
                        format!("Rust dependency `{}` member `{}` failed: {error}",
                        "terrane-conditional-factory-witness",
                        "factory_witness::Ticket::into_future"), crate
                        ::TERRANE_NO_SITE))) }, Err(payload) => Err(crate
                        ::__terrane_dependency_panic(payload,
                        "terrane-conditional-factory-witness",
                        "factory_witness::Ticket::into_future")) },
                        26 /* terrane-site: src/main.trn:69:9-69:38 */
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
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_string_argument_0 =
                            "factory_witness::Ticket::into_future"; message.as_ref()
                            .expect("flow-proven available binding")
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
        seed = 17;
        pending = {
            let __terrane_conversion_input_0 = seed;
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(factory_witness::start(__terrane_conversion_input_0))
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-conditional-factory-witness",
                                        "factory_witness::start",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                27 /* terrane-site: src/main.trn:76:15-76:26 */,
            )
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_await_owner =
            pending; __terrane_raised(match __terrane_await(crate
            ::__terrane_dependency_into_future_unwind(__terrane_await_owner)). await {
            Ok(output) => { let value = output; Ok:: < _, crate ::TerraneForeignError >
            (value) }, Err(payload) => Err(crate ::__terrane_dependency_panic(payload,
            "terrane-conditional-factory-witness",
            "factory_witness::Pending::into_future")) }, 28 /* terrane-site: src/main.trn:77:13-77:26 */) })
        );
        unprintable_endpoint = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(80_i128);
            __terrane_raised(
                listener(__terrane_conversion_input_0),
                29 /* terrane-site: src/main.trn:79:28-79:40 */,
            )
        };
        unprintable_maker = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(9_i128);
            __terrane_raised(
                send_maker(__terrane_conversion_input_0),
                30 /* terrane-site: src/main.trn:80:25-80:38 */,
            )
        };
        unprintable_ticket = {
            let __terrane_conversion_input_0 = unprintable_endpoint;
            let __terrane_conversion_input_1 = unprintable_maker;
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    factory_witness::prepare_unprintable(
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
                                        "factory_witness::prepare_unprintable",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                31 /* terrane-site: src/main.trn:81:26-81:96 */,
            )
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&unprintable_ticket).number()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-conditional-factory-witness",
            "factory_witness::UnprintableTicket::number")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 32 /* terrane-site: src/main.trn:82:13-82:39 */))
        );
        println!("{}", terrane_scalar_support::scalar_text(&factory_await_boundary()));
    });
}
