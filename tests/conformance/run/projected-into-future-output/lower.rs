// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    __terrane_run(async move {
        let value: String;
        let successful: u32;
        let mut failure: Option<TerraneError> = None;
        let byte_result: u32;
        let copied: i64;
        let scoped_result: u32;
        let sized_result: u32;
        let sized_key: u32;
        let relaxed_result: u32;
        let array_result: u32;
        let array_comparison: bool;
        let flag_result: bool;
        let flag_owner: ReadyFlag;
        let value_owner: terrane_into_future_witness::ReadyValue<u32>;
        let mut failure_2: Option<TerraneError> = None;
        let mut failure_3: Option<TerraneError> = None;
        let mut failure_4: Option<TerraneError> = None;
        let mut failure_5: Option<TerraneError> = None;
        value = {
            let __terrane_shared_argument_0 = String::from("generic-output");
            __terrane_traced(
                __terrane_await({
                        let __terrane_future = {
                            let __terrane_call = crate::__terrane_dependency_unwind(|| terrane_into_future_witness::ready_value(
                                __terrane_shared_argument_0,
                            ));
                            Box::pin(async move {
                                {
                                    let value = crate::__terrane_dependency_await_unwind(
                                            __terrane_call,
                                            std::convert::identity,
                                        )
                                        .await
                                        .map_err(|payload| crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-into-future-witness",
                                            "terrane_into_future_witness::ready_value",
                                        ))?;
                                    Ok::<_, crate::TerraneForeignError>(value)
                                }
                            })
                        };
                        async move {
                            __terrane_raised_err(
                                __terrane_future.await,
                                0 /* terrane-site: src/main.trn:12:24-12:53 */,
                            )
                        }
                    })
                    .await,
                0 /* terrane-site: src/main.trn:12:24-12:53 */,
            )
        };
        println!("{}", terrane_scalar_support::scalar_text(&value));
        successful = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &{
                    let __terrane_shared_argument_0 = true;
                    __terrane_traced(
                        __terrane_await({
                                let __terrane_future = ready_result(
                                    __terrane_shared_argument_0,
                                );
                                async move {
                                    __terrane_raised_err(
                                        __terrane_future.await,
                                        1 /* terrane-site: src/main.trn:14:29-14:47 */,
                                    )
                                }
                            })
                            .await,
                        1 /* terrane-site: src/main.trn:14:29-14:47 */,
                    )
                },
            ),
            2 /* terrane-site: src/main.trn:14:23-14:47 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&successful));
        let __terrane_completion_0: TerraneCompletion<()> = async {
            let __terrane_try_0: TerraneCompletion<()> = async {
                {
                    let _: u32 = __terrane_raised_completion!(
                        terrane_int_support::coerce:: < u32 > (&{ let
                        __terrane_shared_argument_0 = false;
                        __terrane_traced_completion!(__terrane_await({ let
                        __terrane_future = ready_result(__terrane_shared_argument_0);
                        async move { __terrane_raised_err(__terrane_future. await,
                        3 /* terrane-site: src/main.trn:17:22-17:41 */) } }). await,
                        3 /* terrane-site: src/main.trn:17:22-17:41 */) }),
                        4 /* terrane-site: src/main.trn:17:16-17:41 */
                    );
                }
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
                        {
                            let __terrane_error_text_0 = failure
                                .as_ref()
                                .expect("flow-proven available binding")
                                .message();
                            println!("{}", __terrane_error_text_0);
                        };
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
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(construction_count(),
            5 /* terrane-site: src/main.trn:20:11-20:30 */))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(conversion_count(),
            6 /* terrane-site: src/main.trn:21:11-21:28 */))
        );
        byte_result = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = specialized_byte();
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    7 /* terrane-site: src/main.trn:24:30-24:47 */,
                                )
                            }
                        })
                        .await,
                    7 /* terrane-site: src/main.trn:24:30-24:47 */,
                ),
            ),
            8 /* terrane-site: src/main.trn:24:24-24:47 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&byte_result));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(specialized_flag(), 9 /* terrane-site: src/main.trn:26:30-26:47 */);
            __terrane_raised(read_specialized(__terrane_conversion_input_0),
            10 /* terrane-site: src/main.trn:26:11-26:48 */) })
        );
        copied = __terrane_raised(
            terrane_int_support::coerce::<
                i64,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = copy_gate_number();
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    11 /* terrane-site: src/main.trn:27:24-27:41 */,
                                )
                            }
                        })
                        .await,
                    11 /* terrane-site: src/main.trn:27:24-27:41 */,
                ),
            ),
            12 /* terrane-site: src/main.trn:27:18-27:41 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&copied));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(copy_gate_text(), 13 /* terrane-site: src/main.trn:29:28-29:43 */);
            __terrane_raised(read_copy_gate(__terrane_conversion_input_0),
            14 /* terrane-site: src/main.trn:29:11-29:44 */) })
        );
        scoped_result = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = scoped_value();
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    15 /* terrane-site: src/main.trn:30:32-30:45 */,
                                )
                            }
                        })
                        .await,
                    15 /* terrane-site: src/main.trn:30:32-30:45 */,
                ),
            ),
            16 /* terrane-site: src/main.trn:30:26-30:45 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&scoped_result));
        sized_result = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = sized_gate_byte();
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    17 /* terrane-site: src/main.trn:32:31-32:47 */,
                                )
                            }
                        })
                        .await,
                    17 /* terrane-site: src/main.trn:32:31-32:47 */,
                ),
            ),
            18 /* terrane-site: src/main.trn:32:25-32:47 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&sized_result));
        sized_key = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = sized_gate_key();
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    19 /* terrane-site: src/main.trn:34:28-34:43 */,
                                )
                            }
                        })
                        .await,
                    19 /* terrane-site: src/main.trn:34:28-34:43 */,
                ),
            ),
            20 /* terrane-site: src/main.trn:34:22-34:43 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&sized_key));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(sized_gate_text(), 21 /* terrane-site: src/main.trn:36:29-36:45 */);
            __terrane_raised(read_sized_gate(__terrane_conversion_input_0),
            22 /* terrane-site: src/main.trn:36:11-36:46 */) })
        );
        relaxed_result = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = relaxed_gate_str();
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    23 /* terrane-site: src/main.trn:37:33-37:50 */,
                                )
                            }
                        })
                        .await,
                    23 /* terrane-site: src/main.trn:37:33-37:50 */,
                ),
            ),
            24 /* terrane-site: src/main.trn:37:27-37:50 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&relaxed_result));
        array_result = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = array_gate();
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    25 /* terrane-site: src/main.trn:39:31-39:42 */,
                                )
                            }
                        })
                        .await,
                    25 /* terrane-site: src/main.trn:39:31-39:42 */,
                ),
            ),
            26 /* terrane-site: src/main.trn:39:25-39:42 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&array_result));
        array_comparison = __terrane_traced(
            __terrane_await({
                    let __terrane_future = array_gate_three();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            27 /* terrane-site: src/main.trn:41:33-41:50 */,
                        )
                    }
                })
                .await,
            27 /* terrane-site: src/main.trn:41:33-41:50 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&array_comparison));
        flag_result = __terrane_traced(
            __terrane_await({
                    let __terrane_future = ready_flag();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            28 /* terrane-site: src/main.trn:45:28-45:39 */,
                        )
                    }
                })
                .await,
            28 /* terrane-site: src/main.trn:45:28-45:39 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&flag_result));
        flag_owner = __terrane_traced(
            __terrane_await({
                    let __terrane_future = take_flag_once();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            29 /* terrane-site: src/main.trn:47:32-47:47 */,
                        )
                    }
                })
                .await,
            29 /* terrane-site: src/main.trn:47:32-47:47 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = flag_owner; __terrane_raised(read_flag(__terrane_conversion_input_0),
            30 /* terrane-site: src/main.trn:48:11-48:32 */) })
        );
        value_owner = __terrane_traced(
            __terrane_await({
                    let __terrane_future = take_value_once();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            31 /* terrane-site: src/main.trn:49:46-49:62 */,
                        )
                    }
                })
                .await,
            31 /* terrane-site: src/main.trn:49:46-49:62 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = value_owner;
            __terrane_raised(read_ready_value(__terrane_conversion_input_0),
            32 /* terrane-site: src/main.trn:50:11-50:40 */) })
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(conversion_count(),
            33 /* terrane-site: src/main.trn:51:11-51:28 */))
        );
        let __terrane_completion_1: TerraneCompletion<()> = async {
            let __terrane_try_1: TerraneCompletion<()> = async {
                {
                    let _: String = {
                        let __terrane_shared_argument_0 = String::from("direct");
                        let __terrane_shared_argument_1 = true;
                        __terrane_traced_completion!(
                            __terrane_await({ let __terrane_future = { let __terrane_call
                            = crate ::__terrane_dependency_unwind(||
                            terrane_into_future_witness::broken(__terrane_shared_argument_0,
                            __terrane_shared_argument_1)); Box::pin(async move { { let
                            value = crate
                            ::__terrane_dependency_await_unwind(__terrane_call,
                            std::convert::identity). await .map_err(| payload | crate
                            ::__terrane_dependency_panic(payload,
                            "terrane-into-future-witness",
                            "terrane_into_future_witness::broken")) ?; Ok::< _, crate
                            ::TerraneForeignError > (value) } }) }; async move {
                            __terrane_raised_err(__terrane_future. await,
                            34 /* terrane-site: src/main.trn:55:22-55:44 */) } }).
                            await, 34 /* terrane-site: src/main.trn:55:22-55:44 */
                        )
                    };
                }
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
                        {
                            let __terrane_error_text_1 = failure_2
                                .as_ref()
                                .expect("flow-proven available binding")
                                .message();
                            println!("{}", __terrane_error_text_1);
                        };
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
        let __terrane_completion_2: TerraneCompletion<()> = async {
            let __terrane_try_2: TerraneCompletion<()> = async {
                {
                    let _: String = {
                        let __terrane_shared_argument_0 = String::from("direct");
                        let __terrane_shared_argument_1 = false;
                        __terrane_traced_completion!(
                            __terrane_await({ let __terrane_future = { let __terrane_call
                            = crate ::__terrane_dependency_unwind(||
                            terrane_into_future_witness::broken(__terrane_shared_argument_0,
                            __terrane_shared_argument_1)); Box::pin(async move { { let
                            value = crate
                            ::__terrane_dependency_await_unwind(__terrane_call,
                            std::convert::identity). await .map_err(| payload | crate
                            ::__terrane_dependency_panic(payload,
                            "terrane-into-future-witness",
                            "terrane_into_future_witness::broken")) ?; Ok::< _, crate
                            ::TerraneForeignError > (value) } }) }; async move {
                            __terrane_raised_err(__terrane_future. await,
                            35 /* terrane-site: src/main.trn:59:22-59:45 */) } }).
                            await, 35 /* terrane-site: src/main.trn:59:22-59:45 */
                        )
                    };
                }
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
                        let _ = failure_3.insert(__terrane_error_2.clone());
                        {
                            let __terrane_error_text_2 = failure_3
                                .as_ref()
                                .expect("flow-proven available binding")
                                .message();
                            println!("{}", __terrane_error_text_2);
                        };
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
        let __terrane_completion_3: TerraneCompletion<()> = async {
            let __terrane_try_3: TerraneCompletion<()> = async {
                {
                    let _: u32 = __terrane_raised_completion!(
                        terrane_int_support::coerce:: < u32 >
                        (&__terrane_traced_completion!(__terrane_await({ let
                        __terrane_future = broken_facade(); async move {
                        __terrane_raised_err(__terrane_future. await,
                        36 /* terrane-site: src/main.trn:63:22-63:36 */) } }). await,
                        36 /* terrane-site: src/main.trn:63:22-63:36 */)),
                        37 /* terrane-site: src/main.trn:63:16-63:36 */
                    );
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
                            == TerraneErrorKind::Custom(DescriptorId(1))
                    {
                        __terrane_handled_3 = true;
                        let _ = failure_4.insert(__terrane_error_3.clone());
                        {
                            let __terrane_error_text_3 = failure_4
                                .as_ref()
                                .expect("flow-proven available binding")
                                .message();
                            println!("{}", __terrane_error_text_3);
                        };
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
        let __terrane_completion_4: TerraneCompletion<()> = async {
            let __terrane_try_4: TerraneCompletion<()> = async {
                {
                    let _: u32 = __terrane_raised_completion!(
                        terrane_int_support::coerce:: < u32 >
                        (&__terrane_traced_completion!(__terrane_await({ let
                        __terrane_future = broken_poll(); async move {
                        __terrane_raised_err(__terrane_future. await,
                        38 /* terrane-site: src/main.trn:67:22-67:34 */) } }). await,
                        38 /* terrane-site: src/main.trn:67:22-67:34 */)),
                        39 /* terrane-site: src/main.trn:67:16-67:34 */
                    );
                }
                TerraneCompletion::Normal
            }
                .await;
            match __terrane_try_4 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_4) => {
                    let mut __terrane_handled_4 = false;
                    if !__terrane_handled_4
                        && __terrane_error_4.kind
                            == TerraneErrorKind::Custom(DescriptorId(1))
                    {
                        __terrane_handled_4 = true;
                        let _ = failure_5.insert(__terrane_error_4.clone());
                        {
                            let __terrane_error_text_4 = failure_5
                                .as_ref()
                                .expect("flow-proven available binding")
                                .message();
                            println!("{}", __terrane_error_text_4);
                        };
                    }
                    if !__terrane_handled_4 {
                        return TerraneCompletion::Error(__terrane_error_4);
                    }
                }
            }
            TerraneCompletion::Normal
        }
            .await;
        match __terrane_completion_4 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break | TerraneCompletion::Continue => {
                __terrane_generated_defect("loop control escaped a non-loop try")
            }
        }
    });
}
