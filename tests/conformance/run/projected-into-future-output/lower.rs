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
        let slot: std::mem::MaybeUninit<u32>;
        let other: std::mem::MaybeUninit<u8>;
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
                                0 /* terrane-site: src/main.trn:13:24-13:53 */,
                            )
                        }
                    })
                    .await,
                0 /* terrane-site: src/main.trn:13:24-13:53 */,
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
                                        1 /* terrane-site: src/main.trn:15:29-15:47 */,
                                    )
                                }
                            })
                            .await,
                        1 /* terrane-site: src/main.trn:15:29-15:47 */,
                    )
                },
            ),
            2 /* terrane-site: src/main.trn:15:23-15:47 */,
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
                        3 /* terrane-site: src/main.trn:18:22-18:41 */) } }). await,
                        3 /* terrane-site: src/main.trn:18:22-18:41 */) }),
                        4 /* terrane-site: src/main.trn:18:16-18:41 */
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
            5 /* terrane-site: src/main.trn:21:11-21:30 */))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(conversion_count(),
            6 /* terrane-site: src/main.trn:22:11-22:28 */))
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
                                    7 /* terrane-site: src/main.trn:25:30-25:47 */,
                                )
                            }
                        })
                        .await,
                    7 /* terrane-site: src/main.trn:25:30-25:47 */,
                ),
            ),
            8 /* terrane-site: src/main.trn:25:24-25:47 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&byte_result));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(specialized_flag(), 9 /* terrane-site: src/main.trn:27:30-27:47 */);
            __terrane_raised(read_specialized(__terrane_conversion_input_0),
            10 /* terrane-site: src/main.trn:27:11-27:48 */) })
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
                                    11 /* terrane-site: src/main.trn:28:24-28:41 */,
                                )
                            }
                        })
                        .await,
                    11 /* terrane-site: src/main.trn:28:24-28:41 */,
                ),
            ),
            12 /* terrane-site: src/main.trn:28:18-28:41 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&copied));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(copy_gate_text(), 13 /* terrane-site: src/main.trn:30:28-30:43 */);
            __terrane_raised(read_copy_gate(__terrane_conversion_input_0),
            14 /* terrane-site: src/main.trn:30:11-30:44 */) })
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
                                    15 /* terrane-site: src/main.trn:31:32-31:45 */,
                                )
                            }
                        })
                        .await,
                    15 /* terrane-site: src/main.trn:31:32-31:45 */,
                ),
            ),
            16 /* terrane-site: src/main.trn:31:26-31:45 */,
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
                                    17 /* terrane-site: src/main.trn:33:31-33:47 */,
                                )
                            }
                        })
                        .await,
                    17 /* terrane-site: src/main.trn:33:31-33:47 */,
                ),
            ),
            18 /* terrane-site: src/main.trn:33:25-33:47 */,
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
                                    19 /* terrane-site: src/main.trn:35:28-35:43 */,
                                )
                            }
                        })
                        .await,
                    19 /* terrane-site: src/main.trn:35:28-35:43 */,
                ),
            ),
            20 /* terrane-site: src/main.trn:35:22-35:43 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&sized_key));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(sized_gate_text(), 21 /* terrane-site: src/main.trn:37:29-37:45 */);
            __terrane_raised(read_sized_gate(__terrane_conversion_input_0),
            22 /* terrane-site: src/main.trn:37:11-37:46 */) })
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
                                    23 /* terrane-site: src/main.trn:38:33-38:50 */,
                                )
                            }
                        })
                        .await,
                    23 /* terrane-site: src/main.trn:38:33-38:50 */,
                ),
            ),
            24 /* terrane-site: src/main.trn:38:27-38:50 */,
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
                                    25 /* terrane-site: src/main.trn:40:31-40:42 */,
                                )
                            }
                        })
                        .await,
                    25 /* terrane-site: src/main.trn:40:31-40:42 */,
                ),
            ),
            26 /* terrane-site: src/main.trn:40:25-40:42 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&array_result));
        array_comparison = __terrane_traced(
            __terrane_await({
                    let __terrane_future = array_gate_three();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            27 /* terrane-site: src/main.trn:42:33-42:50 */,
                        )
                    }
                })
                .await,
            27 /* terrane-site: src/main.trn:42:33-42:50 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&array_comparison));
        flag_result = __terrane_traced(
            __terrane_await({
                    let __terrane_future = ready_flag();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            28 /* terrane-site: src/main.trn:46:28-46:39 */,
                        )
                    }
                })
                .await,
            28 /* terrane-site: src/main.trn:46:28-46:39 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&flag_result));
        flag_owner = __terrane_traced(
            __terrane_await({
                    let __terrane_future = take_flag_once();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            29 /* terrane-site: src/main.trn:48:32-48:47 */,
                        )
                    }
                })
                .await,
            29 /* terrane-site: src/main.trn:48:32-48:47 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = flag_owner; __terrane_raised(read_flag(__terrane_conversion_input_0),
            30 /* terrane-site: src/main.trn:49:11-49:32 */) })
        );
        value_owner = __terrane_traced(
            __terrane_await({
                    let __terrane_future = take_value_once();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            31 /* terrane-site: src/main.trn:50:46-50:62 */,
                        )
                    }
                })
                .await,
            31 /* terrane-site: src/main.trn:50:46-50:62 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = value_owner;
            __terrane_raised(read_ready_value(__terrane_conversion_input_0),
            32 /* terrane-site: src/main.trn:51:11-51:40 */) })
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(conversion_count(),
            33 /* terrane-site: src/main.trn:52:11-52:28 */))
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
                            34 /* terrane-site: src/main.trn:56:22-56:44 */) } }).
                            await, 34 /* terrane-site: src/main.trn:56:22-56:44 */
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
                            35 /* terrane-site: src/main.trn:60:22-60:45 */) } }).
                            await, 35 /* terrane-site: src/main.trn:60:22-60:45 */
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
                        36 /* terrane-site: src/main.trn:64:22-64:36 */) } }). await,
                        36 /* terrane-site: src/main.trn:64:22-64:36 */)),
                        37 /* terrane-site: src/main.trn:64:16-64:36 */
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
                        38 /* terrane-site: src/main.trn:68:22-68:34 */) } }). await,
                        38 /* terrane-site: src/main.trn:68:22-68:34 */)),
                        39 /* terrane-site: src/main.trn:68:16-68:34 */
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
        slot = __terrane_traced(
            __terrane_await({
                    let __terrane_future = ready_slot();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            40 /* terrane-site: src/main.trn:73:16-73:27 */,
                        )
                    }
                })
                .await,
            40 /* terrane-site: src/main.trn:73:16-73:27 */,
        );
        other = __terrane_raised(
            byte_slot(),
            41 /* terrane-site: src/main.trn:74:11-74:21 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = slot; let __terrane_conversion_input_1 = other; let
            __terrane_conversion_input_2 = terrane_int_support::Int::from(42_i128);
            __terrane_raised(fill_slots(__terrane_conversion_input_0,
            __terrane_conversion_input_1, __terrane_conversion_input_2),
            42 /* terrane-site: src/main.trn:75:11-75:38 */) })
        );
    });
}
