// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    __terrane_run(async move {
        let mut connection: Connection;
        let mut arguments: Arguments;
        let sql: SqlToken;
        let result: StoreResult;
        connection = __terrane_raised(
            terrane_static_trn_436f6e6e656374696f6e_new(),
            0 /* terrane-site: src/main.trn:6:16-6:32 */,
        );
        arguments = __terrane_raised(
            terrane_static_trn_417267756d656e7473_new(),
            1 /* terrane-site: src/main.trn:7:15-7:30 */,
        );
        {
            let __terrane_arg_0 = __terrane_raised(
                terrane_int_support::coerce::<
                    i64,
                >(&terrane_int_support::Int::from(37_i128)),
                2 /* terrane-site: src/main.trn:8:19-8:21 */,
            );
            match &mut arguments {
                __terrane_receiver => {
                    __terrane_raised(
                        std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| {
                                    __terrane_receiver.push(__terrane_arg_0)
                                }),
                            )
                            .map_err(|payload| crate::__terrane_dependency_panic(
                                payload,
                                "native-query-witness",
                                "native_query_witness::Arguments::push",
                            )),
                        3 /* terrane-site: src/main.trn:8:3-8:21 */,
                    )
                }
            }
        };
        sql = {
            let __terrane_conversion_input_0 = String::from("insert");
            __terrane_raised(
                terrane_static_trn_53716c546f6b656e_new(__terrane_conversion_input_0),
                4 /* terrane-site: src/main.trn:9:18-9:41 */,
            )
        };
        result = __terrane_traced(
            __terrane_await({
                    let __terrane_native_input_0 = __terrane_raised(
                        || -> Result<_, crate::TerraneForeignError> {
                            {
                                let value = match std::panic::catch_unwind(
                                    std::panic::AssertUnwindSafe(|| -> Result<
                                        _,
                                        crate::TerraneForeignError,
                                    > {
                                        Ok(
                                            native_query_witness::query_with(sql, arguments)
                                                .persistent(false),
                                        )
                                    }),
                                ) {
                                    Ok(result) => result?,
                                    Err(payload) => {
                                        return Err(
                                            crate::__terrane_dependency_panic(
                                                payload,
                                                "native-query-witness",
                                                "native_query_witness::Query::persistent",
                                            ),
                                        );
                                    }
                                };
                                Ok::<_, crate::TerraneForeignError>(value)
                            }
                        }(),
                        5 /* terrane-site: src/main.trn:10:31-10:82 */,
                    );
                    let __terrane_shared_argument_0 = &mut connection;
                    {
                        let __terrane_future = {
                            let __terrane_call = crate::__terrane_dependency_unwind(|| {
                                __terrane_native_input_0
                                    .execute(__terrane_shared_argument_0)
                            });
                            Box::pin(async move {
                                {
                                    let value = crate::__terrane_dependency_await_unwind(
                                            __terrane_call,
                                            std::convert::identity,
                                        )
                                        .await
                                        .map_err(|payload| crate::__terrane_dependency_panic(
                                            payload,
                                            "native-query-witness",
                                            "native_query_witness::Query::execute",
                                        ))?;
                                    Ok::<_, crate::TerraneForeignError>(value)
                                }
                            })
                        };
                        async move {
                            __terrane_raised_err(
                                __terrane_future.await,
                                6 /* terrane-site: src/main.trn:10:30-10:103 */,
                            )
                        }
                    }
                })
                .await,
            6 /* terrane-site: src/main.trn:10:30-10:103 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{
            terrane_int_support::Int::from_u128(match &result { __terrane_receiver =>
            __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
            __terrane_receiver.rows_affected())).map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "native-query-witness",
            "native_query_witness::StoreResult::rows_affected")), 7 /* terrane-site: src/main.trn:11:11-11:32 */) } as u128) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ match &result {
            __terrane_receiver =>
            __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
            __terrane_receiver.persistent())).map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "native-query-witness",
            "native_query_witness::StoreResult::persistent")), 8 /* terrane-site: src/main.trn:12:11-12:29 */) } })
        );
    });
}
