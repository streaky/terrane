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
        value = __terrane_traced(
            __terrane_await({
                    let __terrane_future = {
                        let __terrane_call = terrane_into_future_witness::ready_value(
                            String::from("generic-output"),
                        );
                        Box::pin(async move {
                            {
                                let value = crate::__terrane_dependency_await_unwind(
                                        std::future::IntoFuture::into_future(__terrane_call),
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
                            0 /* terrane-site: src/main.trn:11:24-11:53 */,
                        )
                    }
                })
                .await,
            0 /* terrane-site: src/main.trn:11:24-11:53 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&value));
        successful = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = ready_result(true);
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    1 /* terrane-site: src/main.trn:13:29-13:47 */,
                                )
                            }
                        })
                        .await,
                    1 /* terrane-site: src/main.trn:13:29-13:47 */,
                ),
            ),
            2 /* terrane-site: src/main.trn:13:23-13:47 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&successful));
        let __terrane_completion_0: TerraneCompletion<()> = async {
            let __terrane_try_0: TerraneCompletion<()> = async {
                {
                    let _: u32 = __terrane_raised_completion!(
                        terrane_int_support::coerce:: < u32 >
                        (&__terrane_traced_completion!(__terrane_await({ let
                        __terrane_future = ready_result(false); async move {
                        __terrane_raised_err(__terrane_future. await,
                        3 /* terrane-site: src/main.trn:16:22-16:41 */) } }). await,
                        3 /* terrane-site: src/main.trn:16:22-16:41 */)),
                        4 /* terrane-site: src/main.trn:16:16-16:41 */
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
            5 /* terrane-site: src/main.trn:19:11-19:30 */))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(conversion_count(),
            6 /* terrane-site: src/main.trn:20:11-20:28 */))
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
                                    7 /* terrane-site: src/main.trn:23:30-23:47 */,
                                )
                            }
                        })
                        .await,
                    7 /* terrane-site: src/main.trn:23:30-23:47 */,
                ),
            ),
            8 /* terrane-site: src/main.trn:23:24-23:47 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&byte_result));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(specialized_flag(), 9 /* terrane-site: src/main.trn:25:30-25:47 */);
            __terrane_raised(read_specialized(__terrane_conversion_input_0),
            10 /* terrane-site: src/main.trn:25:11-25:48 */) })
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
                                    11 /* terrane-site: src/main.trn:26:24-26:41 */,
                                )
                            }
                        })
                        .await,
                    11 /* terrane-site: src/main.trn:26:24-26:41 */,
                ),
            ),
            12 /* terrane-site: src/main.trn:26:18-26:41 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&copied));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(copy_gate_text(), 13 /* terrane-site: src/main.trn:28:28-28:43 */);
            __terrane_raised(read_copy_gate(__terrane_conversion_input_0),
            14 /* terrane-site: src/main.trn:28:11-28:44 */) })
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
                                    15 /* terrane-site: src/main.trn:29:32-29:45 */,
                                )
                            }
                        })
                        .await,
                    15 /* terrane-site: src/main.trn:29:32-29:45 */,
                ),
            ),
            16 /* terrane-site: src/main.trn:29:26-29:45 */,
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
                                    17 /* terrane-site: src/main.trn:31:31-31:47 */,
                                )
                            }
                        })
                        .await,
                    17 /* terrane-site: src/main.trn:31:31-31:47 */,
                ),
            ),
            18 /* terrane-site: src/main.trn:31:25-31:47 */,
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
                                    19 /* terrane-site: src/main.trn:33:28-33:43 */,
                                )
                            }
                        })
                        .await,
                    19 /* terrane-site: src/main.trn:33:28-33:43 */,
                ),
            ),
            20 /* terrane-site: src/main.trn:33:22-33:43 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&sized_key));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(sized_gate_text(), 21 /* terrane-site: src/main.trn:35:29-35:45 */);
            __terrane_raised(read_sized_gate(__terrane_conversion_input_0),
            22 /* terrane-site: src/main.trn:35:11-35:46 */) })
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
                                    23 /* terrane-site: src/main.trn:36:33-36:50 */,
                                )
                            }
                        })
                        .await,
                    23 /* terrane-site: src/main.trn:36:33-36:50 */,
                ),
            ),
            24 /* terrane-site: src/main.trn:36:27-36:50 */,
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
                                    25 /* terrane-site: src/main.trn:38:31-38:42 */,
                                )
                            }
                        })
                        .await,
                    25 /* terrane-site: src/main.trn:38:31-38:42 */,
                ),
            ),
            26 /* terrane-site: src/main.trn:38:25-38:42 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&array_result));
        array_comparison = __terrane_traced(
            __terrane_await({
                    let __terrane_future = array_gate_three();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            27 /* terrane-site: src/main.trn:40:33-40:50 */,
                        )
                    }
                })
                .await,
            27 /* terrane-site: src/main.trn:40:33-40:50 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&array_comparison));
        flag_result = __terrane_traced(
            __terrane_await({
                    let __terrane_future = ready_flag();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            28 /* terrane-site: src/main.trn:44:28-44:39 */,
                        )
                    }
                })
                .await,
            28 /* terrane-site: src/main.trn:44:28-44:39 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&flag_result));
        flag_owner = __terrane_traced(
            __terrane_await({
                    let __terrane_future = take_flag_once();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            29 /* terrane-site: src/main.trn:46:32-46:47 */,
                        )
                    }
                })
                .await,
            29 /* terrane-site: src/main.trn:46:32-46:47 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = flag_owner; __terrane_raised(read_flag(__terrane_conversion_input_0),
            30 /* terrane-site: src/main.trn:47:11-47:32 */) })
        );
        value_owner = __terrane_traced(
            __terrane_await({
                    let __terrane_future = take_value_once();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            31 /* terrane-site: src/main.trn:48:46-48:62 */,
                        )
                    }
                })
                .await,
            31 /* terrane-site: src/main.trn:48:46-48:62 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = value_owner;
            __terrane_raised(read_ready_value(__terrane_conversion_input_0),
            32 /* terrane-site: src/main.trn:49:11-49:40 */) })
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(conversion_count(),
            33 /* terrane-site: src/main.trn:50:11-50:28 */))
        );
    });
}
