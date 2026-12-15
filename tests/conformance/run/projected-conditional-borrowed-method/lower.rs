// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
#[allow(dead_code)]
async fn borrowed_drive() -> Result<i64, TerraneError> {
    let io: Socket;
    let service: NumberService;
    let value: i64;
    io = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(6_i128);
        __terrane_raised_err(
            socket(__terrane_conversion_input_0),
            0 /* terrane-site: src/main.trn:8:10-8:19 */,
        )?
    };
    service = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(11_i128);
        __terrane_raised_err(
            number_service(__terrane_conversion_input_0),
            1 /* terrane-site: src/main.trn:9:15-9:33 */,
        )?
    };
    value = __terrane_raised_err(
        terrane_int_support::coerce::<
            i64,
        >(
            &{
                let __terrane_native_input_0 = {
                    let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                        20_i128,
                    );
                    __terrane_raised_err(
                        builder(__terrane_conversion_input_0),
                        2 /* terrane-site: src/main.trn:10:26-10:41 */,
                    )?
                };
                let __terrane_shared_argument_0 = io;
                let __terrane_shared_argument_1 = service;
                __terrane_traced_err(
                    __terrane_await({
                            let __terrane_future = {
                                let __terrane_call = crate::__terrane_dependency_unwind(|| <terrane_borrowed_method_witness::Builder<
                                        terrane_borrowed_method_witness::Executor,
                                    >>::drive(
                                        &__terrane_native_input_0,
                                        __terrane_shared_argument_0,
                                        __terrane_shared_argument_1,
                                    ))
                                    .map(Box::pin);
                                async move {
                                    match crate::__terrane_dependency_await_unwind(
                                            __terrane_call,
                                            std::convert::identity,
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
                                    3 /* terrane-site: src/main.trn:10:25-10:71 */,
                                )
                            }
                        })
                        .await,
                    3 /* terrane-site: src/main.trn:10:25-10:71 */,
                )?
            },
        ),
        4 /* terrane-site: src/main.trn:10:19-10:71 */,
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
fn mark(value: terrane_int_support::Int) -> terrane_int_support::Int {
    println!("{}", terrane_scalar_support::scalar_text(&value));
    return value.clone();
}
async fn blocked(receiver: TerraneChannelReceiver<terrane_int_support::Int>) {
    let mut received: Option<TerraneChannelReceiveOutcome<terrane_int_support::Int>> = None;
    let mut __terrane_finally_guard_0 = __terrane_finally_guard();
    let __terrane_maybe_completion_0: Option<TerraneCompletion<()>> = __terrane_cancel_operation(
            &__terrane_finally_guard_0,
            async {
                let __terrane_try_0: TerraneCompletion<()> = async {
                    let _ = received
                        .insert(__terrane_await(Box::pin(receiver.receive())).await);
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&received.as_ref()
                        .expect("flow-proven available binding").clone().available)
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
                        if !__terrane_handled_0 {
                            return TerraneCompletion::Error(__terrane_error_0);
                        }
                    }
                }
                TerraneCompletion::Normal
            },
        )
        .await;
    let __terrane_cancelled_0 = __terrane_maybe_completion_0.is_none();
    let mut __terrane_completion_0 = __terrane_maybe_completion_0
        .unwrap_or(TerraneCompletion::Normal);
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        println!("{}", String::from("released earlier case"));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    if __terrane_cancelled_0
        && matches!(&__terrane_completion_0, TerraneCompletion::Normal)
    {
        __terrane_finish_cancelled_finally(__terrane_finally_guard_0).await;
    }
    __terrane_finally_guard_0.finish();
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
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
        let loan: &Socket;
        let other_service: FlagService;
        let other_value: i64;
        let broken_io: Socket;
        let error_service: NumberService;
        let mut failure: Option<TerraneError> = None;
        let unused_io: Socket;
        let unused_service: NumberService;
        let mut failure_2: Option<TerraneError> = None;
        let pair: TerraneChannelPair<terrane_int_support::Int>;
        let select_io: Socket;
        let select_service: NumberService;
        let mut __terrane_select_cursor_2691 = 0usize;
        builder_2 = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(20_i128);
            __terrane_raised(
                builder(__terrane_conversion_input_0),
                5 /* terrane-site: src/main.trn:44:15-44:30 */,
            )
        };
        io = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(6_i128);
            __terrane_raised(
                socket(__terrane_conversion_input_0),
                6 /* terrane-site: src/main.trn:45:10-45:19 */,
            )
        };
        service = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(11_i128);
            __terrane_raised(
                number_service(__terrane_conversion_input_0),
                7 /* terrane-site: src/main.trn:46:15-46:33 */,
            )
        };
        value = __terrane_raised(
            terrane_int_support::coerce::<
                i64,
            >(
                &{
                    let __terrane_native_input_0 = &builder_2;
                    let __terrane_shared_argument_0 = io;
                    let __terrane_shared_argument_1 = service;
                    __terrane_traced(
                        __terrane_await({
                                let __terrane_future = {
                                    let __terrane_call = crate::__terrane_dependency_unwind(|| <terrane_borrowed_method_witness::Builder<
                                            terrane_borrowed_method_witness::Executor,
                                        >>::drive(
                                            __terrane_native_input_0,
                                            __terrane_shared_argument_0,
                                            __terrane_shared_argument_1,
                                        ))
                                        .map(Box::pin);
                                    async move {
                                        match crate::__terrane_dependency_await_unwind(
                                                __terrane_call,
                                                std::convert::identity,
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
                                        8 /* terrane-site: src/main.trn:47:25-47:61 */,
                                    )
                                }
                            })
                            .await,
                        8 /* terrane-site: src/main.trn:47:25-47:61 */,
                    )
                },
            ),
            9 /* terrane-site: src/main.trn:47:19-47:61 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&value));
        other_io = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(8_i128);
            __terrane_raised(
                socket(__terrane_conversion_input_0),
                10 /* terrane-site: src/main.trn:50:16-50:25 */,
            )
        };
        loan = &other_io;
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(10_i128);
            __terrane_raised(builder(__terrane_conversion_input_0),
            11 /* terrane-site: src/main.trn:52:20-52:35 */) }; let
            __terrane_shared_argument_0 = &* loan; let __terrane_shared_argument_1 = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(2_i128);
            __terrane_raised(number_service(__terrane_conversion_input_0),
            12 /* terrane-site: src/main.trn:52:51-52:68 */) };
            __terrane_traced(__terrane_await({ let __terrane_future = { let
            __terrane_call = crate ::__terrane_dependency_unwind(| | <
            terrane_borrowed_method_witness::Builder <
            terrane_borrowed_method_witness::Executor > >
            ::drive(&__terrane_native_input_0, __terrane_shared_argument_0,
            __terrane_shared_argument_1)).map(Box::pin); async move { match crate
            ::__terrane_dependency_await_unwind(__terrane_call, std::convert::identity).
            await .map_err(| payload | crate ::__terrane_dependency_panic(payload,
            "terrane-borrowed-method-witness",
            "terrane_borrowed_method_witness::Builder::drive")) ? { Ok(value) =>
            Ok(terrane_int_support::Int::from(i128::from(value))), Err(error) =>
            Err(crate ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
            ::TERRANE_DEPENDENCY_ERROR,
            format!("Rust dependency `{}` member `{}` failed: {error}",
            "terrane-borrowed-method-witness",
            "terrane_borrowed_method_witness::Builder::drive"), crate
            ::TERRANE_NO_SITE))) } } }; async move {
            __terrane_raised_err(__terrane_future. await, 13 /* terrane-site: src/main.trn:52:19-52:69 */) } }). await, 13 /* terrane-site: src/main.trn:52:19-52:69 */) })
        );
        other_service = {
            let __terrane_conversion_input_0 = true;
            __terrane_raised(
                flag_service(__terrane_conversion_input_0),
                14 /* terrane-site: src/main.trn:53:21-53:39 */,
            )
        };
        other_value = __terrane_raised(
            terrane_int_support::coerce::<
                i64,
            >(
                &{
                    let __terrane_native_input_0 = &builder_2;
                    let __terrane_shared_argument_0 = other_io;
                    let __terrane_shared_argument_1 = other_service;
                    __terrane_traced(
                        __terrane_await({
                                let __terrane_future = {
                                    let __terrane_call = crate::__terrane_dependency_unwind(|| <terrane_borrowed_method_witness::Builder<
                                            terrane_borrowed_method_witness::Executor,
                                        >>::drive(
                                            __terrane_native_input_0,
                                            __terrane_shared_argument_0,
                                            __terrane_shared_argument_1,
                                        ))
                                        .map(Box::pin);
                                    async move {
                                        match crate::__terrane_dependency_await_unwind(
                                                __terrane_call,
                                                std::convert::identity,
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
                                        15 /* terrane-site: src/main.trn:54:31-54:79 */,
                                    )
                                }
                            })
                            .await,
                        15 /* terrane-site: src/main.trn:54:31-54:79 */,
                    )
                },
            ),
            16 /* terrane-site: src/main.trn:54:25-54:79 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&other_value));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 = {
            let __terrane_conversion_input_0 =
            mark(terrane_int_support::Int::from(40_i128));
            __terrane_raised(builder(__terrane_conversion_input_0),
            17 /* terrane-site: src/main.trn:57:20-57:43 */) }; let
            __terrane_shared_argument_0 = { let __terrane_conversion_input_0 =
            mark(terrane_int_support::Int::from(3_i128));
            __terrane_raised(number_service(__terrane_conversion_input_0),
            18 /* terrane-site: src/main.trn:57:61-57:86 */) }; let
            __terrane_shared_argument_1 = { let __terrane_conversion_input_0 =
            mark(terrane_int_support::Int::from(2_i128));
            __terrane_raised(socket(__terrane_conversion_input_0), 19 /* terrane-site: src/main.trn:57:93-57:110 */) }; __terrane_traced(__terrane_await({ let
            __terrane_future = { let __terrane_call = crate
            ::__terrane_dependency_unwind(| | < terrane_borrowed_method_witness::Builder
            < terrane_borrowed_method_witness::Executor > >
            ::drive(&__terrane_native_input_0, __terrane_shared_argument_1,
            __terrane_shared_argument_0)).map(Box::pin); async move { match crate
            ::__terrane_dependency_await_unwind(__terrane_call, std::convert::identity).
            await .map_err(| payload | crate ::__terrane_dependency_panic(payload,
            "terrane-borrowed-method-witness",
            "terrane_borrowed_method_witness::Builder::drive")) ? { Ok(value) =>
            Ok(terrane_int_support::Int::from(i128::from(value))), Err(error) =>
            Err(crate ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
            ::TERRANE_DEPENDENCY_ERROR,
            format!("Rust dependency `{}` member `{}` failed: {error}",
            "terrane-borrowed-method-witness",
            "terrane_borrowed_method_witness::Builder::drive"), crate
            ::TERRANE_NO_SITE))) } } }; async move {
            __terrane_raised_err(__terrane_future. await, 20 /* terrane-site: src/main.trn:57:19-57:111 */) } }). await, 20 /* terrane-site: src/main.trn:57:19-57:111 */) })
        );
        broken_io = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(-1_i128);
            __terrane_raised(
                socket(__terrane_conversion_input_0),
                21 /* terrane-site: src/main.trn:59:17-59:27 */,
            )
        };
        error_service = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(4_i128);
            __terrane_raised(
                number_service(__terrane_conversion_input_0),
                22 /* terrane-site: src/main.trn:60:21-60:38 */,
            )
        };
        let __terrane_completion_1: TerraneCompletion<()> = async {
            let __terrane_try_1: TerraneCompletion<()> = async {
                {
                    let __terrane_native_input_0 = &builder_2;
                    let __terrane_shared_argument_0 = broken_io;
                    let __terrane_shared_argument_1 = error_service;
                    __terrane_traced_completion!(
                        __terrane_await({ let __terrane_future = { let __terrane_call =
                        crate ::__terrane_dependency_unwind(|| <
                        terrane_borrowed_method_witness::Builder <
                        terrane_borrowed_method_witness::Executor > >
                        ::drive(__terrane_native_input_0, __terrane_shared_argument_0,
                        __terrane_shared_argument_1)).map(Box::pin); async move { match
                        crate ::__terrane_dependency_await_unwind(__terrane_call,
                        std::convert::identity). await .map_err(| payload | crate
                        ::__terrane_dependency_panic(payload,
                        "terrane-borrowed-method-witness",
                        "terrane_borrowed_method_witness::Builder::drive")) ? { Ok(value)
                        => Ok(terrane_int_support::Int::from(i128::from(value))),
                        Err(error) => Err(crate ::TerraneForeignError(crate
                        ::TerraneError::custom_raised(crate ::TERRANE_DEPENDENCY_ERROR,
                        format!("Rust dependency `{}` member `{}` failed: {error}",
                        "terrane-borrowed-method-witness",
                        "terrane_borrowed_method_witness::Builder::drive"), crate
                        ::TERRANE_NO_SITE))) } } }; async move {
                        __terrane_raised_err(__terrane_future. await,
                        23 /* terrane-site: src/main.trn:62:15-62:64 */) } }). await,
                        23 /* terrane-site: src/main.trn:62:15-62:64 */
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
                        let _ = failure.insert(__terrane_error_1.clone());
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_error_text_0 = failure.as_ref()
                            .expect("flow-proven available binding").message(); let
                            __terrane_string_argument_0 = "borrowed completion failed";
                            __terrane_error_text_0.contains(std::convert::AsRef:: < str >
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
        unused_io = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(3_i128);
            __terrane_raised(
                socket(__terrane_conversion_input_0),
                24 /* terrane-site: src/main.trn:66:17-66:26 */,
            )
        };
        unused_service = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(9_i128);
            __terrane_raised(
                number_service(__terrane_conversion_input_0),
                25 /* terrane-site: src/main.trn:67:22-67:39 */,
            )
        };
        let __terrane_completion_2: TerraneCompletion<()> = async {
            let __terrane_try_2: TerraneCompletion<()> = async {
                {
                    let __terrane_native_input_0 = __terrane_raised_completion!(
                        panicking_builder(), 26 /* terrane-site: src/main.trn:69:16-69:34 */
                    );
                    let __terrane_shared_argument_0 = unused_io;
                    let __terrane_shared_argument_1 = unused_service;
                    __terrane_traced_completion!(
                        __terrane_await({ let __terrane_future = { let __terrane_call =
                        crate ::__terrane_dependency_unwind(|| <
                        terrane_borrowed_method_witness::Builder <
                        terrane_borrowed_method_witness::Executor > >
                        ::drive(&__terrane_native_input_0, __terrane_shared_argument_0,
                        __terrane_shared_argument_1)).map(Box::pin); async move { match
                        crate ::__terrane_dependency_await_unwind(__terrane_call,
                        std::convert::identity). await .map_err(| payload | crate
                        ::__terrane_dependency_panic(payload,
                        "terrane-borrowed-method-witness",
                        "terrane_borrowed_method_witness::Builder::drive")) ? { Ok(value)
                        => Ok(terrane_int_support::Int::from(i128::from(value))),
                        Err(error) => Err(crate ::TerraneForeignError(crate
                        ::TerraneError::custom_raised(crate ::TERRANE_DEPENDENCY_ERROR,
                        format!("Rust dependency `{}` member `{}` failed: {error}",
                        "terrane-borrowed-method-witness",
                        "terrane_borrowed_method_witness::Builder::drive"), crate
                        ::TERRANE_NO_SITE))) } } }; async move {
                        __terrane_raised_err(__terrane_future. await,
                        27 /* terrane-site: src/main.trn:69:15-69:78 */) } }). await,
                        27 /* terrane-site: src/main.trn:69:15-69:78 */
                    )
                };
                TerraneCompletion::Normal
            }
                .await;
            match __terrane_try_2 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_2) => {
                    let mut __terrane_handled_2 = false;
                    if !__terrane_handled_2
                        && __terrane_error_2.kind
                            == TerraneErrorKind::Custom(DescriptorId(1))
                    {
                        __terrane_handled_2 = true;
                        let _ = failure_2.insert(__terrane_error_2.clone());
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
                    if !__terrane_handled_2 {
                        return TerraneCompletion::Error(__terrane_error_2);
                    }
                }
            }
            TerraneCompletion::Normal
        }
            .await;
        match __terrane_completion_2 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break | TerraneCompletion::Continue => {
                __terrane_generated_defect("loop control escaped a non-loop try")
            }
        }
        pair = TerraneChannelPair::new(
            terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                )
                .expect("semantic channel capacity"),
            TerraneChannelOverflow::Block,
        );
        select_io = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(1_i128);
            __terrane_raised(
                socket(__terrane_conversion_input_0),
                28 /* terrane-site: src/main.trn:74:17-74:26 */,
            )
        };
        select_service = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(2_i128);
            __terrane_raised(
                number_service(__terrane_conversion_input_0),
                29 /* terrane-site: src/main.trn:75:22-75:39 */,
            )
        };
        let __terrane_completion_3: TerraneCompletion<()> = async {
            let __terrane_try_3: TerraneCompletion<()> = async {
                {
                    let mut __terrane_select_guard_2691 = __terrane_finally_guard();
                    let mut __terrane_select_cleanup_error_2691: Option<TerraneError> = None;
                    let __terrane_select_control_2691_0 = __terrane_select_control();
                    let mut __terrane_select_future_2691_0 = std::pin::pin!(
                        __terrane_select_operation(__terrane_select_control_2691_0
                        .clone(), blocked(pair.receiver))
                    );
                    let mut __terrane_select_result_2691_0 = None;
                    let __terrane_select_control_2691_1 = __terrane_select_control();
                    let __terrane_select_unpinned_2691_1 = match || -> Result<
                        _,
                        TerraneError,
                    > {
                        Ok({
                            let __terrane_native_input_0 = {
                                let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                                    36893488147419103228_i128,
                                );
                                __terrane_raised_err(
                                    builder(__terrane_conversion_input_0),
                                    30 /* terrane-site: src/main.trn:80:25-80:61 */,
                                )?
                            };
                            let __terrane_native_future_argument_0 = select_io;
                            let __terrane_native_future_argument_1 = select_service;
                            async move {
                                let __terrane_future = {
                                    let __terrane_call = crate::__terrane_dependency_unwind(|| <terrane_borrowed_method_witness::Builder<
                                            terrane_borrowed_method_witness::Executor,
                                        >>::drive(
                                            &__terrane_native_input_0,
                                            __terrane_native_future_argument_0,
                                            __terrane_native_future_argument_1,
                                        ))
                                        .map(Box::pin);
                                    async move {
                                        match crate::__terrane_dependency_await_unwind(
                                                __terrane_call,
                                                std::convert::identity,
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
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    31 /* terrane-site: src/main.trn:80:24-80:105 */,
                                )
                            }
                        })
                    }() {
                        __terrane_select_constructed => {
                            match __terrane_select_constructed {
                                Ok(__terrane_select_future) => __terrane_select_future,
                                Err(__terrane_select_error) => {
                                    __terrane_select_cleanup_error_2691 = Some(
                                        __terrane_select_error,
                                    );
                                    __terrane_select_control_2691_0.request_cancel();
                                    let _ = __terrane_select_future_2691_0.as_mut().await;
                                    __terrane_wait_projected_cleanups().await;
                                    __terrane_select_guard_2691.finish();
                                    if let Some(__terrane_select_cleanup_error) = __terrane_select_cleanup_error_2691
                                        .take()
                                    {
                                        return TerraneCompletion::Error(
                                            __terrane_select_cleanup_error,
                                        );
                                    }
                                    unreachable!("select construction failure propagates");
                                }
                            }
                        }
                    };
                    let mut __terrane_select_future_2691_1 = std::pin::pin!(
                        __terrane_select_operation(__terrane_select_control_2691_1
                        .clone(), __terrane_select_unpinned_2691_1)
                    );
                    let mut __terrane_select_result_2691_1 = None;
                    let __terrane_select_winner_2691 = std::future::poll_fn(|
                            __terrane_select_context|
                        {
                            if __terrane_cancellation_is_requested() {
                                return std::task::Poll::Ready(usize::MAX);
                            }
                            for __terrane_select_offset in 0..2usize {
                                let __terrane_select_candidate = (__terrane_select_cursor_2691
                                    + __terrane_select_offset) % 2usize;
                                match __terrane_select_candidate {
                                    0 => {
                                        match Future::poll(
                                            __terrane_select_future_2691_0.as_mut(),
                                            __terrane_select_context,
                                        ) {
                                            std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                                __terrane_select_result_2691_0 = Some(
                                                    __terrane_select_value,
                                                );
                                                return std::task::Poll::Ready(0usize);
                                            }
                                            std::task::Poll::Ready(None) => {
                                                unreachable!(
                                                    "case cancellation starts only after winner selection"
                                                )
                                            }
                                            std::task::Poll::Pending => {}
                                        }
                                    }
                                    1 => {
                                        match Future::poll(
                                            __terrane_select_future_2691_1.as_mut(),
                                            __terrane_select_context,
                                        ) {
                                            std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                                __terrane_select_result_2691_1 = Some(
                                                    __terrane_select_value,
                                                );
                                                return std::task::Poll::Ready(1usize);
                                            }
                                            std::task::Poll::Ready(None) => {
                                                unreachable!(
                                                    "case cancellation starts only after winner selection"
                                                )
                                            }
                                            std::task::Poll::Pending => {}
                                        }
                                    }
                                    _ => {
                                        unreachable!("select candidate is within the case count")
                                    }
                                }
                            }
                            std::task::Poll::Pending
                        })
                        .await;
                    if __terrane_select_winner_2691 == usize::MAX {
                        __terrane_select_control_2691_1.request_cancel();
                        __terrane_select_control_2691_0.request_cancel();
                        if let Some(Err(__terrane_select_error)) = __terrane_select_future_2691_1
                            .as_mut()
                            .await
                        {
                            __terrane_select_cleanup_error_2691 = Some(
                                __terrane_trace_error(
                                    __terrane_select_error,
                                    31 /* terrane-site: src/main.trn:80:24-80:105 */,
                                ),
                            );
                        }
                        let _ = __terrane_select_future_2691_0.as_mut().await;
                        __terrane_wait_projected_cleanups().await;
                        __terrane_select_guard_2691.finish();
                        if let Some(__terrane_select_cleanup_error) = __terrane_select_cleanup_error_2691
                            .take()
                        {
                            return TerraneCompletion::Error(
                                __terrane_select_cleanup_error,
                            );
                        }
                        __terrane_finish_cancelled_select(__terrane_select_guard_2691)
                            .await;
                    }
                    __terrane_select_cursor_2691 = (__terrane_select_winner_2691
                        + 1usize) % 2usize;
                    match __terrane_select_winner_2691 {
                        0 => {
                            __terrane_select_control_2691_1.request_cancel();
                            if let Some(Err(__terrane_select_error)) = __terrane_select_future_2691_1
                                .as_mut()
                                .await
                            {
                                __terrane_select_cleanup_error_2691 = Some(
                                    __terrane_trace_error(
                                        __terrane_select_error,
                                        31 /* terrane-site: src/main.trn:80:24-80:105 */,
                                    ),
                                );
                            }
                        }
                        1 => {
                            __terrane_select_control_2691_0.request_cancel();
                            let _ = __terrane_select_future_2691_0.as_mut().await;
                        }
                        _ => unreachable!("selected winner is within the case count"),
                    }
                    __terrane_wait_projected_cleanups().await;
                    __terrane_select_guard_2691.finish();
                    if let Some(__terrane_select_cleanup_error) = __terrane_select_cleanup_error_2691
                        .take()
                    {
                        return TerraneCompletion::Error(__terrane_select_cleanup_error);
                    }
                    match __terrane_select_winner_2691 {
                        0 => {
                            let _ = __terrane_select_result_2691_0
                                .take()
                                .expect("selected case owns its ready result");
                            println!("{}", String::from("unexpected receive"));
                        }
                        1 => {
                            let _ = __terrane_traced_completion!(
                                __terrane_select_result_2691_1.take()
                                .expect("selected case owns its ready result"),
                                31 /* terrane-site: src/main.trn:80:24-80:105 */
                            );
                            println!("{}", String::from("unexpected construction"));
                        }
                        _ => unreachable!("selected winner is within the case count"),
                    }
                }
                TerraneCompletion::Normal
            }
                .await;
            match __terrane_try_3 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_3) => {
                    let mut __terrane_handled_3 = false;
                    if !__terrane_handled_3
                        && __terrane_error_3.kind
                            == TerraneErrorKind::IntegerConversionOverflow
                    {
                        __terrane_handled_3 = true;
                        println!("{}", String::from("caught receiver failure"));
                    }
                    if !__terrane_handled_3 {
                        return TerraneCompletion::Error(__terrane_error_3);
                    }
                }
            }
            TerraneCompletion::Normal
        }
            .await;
        match __terrane_completion_3 {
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
