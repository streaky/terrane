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
                            0 /* terrane-site: src/main.trn:10:24-10:53 */,
                        )
                    }
                })
                .await,
            0 /* terrane-site: src/main.trn:10:24-10:53 */,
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
                                    1 /* terrane-site: src/main.trn:12:29-12:47 */,
                                )
                            }
                        })
                        .await,
                    1 /* terrane-site: src/main.trn:12:29-12:47 */,
                ),
            ),
            2 /* terrane-site: src/main.trn:12:23-12:47 */,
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
                        3 /* terrane-site: src/main.trn:15:22-15:41 */) } }). await,
                        3 /* terrane-site: src/main.trn:15:22-15:41 */)),
                        4 /* terrane-site: src/main.trn:15:16-15:41 */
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
            5 /* terrane-site: src/main.trn:18:11-18:30 */))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(conversion_count(),
            6 /* terrane-site: src/main.trn:19:11-19:28 */))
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
                                    7 /* terrane-site: src/main.trn:22:30-22:47 */,
                                )
                            }
                        })
                        .await,
                    7 /* terrane-site: src/main.trn:22:30-22:47 */,
                ),
            ),
            8 /* terrane-site: src/main.trn:22:24-22:47 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&byte_result));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(specialized_flag(), 9 /* terrane-site: src/main.trn:24:30-24:47 */);
            __terrane_raised(read_specialized(__terrane_conversion_input_0),
            10 /* terrane-site: src/main.trn:24:11-24:48 */) })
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
                                    11 /* terrane-site: src/main.trn:25:24-25:41 */,
                                )
                            }
                        })
                        .await,
                    11 /* terrane-site: src/main.trn:25:24-25:41 */,
                ),
            ),
            12 /* terrane-site: src/main.trn:25:18-25:41 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&copied));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(copy_gate_text(), 13 /* terrane-site: src/main.trn:27:28-27:43 */);
            __terrane_raised(read_copy_gate(__terrane_conversion_input_0),
            14 /* terrane-site: src/main.trn:27:11-27:44 */) })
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
                                    15 /* terrane-site: src/main.trn:28:32-28:45 */,
                                )
                            }
                        })
                        .await,
                    15 /* terrane-site: src/main.trn:28:32-28:45 */,
                ),
            ),
            16 /* terrane-site: src/main.trn:28:26-28:45 */,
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
                                    17 /* terrane-site: src/main.trn:30:31-30:47 */,
                                )
                            }
                        })
                        .await,
                    17 /* terrane-site: src/main.trn:30:31-30:47 */,
                ),
            ),
            18 /* terrane-site: src/main.trn:30:25-30:47 */,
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
                                    19 /* terrane-site: src/main.trn:32:28-32:43 */,
                                )
                            }
                        })
                        .await,
                    19 /* terrane-site: src/main.trn:32:28-32:43 */,
                ),
            ),
            20 /* terrane-site: src/main.trn:32:22-32:43 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&sized_key));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(sized_gate_text(), 21 /* terrane-site: src/main.trn:34:29-34:45 */);
            __terrane_raised(read_sized_gate(__terrane_conversion_input_0),
            22 /* terrane-site: src/main.trn:34:11-34:46 */) })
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
                                    23 /* terrane-site: src/main.trn:35:33-35:50 */,
                                )
                            }
                        })
                        .await,
                    23 /* terrane-site: src/main.trn:35:33-35:50 */,
                ),
            ),
            24 /* terrane-site: src/main.trn:35:27-35:50 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&relaxed_result));
        flag_result = __terrane_traced(
            __terrane_await({
                    let __terrane_future = ready_flag();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            25 /* terrane-site: src/main.trn:39:28-39:39 */,
                        )
                    }
                })
                .await,
            25 /* terrane-site: src/main.trn:39:28-39:39 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&flag_result));
        flag_owner = __terrane_traced(
            __terrane_await({
                    let __terrane_future = take_flag_once();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            26 /* terrane-site: src/main.trn:41:32-41:47 */,
                        )
                    }
                })
                .await,
            26 /* terrane-site: src/main.trn:41:32-41:47 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = flag_owner; __terrane_raised(read_flag(__terrane_conversion_input_0),
            27 /* terrane-site: src/main.trn:42:11-42:32 */) })
        );
        value_owner = __terrane_traced(
            __terrane_await({
                    let __terrane_future = take_value_once();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            28 /* terrane-site: src/main.trn:43:46-43:62 */,
                        )
                    }
                })
                .await,
            28 /* terrane-site: src/main.trn:43:46-43:62 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = value_owner;
            __terrane_raised(read_ready_value(__terrane_conversion_input_0),
            29 /* terrane-site: src/main.trn:44:11-44:40 */) })
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(conversion_count(),
            30 /* terrane-site: src/main.trn:45:11-45:28 */))
        );
    });
}
