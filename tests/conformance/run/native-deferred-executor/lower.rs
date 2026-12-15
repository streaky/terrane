// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn query_text() -> SqlStr {
    return ::sqlx::SqlSafeStr::into_sql_str(::sqlx::AssertSqlSafe("SELECT 77"));
}
fn create_text() -> SqlStr {
    return ::sqlx::SqlSafeStr::into_sql_str(
        ::sqlx::AssertSqlSafe("CREATE TABLE regression_probe (id INTEGER)"),
    );
}
fn insert_text() -> SqlStr {
    return ::sqlx::SqlSafeStr::into_sql_str(
        ::sqlx::AssertSqlSafe("INSERT INTO regression_probe VALUES (1)"),
    );
}
fn row_value(record: &SqliteRow) -> i64 {
    return ::sqlx::Row::try_get::<i64, _>(record, 0_usize)
        .expect("SELECT 77 has one integer column");
}
async fn read_borrowed(native: &mut SqliteConnection) -> Result<i64, TerraneError> {
    let arguments: SqliteArguments;
    let sql: SqlStr;
    let record: SqliteRow;
    arguments = __terrane_raised_err(
        terrane_static_trn_53716c697465417267756d656e7473_default(),
        0 /* terrane-site: src/main.trn:24:17-24:43 */,
    )?;
    sql = query_text();
    record = {
        let __terrane_shared_argument_0 = &mut *native;
        __terrane_traced_err(
            __terrane_await({
                    let __terrane_future = {
                        let __terrane_call = crate::__terrane_dependency_unwind(|| {
                            sqlx_core::query::query_with(sql, arguments)
                                .fetch_one(__terrane_shared_argument_0)
                        });
                        Box::pin(async move {
                            match crate::__terrane_dependency_await_unwind(
                                    __terrane_call,
                                    std::convert::identity,
                                )
                                .await
                                .map_err(|payload| crate::__terrane_dependency_panic(
                                    payload,
                                    "sqlx-core",
                                    "sqlx_core::query::Query::fetch_one",
                                ))?
                            {
                                Ok(value) => Ok(value),
                                Err(error) => {
                                    Err(
                                        crate::TerraneForeignError(
                                            crate::TerraneError::custom_raised(
                                                crate::DescriptorId(2),
                                                error.to_string(),
                                                crate::TERRANE_NO_SITE,
                                            ),
                                        ),
                                    )
                                }
                            }
                        })
                    };
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            1 /* terrane-site: src/main.trn:26:31-26:84 */,
                        )
                    }
                })
                .await,
            1 /* terrane-site: src/main.trn:26:31-26:84 */,
        )?
    };
    return Ok(row_value(&record));
}
fn main() {
    __terrane_run(async move {
        let options: SqliteConnectOptions;
        let mut native: Option<SqliteConnection> = None;
        let mut arguments: Option<SqliteArguments> = None;
        let mut sql: Option<SqlStr> = None;
        let mut result: Option<SqliteQueryResult> = None;
        let mut record: Option<SqliteRow> = None;
        options = __terrane_raised(
            terrane_static_trn_53716c697465436f6e6e6563744f7074696f6e73_new(),
            2 /* terrane-site: src/main.trn:30:15-30:35 */,
        );
        let mut __terrane_finally_guard_0 = __terrane_finally_guard();
        let __terrane_maybe_completion_0: Option<TerraneCompletion<()>> = __terrane_cancel_operation(
                &__terrane_finally_guard_0,
                async {
                    let __terrane_try_0: TerraneCompletion<()> = async {
                        let _ = native
                            .insert({
                                let __terrane_native_input_0 = &__terrane_raised_completion!(
                                    | | -> Result < _, crate ::TerraneForeignError > { { let
                                    value = match
                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                                    Result < _, crate ::TerraneForeignError > { Ok(options
                                    .filename(":memory:")) })) { Ok(result) => result ?,
                                    Err(payload) => return Err(crate
                                    ::__terrane_dependency_panic(payload, "sqlx-sqlite",
                                    "sqlx_sqlite::SqliteConnectOptions::filename")) }; Ok:: < _,
                                    crate ::TerraneForeignError > (value) } } (),
                                    3 /* terrane-site: src/main.trn:32:43-32:71 */
                                );
                                __terrane_traced_completion!(
                                    __terrane_await({ let __terrane_future = { let
                                    __terrane_call = crate ::__terrane_dependency_unwind(|| <
                                    sqlx_sqlite::SqliteConnectOptions as
                                    sqlx_core::connection::ConnectOptions >
                                    ::connect(__terrane_native_input_0)); Box::pin(async move {
                                    match crate
                                    ::__terrane_dependency_await_unwind(__terrane_call,
                                    std::convert::identity). await .map_err(| payload | crate
                                    ::__terrane_dependency_panic(payload, "sqlx-sqlite",
                                    "sqlx_sqlite::SqliteConnectOptions::connect")) ? { Ok(value)
                                    => Ok(value), Err(error) => Err(crate
                                    ::TerraneForeignError(crate
                                    ::TerraneError::custom_raised(crate ::DescriptorId(2), error
                                    .to_string(), crate ::TERRANE_NO_SITE))) } }) }; async move
                                    { __terrane_raised_err(__terrane_future. await,
                                    4 /* terrane-site: src/main.trn:32:42-32:81 */) } }).
                                    await, 4 /* terrane-site: src/main.trn:32:42-32:81 */
                                )
                            });
                        let mut __terrane_finally_guard_1 = __terrane_finally_guard();
                        let __terrane_maybe_completion_1: Option<
                            TerraneCompletion<()>,
                        > = __terrane_cancel_operation(
                                &__terrane_finally_guard_1,
                                async {
                                    let __terrane_try_1: TerraneCompletion<()> = async {
                                        let _ = arguments
                                            .insert(
                                                __terrane_raised_completion!(
                                                    terrane_static_trn_53716c697465417267756d656e7473_default(),
                                                    5 /* terrane-site: src/main.trn:34:25-34:51 */
                                                ),
                                            );
                                        let _ = sql.insert(create_text());
                                        {
                                            let __terrane_native_input_0 = {
                                                let __terrane_conversion_input_0 = false;
                                                __terrane_raised_completion!(
                                                    | | -> Result < _, crate ::TerraneForeignError > { { let
                                                    value = match
                                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                                                    Result < _, crate ::TerraneForeignError > {
                                                    Ok(sqlx_core::query::query_with(sql.as_ref()
                                                    .expect("flow-proven available binding").clone(), arguments
                                                    .take().expect("flow-proven availability"))
                                                    .persistent(__terrane_conversion_input_0)) })) { Ok(result)
                                                    => result ?, Err(payload) => return Err(crate
                                                    ::__terrane_dependency_panic(payload, "sqlx-core",
                                                    "sqlx_core::query::Query::persistent")) }; Ok:: < _, crate
                                                    ::TerraneForeignError > (value) } } (),
                                                    6 /* terrane-site: src/main.trn:36:20-36:73 */
                                                )
                                            };
                                            let __terrane_shared_argument_0 = native
                                                .as_mut()
                                                .expect("flow-proven available binding");
                                            __terrane_traced_completion!(
                                                __terrane_await({ let __terrane_future = { let
                                                __terrane_call = crate ::__terrane_dependency_unwind(| |
                                                __terrane_native_input_0
                                                .execute(__terrane_shared_argument_0)); Box::pin(async move
                                                { match crate
                                                ::__terrane_dependency_await_unwind(__terrane_call,
                                                std::convert::identity). await .map_err(| payload | crate
                                                ::__terrane_dependency_panic(payload, "sqlx-core",
                                                "sqlx_core::query::Query::execute")) ? { Ok(value) =>
                                                Ok(value), Err(error) => Err(crate
                                                ::TerraneForeignError(crate
                                                ::TerraneError::custom_raised(crate ::DescriptorId(2), error
                                                .to_string(), crate ::TERRANE_NO_SITE))) } }) }; async move
                                                { __terrane_raised_err(__terrane_future. await,
                                                7 /* terrane-site: src/main.trn:36:19-36:90 */) } }).
                                                await, 7 /* terrane-site: src/main.trn:36:19-36:90 */
                                            )
                                        };
                                        let _ = arguments
                                            .insert(
                                                __terrane_raised_completion!(
                                                    terrane_static_trn_53716c697465417267756d656e7473_default(),
                                                    8 /* terrane-site: src/main.trn:37:25-37:51 */
                                                ),
                                            );
                                        let _ = sql.insert(insert_text());
                                        let _ = result
                                            .insert({
                                                let __terrane_native_input_0 = {
                                                    let __terrane_conversion_input_0 = false;
                                                    __terrane_raised_completion!(
                                                        | | -> Result < _, crate ::TerraneForeignError > { { let
                                                        value = match
                                                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                                                        Result < _, crate ::TerraneForeignError > {
                                                        Ok(sqlx_core::query::query_with(sql.as_ref()
                                                        .expect("flow-proven available binding").clone(), arguments
                                                        .take().expect("flow-proven availability"))
                                                        .persistent(__terrane_conversion_input_0)) })) { Ok(result)
                                                        => result ?, Err(payload) => return Err(crate
                                                        ::__terrane_dependency_panic(payload, "sqlx-core",
                                                        "sqlx_core::query::Query::persistent")) }; Ok:: < _, crate
                                                        ::TerraneForeignError > (value) } } (),
                                                        9 /* terrane-site: src/main.trn:39:49-39:102 */
                                                    )
                                                };
                                                let __terrane_shared_argument_0 = native
                                                    .as_mut()
                                                    .expect("flow-proven available binding");
                                                __terrane_traced_completion!(
                                                    __terrane_await({ let __terrane_future = { let
                                                    __terrane_call = crate ::__terrane_dependency_unwind(| |
                                                    __terrane_native_input_0
                                                    .execute(__terrane_shared_argument_0)); Box::pin(async move
                                                    { match crate
                                                    ::__terrane_dependency_await_unwind(__terrane_call,
                                                    std::convert::identity). await .map_err(| payload | crate
                                                    ::__terrane_dependency_panic(payload, "sqlx-core",
                                                    "sqlx_core::query::Query::execute")) ? { Ok(value) =>
                                                    Ok(value), Err(error) => Err(crate
                                                    ::TerraneForeignError(crate
                                                    ::TerraneError::custom_raised(crate ::DescriptorId(2), error
                                                    .to_string(), crate ::TERRANE_NO_SITE))) } }) }; async move
                                                    { __terrane_raised_err(__terrane_future. await,
                                                    10 /* terrane-site: src/main.trn:39:48-39:119 */) } }).
                                                    await, 10 /* terrane-site: src/main.trn:39:48-39:119 */
                                                )
                                            });
                                        println!(
                                            "{}", terrane_scalar_support::scalar_text(&{
                                            terrane_int_support::Int::from_u128(match &result.as_ref()
                                            .expect("flow-proven available binding") {
                                            __terrane_receiver =>
                                            __terrane_raised_completion!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                                            __terrane_receiver.rows_affected())).map_err(| payload |
                                            crate ::__terrane_dependency_panic(payload, "sqlx-sqlite",
                                            "sqlx_sqlite::SqliteQueryResult::rows_affected")),
                                            11 /* terrane-site: src/main.trn:40:21-40:42 */) } as
                                            u128) })
                                        );
                                        let _ = arguments
                                            .insert(
                                                __terrane_raised_completion!(
                                                    terrane_static_trn_53716c697465417267756d656e7473_default(),
                                                    12 /* terrane-site: src/main.trn:41:25-41:51 */
                                                ),
                                            );
                                        let _ = sql.insert(query_text());
                                        let _ = record
                                            .insert({
                                                let __terrane_shared_argument_0 = native
                                                    .as_mut()
                                                    .expect("flow-proven available binding");
                                                __terrane_traced_completion!(
                                                    __terrane_await({ let __terrane_future = { let
                                                    __terrane_call = crate ::__terrane_dependency_unwind(| |
                                                    sqlx_core::query::query_with(sql.as_ref()
                                                    .expect("flow-proven available binding").clone(), arguments
                                                    .take().expect("flow-proven availability"))
                                                    .fetch_one(__terrane_shared_argument_0)); Box::pin(async
                                                    move { match crate
                                                    ::__terrane_dependency_await_unwind(__terrane_call,
                                                    std::convert::identity). await .map_err(| payload | crate
                                                    ::__terrane_dependency_panic(payload, "sqlx-core",
                                                    "sqlx_core::query::Query::fetch_one")) ? { Ok(value) =>
                                                    Ok(value), Err(error) => Err(crate
                                                    ::TerraneForeignError(crate
                                                    ::TerraneError::custom_raised(crate ::DescriptorId(2), error
                                                    .to_string(), crate ::TERRANE_NO_SITE))) } }) }; async move
                                                    { __terrane_raised_err(__terrane_future. await,
                                                    13 /* terrane-site: src/main.trn:43:39-43:92 */) } }).
                                                    await, 13 /* terrane-site: src/main.trn:43:39-43:92 */
                                                )
                                            });
                                        println!(
                                            "{}", terrane_scalar_support::scalar_text(&row_value(record
                                            .as_ref().expect("flow-proven available binding")))
                                        );
                                        {
                                            let __terrane_native_input_0 = native
                                                .as_mut()
                                                .expect("flow-proven available binding");
                                            __terrane_traced_completion!(
                                                __terrane_await({ let __terrane_future = { let
                                                __terrane_call = crate ::__terrane_dependency_unwind(|| <
                                                sqlx_sqlite::SqliteConnection as
                                                sqlx_core::connection::Connection >
                                                ::clear_cached_statements(__terrane_native_input_0));
                                                Box::pin(async move { match crate
                                                ::__terrane_dependency_await_unwind(__terrane_call,
                                                std::convert::identity). await .map_err(| payload | crate
                                                ::__terrane_dependency_panic(payload, "sqlx-sqlite",
                                                "sqlx_sqlite::SqliteConnection::clear_cached_statements")) ?
                                                { Ok(value) => Ok(value), Err(error) => Err(crate
                                                ::TerraneForeignError(crate
                                                ::TerraneError::custom_raised(crate ::DescriptorId(2), error
                                                .to_string(), crate ::TERRANE_NO_SITE))) } }) }; async move
                                                { __terrane_raised_err(__terrane_future. await,
                                                14 /* terrane-site: src/main.trn:45:19-45:50 */) } }).
                                                await, 14 /* terrane-site: src/main.trn:45:19-45:50 */
                                            )
                                        };
                                        println!(
                                            "{}",
                                            terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                                            | -> Result < _, crate ::TerraneForeignError > { { let value
                                            = match
                                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                                            Result < _, crate ::TerraneForeignError > { Ok(<
                                            sqlx_sqlite::SqliteConnection as
                                            sqlx_core::connection::Connection >
                                            ::cached_statements_size(native.as_ref()
                                            .expect("flow-proven available binding"))) })) { Ok(result)
                                            => result ?, Err(payload) => return Err(crate
                                            ::__terrane_dependency_panic(payload, "sqlx-sqlite",
                                            "sqlx_sqlite::SqliteConnection::cached_statements_size")) };
                                            Ok:: < _, crate ::TerraneForeignError >
                                            (terrane_int_support::Int::from_u128(value as u128)) } } (),
                                            15 /* terrane-site: src/main.trn:46:21-46:51 */))
                                        );
                                        println!(
                                            "{}",
                                            terrane_scalar_support::scalar_text(&__terrane_traced_completion!(__terrane_await(read_borrowed(native
                                            .as_mut().expect("flow-proven available binding"))). await,
                                            16 /* terrane-site: src/main.trn:47:26-47:47 */))
                                        );
                                        TerraneCompletion::Normal
                                    }
                                        .await;
                                    match __terrane_try_1 {
                                        TerraneCompletion::Return(value) => {
                                            return TerraneCompletion::Return(value);
                                        }
                                        TerraneCompletion::Break => return TerraneCompletion::Break,
                                        TerraneCompletion::Continue => {
                                            return TerraneCompletion::Continue;
                                        }
                                        TerraneCompletion::Normal => {}
                                        TerraneCompletion::Error(__terrane_error_1) => {
                                            let mut __terrane_handled_1 = false;
                                            if !__terrane_handled_1 {
                                                return TerraneCompletion::Error(__terrane_error_1);
                                            }
                                        }
                                    }
                                    TerraneCompletion::Normal
                                },
                            )
                            .await;
                        let __terrane_cancelled_1 = __terrane_maybe_completion_1
                            .is_none();
                        let mut __terrane_completion_1 = __terrane_maybe_completion_1
                            .unwrap_or(TerraneCompletion::Normal);
                        let __terrane_finally_1: TerraneCompletion<()> = async {
                            {
                                let __terrane_native_input_0 = native
                                    .take()
                                    .expect("flow-proven availability");
                                __terrane_traced_completion!(
                                    __terrane_await({ let __terrane_future = { let
                                    __terrane_call = crate ::__terrane_dependency_unwind(|| <
                                    sqlx_sqlite::SqliteConnection as
                                    sqlx_core::connection::Connection >
                                    ::close(__terrane_native_input_0)); Box::pin(async move {
                                    match crate
                                    ::__terrane_dependency_await_unwind(__terrane_call,
                                    std::convert::identity). await .map_err(| payload | crate
                                    ::__terrane_dependency_panic(payload, "sqlx-sqlite",
                                    "sqlx_sqlite::SqliteConnection::close")) ? { Ok(value) =>
                                    Ok(value), Err(error) => Err(crate
                                    ::TerraneForeignError(crate
                                    ::TerraneError::custom_raised(crate ::DescriptorId(2), error
                                    .to_string(), crate ::TERRANE_NO_SITE))) } }) }; async move
                                    { __terrane_raised_err(__terrane_future. await,
                                    17 /* terrane-site: src/main.trn:49:19-49:32 */) } }).
                                    await, 17 /* terrane-site: src/main.trn:49:19-49:32 */
                                )
                            };
                            TerraneCompletion::Normal
                        }
                            .await;
                        match __terrane_finally_1 {
                            TerraneCompletion::Normal => {}
                            replacement => __terrane_completion_1 = replacement,
                        }
                        if __terrane_cancelled_1
                            && matches!(
                                &__terrane_completion_1, TerraneCompletion::Normal
                            )
                        {
                            __terrane_finish_cancelled_finally(__terrane_finally_guard_1)
                                .await;
                        }
                        __terrane_finally_guard_1.finish();
                        match __terrane_completion_1 {
                            TerraneCompletion::Normal => {}
                            TerraneCompletion::Return(value) => {
                                return TerraneCompletion::Return(value);
                            }
                            TerraneCompletion::Error(error) => {
                                return TerraneCompletion::Error(error);
                            }
                            TerraneCompletion::Break => return TerraneCompletion::Break,
                            TerraneCompletion::Continue => {
                                __terrane_generated_defect(
                                    "non-continuing try produced continue",
                                )
                            }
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
            println!("{}", String::from("closed"));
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
    });
}
