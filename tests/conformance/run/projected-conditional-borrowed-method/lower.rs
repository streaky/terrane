// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
#[allow(dead_code)]
async fn borrowed_drive() -> Result<i64, TerraneError> {
    let builder_2: terrane_borrowed_method_witness::Builder<
        terrane_borrowed_method_witness::Executor,
    >;
    let io: Socket;
    let service: NumberService;
    let value: i64;
    builder_2 = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(20_i128);
        __terrane_raised_err(
            builder(__terrane_conversion_input_0),
            0 /* terrane-site: src/main.trn:7:15-7:30 */,
        )?
    };
    io = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(6_i128);
        __terrane_raised_err(
            socket(__terrane_conversion_input_0),
            1 /* terrane-site: src/main.trn:8:10-8:19 */,
        )?
    };
    service = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(11_i128);
        __terrane_raised_err(
            number_service(__terrane_conversion_input_0),
            2 /* terrane-site: src/main.trn:9:15-9:33 */,
        )?
    };
    value = __terrane_raised_err(
        terrane_int_support::coerce::<
            i64,
        >(
            &__terrane_traced_err(
                __terrane_await({
                        let __terrane_shared_argument_0 = io;
                        let __terrane_shared_argument_1 = service;
                        let __terrane_scoped_await_receiver = &builder_2;
                        {
                            let __terrane_future = {
                                let __terrane_constructed = std::panic::catch_unwind(
                                        std::panic::AssertUnwindSafe(move || <terrane_borrowed_method_witness::Builder<
                                            terrane_borrowed_method_witness::Executor,
                                        >>::drive(
                                            __terrane_scoped_await_receiver,
                                            __terrane_shared_argument_0,
                                            __terrane_shared_argument_1,
                                        )),
                                    )
                                    .map(Box::pin);
                                async move {
                                    let __terrane_call = __terrane_constructed
                                        .map_err(|payload| crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-borrowed-method-witness",
                                            "terrane_borrowed_method_witness::Builder::drive",
                                        ))?;
                                    match crate::__terrane_dependency_await_unwind(
                                            __terrane_call,
                                        )
                                        .await
                                        .map_err(|payload| crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-borrowed-method-witness",
                                            "terrane_borrowed_method_witness::Builder::drive",
                                        ))?
                                    {
                                        Ok(value) => {
                                            Ok(terrane_int_support::Int::from(i128::from(value)))
                                        }
                                        Err(error) => {
                                            Err(
                                                crate::TerraneForeignError(
                                                    crate::TerraneError::custom_raised(
                                                        crate::TERRANE_DEPENDENCY_ERROR,
                                                        format!(
                                                            "Rust dependency `{}` member `{}` failed: {error}",
                                                            "terrane-borrowed-method-witness",
                                                            "terrane_borrowed_method_witness::Builder::drive"
                                                        ),
                                                        crate::TERRANE_NO_SITE,
                                                    ),
                                                ),
                                            )
                                        }
                                    }
                                }
                            };
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    3 /* terrane-site: src/main.trn:10:25-10:61 */,
                                )
                            }
                        }
                    })
                    .await,
                3 /* terrane-site: src/main.trn:10:25-10:61 */,
            )?,
        ),
        4 /* terrane-site: src/main.trn:10:19-10:61 */,
    )?;
    return Ok(value);
}
fn borrowed_frame_compact() -> bool {
    let result: bool;
    result = {
        use std::future::Future as _;
        use std::task::{Context, Poll, Waker};
        let task = borrowed_drive();
        let compact = std::mem::size_of_val(&task) < 4096;
        let mut future = std::pin::pin!(task);
        let mut cx = Context::from_waker(Waker::noop());
        compact && future.as_mut().poll(&mut cx).is_pending()
            && future.as_mut().poll(&mut cx).is_pending()
            && future.as_mut().poll(&mut cx).is_pending()
            && matches!(future.as_mut().poll(&mut cx), Poll::Ready(Ok(37)))
    };
    return result;
}
fn main() {
    __terrane_run(async move {
        let builder_2: terrane_borrowed_method_witness::Builder<
            terrane_borrowed_method_witness::Executor,
        >;
        let io: Socket;
        let service: NumberService;
        let value: i64;
        let other_io: Socket;
        let other_service: FlagService;
        let other_value: i64;
        let broken_io: Socket;
        let error_service: NumberService;
        let mut failure: Option<TerraneError> = None;
        let panicking: terrane_borrowed_method_witness::Builder<
            terrane_borrowed_method_witness::Executor,
        >;
        let unused_io: Socket;
        let unused_service: NumberService;
        let mut failure_2: Option<TerraneError> = None;
        builder_2 = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(20_i128);
            __terrane_raised(
                builder(__terrane_conversion_input_0),
                5 /* terrane-site: src/main.trn:33:15-33:30 */,
            )
        };
        io = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(6_i128);
            __terrane_raised(
                socket(__terrane_conversion_input_0),
                6 /* terrane-site: src/main.trn:34:10-34:19 */,
            )
        };
        service = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(11_i128);
            __terrane_raised(
                number_service(__terrane_conversion_input_0),
                7 /* terrane-site: src/main.trn:35:15-35:33 */,
            )
        };
        value = __terrane_raised(
            terrane_int_support::coerce::<
                i64,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_shared_argument_0 = io;
                            let __terrane_shared_argument_1 = service;
                            let __terrane_scoped_await_receiver = &builder_2;
                            {
                                let __terrane_future = {
                                    let __terrane_constructed = std::panic::catch_unwind(
                                            std::panic::AssertUnwindSafe(move || <terrane_borrowed_method_witness::Builder<
                                                terrane_borrowed_method_witness::Executor,
                                            >>::drive(
                                                __terrane_scoped_await_receiver,
                                                __terrane_shared_argument_0,
                                                __terrane_shared_argument_1,
                                            )),
                                        )
                                        .map(Box::pin);
                                    async move {
                                        let __terrane_call = __terrane_constructed
                                            .map_err(|payload| crate::__terrane_dependency_panic(
                                                payload,
                                                "terrane-borrowed-method-witness",
                                                "terrane_borrowed_method_witness::Builder::drive",
                                            ))?;
                                        match crate::__terrane_dependency_await_unwind(
                                                __terrane_call,
                                            )
                                            .await
                                            .map_err(|payload| crate::__terrane_dependency_panic(
                                                payload,
                                                "terrane-borrowed-method-witness",
                                                "terrane_borrowed_method_witness::Builder::drive",
                                            ))?
                                        {
                                            Ok(value) => {
                                                Ok(terrane_int_support::Int::from(i128::from(value)))
                                            }
                                            Err(error) => {
                                                Err(
                                                    crate::TerraneForeignError(
                                                        crate::TerraneError::custom_raised(
                                                            crate::TERRANE_DEPENDENCY_ERROR,
                                                            format!(
                                                                "Rust dependency `{}` member `{}` failed: {error}",
                                                                "terrane-borrowed-method-witness",
                                                                "terrane_borrowed_method_witness::Builder::drive"
                                                            ),
                                                            crate::TERRANE_NO_SITE,
                                                        ),
                                                    ),
                                                )
                                            }
                                        }
                                    }
                                };
                                async move {
                                    __terrane_raised_err(
                                        __terrane_future.await,
                                        8 /* terrane-site: src/main.trn:36:25-36:61 */,
                                    )
                                }
                            }
                        })
                        .await,
                    8 /* terrane-site: src/main.trn:36:25-36:61 */,
                ),
            ),
            9 /* terrane-site: src/main.trn:36:19-36:61 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&value));
        other_io = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(8_i128);
            __terrane_raised(
                socket(__terrane_conversion_input_0),
                10 /* terrane-site: src/main.trn:39:16-39:25 */,
            )
        };
        other_service = {
            let __terrane_conversion_input_0 = true;
            __terrane_raised(
                flag_service(__terrane_conversion_input_0),
                11 /* terrane-site: src/main.trn:40:21-40:39 */,
            )
        };
        other_value = __terrane_raised(
            terrane_int_support::coerce::<
                i64,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_shared_argument_0 = other_io;
                            let __terrane_shared_argument_1 = other_service;
                            let __terrane_scoped_await_receiver = &builder_2;
                            {
                                let __terrane_future = {
                                    let __terrane_constructed = std::panic::catch_unwind(
                                            std::panic::AssertUnwindSafe(move || <terrane_borrowed_method_witness::Builder<
                                                terrane_borrowed_method_witness::Executor,
                                            >>::drive(
                                                __terrane_scoped_await_receiver,
                                                __terrane_shared_argument_0,
                                                __terrane_shared_argument_1,
                                            )),
                                        )
                                        .map(Box::pin);
                                    async move {
                                        let __terrane_call = __terrane_constructed
                                            .map_err(|payload| crate::__terrane_dependency_panic(
                                                payload,
                                                "terrane-borrowed-method-witness",
                                                "terrane_borrowed_method_witness::Builder::drive",
                                            ))?;
                                        match crate::__terrane_dependency_await_unwind(
                                                __terrane_call,
                                            )
                                            .await
                                            .map_err(|payload| crate::__terrane_dependency_panic(
                                                payload,
                                                "terrane-borrowed-method-witness",
                                                "terrane_borrowed_method_witness::Builder::drive",
                                            ))?
                                        {
                                            Ok(value) => {
                                                Ok(terrane_int_support::Int::from(i128::from(value)))
                                            }
                                            Err(error) => {
                                                Err(
                                                    crate::TerraneForeignError(
                                                        crate::TerraneError::custom_raised(
                                                            crate::TERRANE_DEPENDENCY_ERROR,
                                                            format!(
                                                                "Rust dependency `{}` member `{}` failed: {error}",
                                                                "terrane-borrowed-method-witness",
                                                                "terrane_borrowed_method_witness::Builder::drive"
                                                            ),
                                                            crate::TERRANE_NO_SITE,
                                                        ),
                                                    ),
                                                )
                                            }
                                        }
                                    }
                                };
                                async move {
                                    __terrane_raised_err(
                                        __terrane_future.await,
                                        12 /* terrane-site: src/main.trn:41:31-41:79 */,
                                    )
                                }
                            }
                        })
                        .await,
                    12 /* terrane-site: src/main.trn:41:31-41:79 */,
                ),
            ),
            13 /* terrane-site: src/main.trn:41:25-41:79 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&other_value));
        broken_io = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(-1_i128);
            __terrane_raised(
                socket(__terrane_conversion_input_0),
                14 /* terrane-site: src/main.trn:44:17-44:27 */,
            )
        };
        error_service = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(4_i128);
            __terrane_raised(
                number_service(__terrane_conversion_input_0),
                15 /* terrane-site: src/main.trn:45:21-45:38 */,
            )
        };
        let __terrane_completion_0: TerraneCompletion<()> = async {
            let __terrane_try_0: TerraneCompletion<()> = async {
                __terrane_traced_completion!(
                    __terrane_await({ let __terrane_shared_argument_0 = broken_io; let
                    __terrane_shared_argument_1 = error_service; let
                    __terrane_scoped_await_receiver = &builder_2; { let __terrane_future
                    = { let __terrane_constructed =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(move | | <
                    terrane_borrowed_method_witness::Builder <
                    terrane_borrowed_method_witness::Executor > >
                    ::drive(__terrane_scoped_await_receiver, __terrane_shared_argument_0,
                    __terrane_shared_argument_1))).map(Box::pin); async move { let
                    __terrane_call = __terrane_constructed.map_err(| payload | crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-method-witness",
                    "terrane_borrowed_method_witness::Builder::drive")) ?; match crate
                    ::__terrane_dependency_await_unwind(__terrane_call). await .map_err(|
                    payload | crate ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-method-witness",
                    "terrane_borrowed_method_witness::Builder::drive")) ? { Ok(value) =>
                    Ok(terrane_int_support::Int::from(i128::from(value))), Err(error) =>
                    Err(crate ::TerraneForeignError(crate
                    ::TerraneError::custom_raised(crate ::TERRANE_DEPENDENCY_ERROR,
                    format!("Rust dependency `{}` member `{}` failed: {error}",
                    "terrane-borrowed-method-witness",
                    "terrane_borrowed_method_witness::Builder::drive"), crate
                    ::TERRANE_NO_SITE))) } } }; async move {
                    __terrane_raised_err(__terrane_future. await, 16 /* terrane-site: src/main.trn:47:15-47:64 */) } } }). await, 16 /* terrane-site: src/main.trn:47:15-47:64 */
                );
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
                            == TerraneErrorKind::Custom(DescriptorId(0))
                    {
                        __terrane_handled_0 = true;
                        let _ = failure.insert(__terrane_error_0.clone());
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_error_text_0 = failure.as_ref()
                            .expect("flow-proven available binding").message(); let
                            __terrane_string_argument_0 = "borrowed completion failed";
                            __terrane_error_text_0.contains(std::convert::AsRef:: < str >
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
        panicking = __terrane_raised(
            panicking_builder(),
            17 /* terrane-site: src/main.trn:51:17-51:35 */,
        );
        unused_io = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(3_i128);
            __terrane_raised(
                socket(__terrane_conversion_input_0),
                18 /* terrane-site: src/main.trn:52:17-52:26 */,
            )
        };
        unused_service = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(9_i128);
            __terrane_raised(
                number_service(__terrane_conversion_input_0),
                19 /* terrane-site: src/main.trn:53:22-53:39 */,
            )
        };
        let __terrane_completion_1: TerraneCompletion<()> = async {
            let __terrane_try_1: TerraneCompletion<()> = async {
                __terrane_traced_completion!(
                    __terrane_await({ let __terrane_shared_argument_0 = unused_io; let
                    __terrane_shared_argument_1 = unused_service; let
                    __terrane_scoped_await_receiver = &panicking; { let __terrane_future
                    = { let __terrane_constructed =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(move | | <
                    terrane_borrowed_method_witness::Builder <
                    terrane_borrowed_method_witness::Executor > >
                    ::drive(__terrane_scoped_await_receiver, __terrane_shared_argument_0,
                    __terrane_shared_argument_1))).map(Box::pin); async move { let
                    __terrane_call = __terrane_constructed.map_err(| payload | crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-method-witness",
                    "terrane_borrowed_method_witness::Builder::drive")) ?; match crate
                    ::__terrane_dependency_await_unwind(__terrane_call). await .map_err(|
                    payload | crate ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-method-witness",
                    "terrane_borrowed_method_witness::Builder::drive")) ? { Ok(value) =>
                    Ok(terrane_int_support::Int::from(i128::from(value))), Err(error) =>
                    Err(crate ::TerraneForeignError(crate
                    ::TerraneError::custom_raised(crate ::TERRANE_DEPENDENCY_ERROR,
                    format!("Rust dependency `{}` member `{}` failed: {error}",
                    "terrane-borrowed-method-witness",
                    "terrane_borrowed_method_witness::Builder::drive"), crate
                    ::TERRANE_NO_SITE))) } } }; async move {
                    __terrane_raised_err(__terrane_future. await, 20 /* terrane-site: src/main.trn:55:15-55:67 */) } } }). await, 20 /* terrane-site: src/main.trn:55:15-55:67 */
                );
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
                            == TerraneErrorKind::Custom(DescriptorId(1))
                    {
                        __terrane_handled_1 = true;
                        let _ = failure_2.insert(__terrane_error_1.clone());
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_error_text_1 = failure_2.as_ref()
                            .expect("flow-proven available binding").message(); let
                            __terrane_string_argument_0 =
                            "borrowed construction panicked"; __terrane_error_text_1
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
        println!("{}", terrane_scalar_support::scalar_text(&borrowed_frame_compact()));
    });
}
