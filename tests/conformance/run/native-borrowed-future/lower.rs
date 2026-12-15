// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
async fn exercise() -> Result<(), TerraneError> {
    let mut builder: Builder;
    let mut result: terrane_int_support::Int;
    builder = __terrane_raised_err(
        terrane_static_trn_4275696c646572_new(),
        0 /* terrane-site: src/main.trn:6:15-6:28 */,
    )?;
    result = {
        let __terrane_native_input_0 = &builder;
        __terrane_traced_err(
            __terrane_await({
                    let __terrane_future = {
                        let __terrane_call = crate::__terrane_dependency_unwind(|| {
                            __terrane_native_input_0.serve()
                        });
                        Box::pin(async move {
                            match crate::__terrane_dependency_await_unwind(
                                    __terrane_call,
                                    std::convert::identity,
                                )
                                .await
                                .map_err(|payload| crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-borrowed-future-witness",
                                    "terrane_borrowed_future_witness::Builder::serve",
                                ))?
                            {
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
                                                    "terrane-borrowed-future-witness",
                                                    "terrane_borrowed_future_witness::Builder::serve"
                                                ),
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
                            1 /* terrane-site: src/main.trn:7:20-7:34 */,
                        )
                    }
                })
                .await,
            1 /* terrane-site: src/main.trn:7:20-7:34 */,
        )?
    };
    println!("{}", terrane_scalar_support::scalar_text(&result));
    {
        let __terrane_arg_0 = __terrane_raised_err(
            terrane_int_support::coerce::<u8>(&terrane_int_support::Int::from(7_i128)),
            2 /* terrane-site: src/main.trn:9:18-9:19 */,
        )?;
        match &mut builder {
            __terrane_receiver => {
                __terrane_raised_err(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| {
                                __terrane_receiver.set(__terrane_arg_0)
                            }),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-borrowed-future-witness",
                            "terrane_borrowed_future_witness::Builder::set",
                        )),
                    3 /* terrane-site: src/main.trn:9:5-9:19 */,
                )?
            }
        }
    };
    result = {
        let __terrane_native_input_0 = &builder;
        __terrane_traced_err(
            __terrane_await({
                    let __terrane_future = {
                        let __terrane_call = crate::__terrane_dependency_unwind(|| {
                            __terrane_native_input_0.serve()
                        });
                        Box::pin(async move {
                            match crate::__terrane_dependency_await_unwind(
                                    __terrane_call,
                                    std::convert::identity,
                                )
                                .await
                                .map_err(|payload| crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-borrowed-future-witness",
                                    "terrane_borrowed_future_witness::Builder::serve",
                                ))?
                            {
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
                                                    "terrane-borrowed-future-witness",
                                                    "terrane_borrowed_future_witness::Builder::serve"
                                                ),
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
                            4 /* terrane-site: src/main.trn:10:20-10:34 */,
                        )
                    }
                })
                .await,
            4 /* terrane-site: src/main.trn:10:20-10:34 */,
        )?
    };
    println!("{}", terrane_scalar_support::scalar_text(&result));
    Ok(())
}
fn present(value: &Option<Builder>) -> bool {
    return value.is_some();
}
pub struct Receiver {
    pub value: Option<Builder>,
}
impl Receiver {
    pub fn terrane_construct(value: Option<Builder>) -> Self {
        let mut __terrane_constructed_value = Self { value: None };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: Option<Builder>) {
        {
            let __terrane_value: Option<Builder> = value;
            self.value = __terrane_value;
        }
    }
    pub fn available(&self) -> bool {
        return present(&self.value);
    }
    pub async fn receive(&mut self) -> Result<(), TerraneError> {
        let value: Option<Builder>;
        println!("{}", terrane_scalar_support::scalar_text(&self.available()));
        value = std::mem::take(&mut self.value);
        println!("{}", terrane_scalar_support::scalar_text(&(&self.value).is_some()));
        if (&value).is_some() {
            {
                let __terrane_native_input_0 = match &value {
                    Some(value) => value,
                    _ => unreachable!("flow-proven storage refinement"),
                };
                __terrane_traced_err(
                    __terrane_await({
                            let __terrane_future = {
                                let __terrane_call = crate::__terrane_dependency_unwind(|| {
                                    __terrane_native_input_0.reject()
                                });
                                Box::pin(async move {
                                    match crate::__terrane_dependency_await_unwind(
                                            __terrane_call,
                                            std::convert::identity,
                                        )
                                        .await
                                        .map_err(|payload| crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-borrowed-future-witness",
                                            "terrane_borrowed_future_witness::Builder::reject",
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
                                    5 /* terrane-site: src/main.trn:27:19-27:32 */,
                                )
                            }
                        })
                        .await,
                    5 /* terrane-site: src/main.trn:27:19-27:32 */,
                )?
            };
        }
        return Ok(());
    }
    pub async fn __terrane_shared_async_receive(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) -> Result<(), TerraneError> {
        let value: Option<Builder>;
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_call_result =
            __terrane_shared_handle.lock().expect("shared async receiver lock poisoned")
            .available(); __terrane_call_result })
        );
        value = std::mem::take(
            &mut __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned")
                .value,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&(&__terrane_shared_handle.lock()
            .expect("shared async receiver lock poisoned").value).is_some())
        );
        if (&value).is_some() {
            {
                let __terrane_native_input_0 = match &value {
                    Some(value) => value,
                    _ => unreachable!("flow-proven storage refinement"),
                };
                __terrane_traced_err(
                    __terrane_await({
                            let __terrane_future = {
                                let __terrane_call = crate::__terrane_dependency_unwind(|| {
                                    __terrane_native_input_0.reject()
                                });
                                Box::pin(async move {
                                    match crate::__terrane_dependency_await_unwind(
                                            __terrane_call,
                                            std::convert::identity,
                                        )
                                        .await
                                        .map_err(|payload| crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-borrowed-future-witness",
                                            "terrane_borrowed_future_witness::Builder::reject",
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
                                    5 /* terrane-site: src/main.trn:27:19-27:32 */,
                                )
                            }
                        })
                        .await,
                    5 /* terrane-site: src/main.trn:27:19-27:32 */,
                )?
            };
        }
        return Ok(());
    }
}
async fn rejected(value: Option<Builder>) -> Result<(), TerraneError> {
    let mut session: Receiver;
    session = Receiver::terrane_construct(value);
    __terrane_traced_err(
        __terrane_await(session.receive()).await,
        6 /* terrane-site: src/main.trn:32:11-32:27 */,
    )?;
    return Ok(());
}
async fn rejected_free(__trn_5f76616c7565: Option<Builder>) -> Result<(), TerraneError> {
    let _ = &__trn_5f76616c7565;
    __terrane_traced_err(
        __terrane_await({
                let __terrane_future = reject_free();
                async move {
                    __terrane_raised_err(
                        __terrane_future.await,
                        7 /* terrane-site: src/main.trn:36:11-36:23 */,
                    )
                }
            })
            .await,
        7 /* terrane-site: src/main.trn:36:11-36:23 */,
    )?;
    return Ok(());
}
async fn invoke(
    handler: std::sync::Arc<
        dyn Fn(
            Option<Builder>,
        ) -> std::pin::Pin<
                Box<dyn Future<Output = Result<(), TerraneError>> + Send>,
            > + Send + Sync,
    >,
) -> Result<(), TerraneError> {
    __terrane_traced_err(
        __terrane_await(
                handler(
                    Some(
                        __terrane_raised_err(
                            terrane_static_trn_4275696c646572_new(),
                            8 /* terrane-site: src/main.trn:40:21-40:34 */,
                        )?,
                    ),
                ),
            )
            .await,
        9 /* terrane-site: src/main.trn:40:11-40:35 */,
    )?;
    return Ok(());
}
fn describe(value: TerraneError) -> String {
    return value.message().to_owned();
}
fn main() {
    __terrane_run(async move {
        __terrane_group_frame(async move {
                let named: String;
                let group: TerraneTaskGroup<()>;
                let outcomes: terrane_collection_support::List<TerraneTaskOutcome<()>>;
                let wrapped: terrane_borrowed_future_witness::Envelope<bool>;
                let handler: std::sync::Arc<
                    dyn Fn(
                        Option<Builder>,
                    ) -> std::pin::Pin<
                            Box<dyn Future<Output = Result<(), TerraneError>> + Send>,
                        > + Send + Sync,
                >;
                let mut error: Option<TerraneError> = None;
                let mut discarded: Builder;
                let advanced: terrane_int_support::Int;
                let mut local: Option<Builder> = None;
                let mut local_result: Option<terrane_int_support::Int> = None;
                let mut counter: Option<Builder> = None;
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_shared_argument_0 = "borrowed\nλ";
                    __terrane_traced(__terrane_await({ let __terrane_future =
                    read_literal_later(__terrane_shared_argument_0); async move {
                    __terrane_raised_err(__terrane_future. await, 10 /* terrane-site: src/main.trn:47:19-47:52 */) } }). await, 10 /* terrane-site: src/main.trn:47:19-47:52 */) })
                );
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_native_input_0 =
                    __terrane_raised(terrane_static_trn_4f7074696f6e73_new(),
                    11 /* terrane-site: src/main.trn:48:14-48:27 */);
                    __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { {
                    let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok(__terrane_native_input_0
                    .with_label("generic\nλ")) })) { Ok(result) => result ?,
                    Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-future-witness",
                    "terrane_borrowed_future_witness::Options::with_label")) }; Ok:: < _,
                    crate ::TerraneForeignError > (value) } } (), 12 /* terrane-site: src/main.trn:48:13-48:53 */) })
                );
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_native_input_0 =
                    __terrane_raised(terrane_static_trn_4f7074696f6e73_new(),
                    13 /* terrane-site: src/main.trn:49:14-49:27 */);
                    __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { {
                    let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok(__terrane_native_input_0
                    .with_borrowed_label("direct escaped\tvalue")) })) { Ok(result) =>
                    result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-future-witness",
                    "terrane_borrowed_future_witness::Options::with_borrowed_label")) };
                    Ok:: < _, crate ::TerraneForeignError > (value) } } (),
                    14 /* terrane-site: src/main.trn:49:13-49:73 */) })
                );
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_native_input_0 =
                    __terrane_raised(terrane_static_trn_4f7074696f6e73_new(),
                    15 /* terrane-site: src/main.trn:50:14-50:27 */); let
                    __terrane_conversion_input_0 = String::from("owned parameter");
                    __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { {
                    let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok(__terrane_native_input_0
                    .with_owned_label(__terrane_conversion_input_0)) })) { Ok(result) =>
                    result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-future-witness",
                    "terrane_borrowed_future_witness::Options::with_owned_label")) };
                    Ok:: < _, crate ::TerraneForeignError > (value) } } (),
                    16 /* terrane-site: src/main.trn:50:13-50:64 */) })
                );
                named = String::from("named value survives");
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_native_input_0 =
                    __terrane_raised(terrane_static_trn_4f7074696f6e73_new(),
                    17 /* terrane-site: src/main.trn:52:14-52:27 */);
                    __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { {
                    let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok(__terrane_native_input_0
                    .with_label(&named)) })) { Ok(result) => result ?, Err(payload) =>
                    return Err(crate ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-future-witness",
                    "terrane_borrowed_future_witness::Options::with_label")) }; Ok:: < _,
                    crate ::TerraneForeignError > (value) } } (), 18 /* terrane-site: src/main.trn:52:13-52:46 */) })
                );
                println!("{}", terrane_scalar_support::scalar_text(&named));
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_shared_argument_0 = String::from("owned async value");
                    __terrane_traced(__terrane_await({ let __terrane_future =
                    read_owned_later(__terrane_shared_argument_0); async move {
                    __terrane_raised_err(__terrane_future. await, 19 /* terrane-site: src/main.trn:54:19-54:56 */) } }). await, 19 /* terrane-site: src/main.trn:54:19-54:56 */) })
                );
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_shared_argument_0 = "grouped alias λ";
                    __terrane_traced(__terrane_await({ let __terrane_future =
                    read_alias_later(__terrane_shared_argument_0); async move {
                    __terrane_raised_err(__terrane_future. await, 20 /* terrane-site: src/main.trn:55:19-55:56 */) } }). await, 20 /* terrane-site: src/main.trn:55:19-55:56 */) })
                );
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_native_input_0 =
                    __terrane_raised(terrane_static_trn_4f7074696f6e73_new(),
                    21 /* terrane-site: src/main.trn:56:14-56:27 */);
                    __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { {
                    let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok(__terrane_native_input_0
                    .with_string_ref(&String::from("owned String borrow"))) })) {
                    Ok(result) => result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-future-witness",
                    "terrane_borrowed_future_witness::Options::with_string_ref")) }; Ok::
                    < _, crate ::TerraneForeignError > (value) } } (),
                    22 /* terrane-site: src/main.trn:56:13-56:67 */) })
                );
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_native_input_0 = __terrane_raised(| | -> Result < _, crate
                    ::TerraneForeignError > { { let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > {
                    Ok(terrane_borrowed_future_witness::literal_query("query graph λ"))
                    })) { Ok(result) => result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-future-witness",
                    "terrane_borrowed_future_witness::literal_query")) }; Ok:: < _, crate
                    ::TerraneForeignError > (value) } } (), 23 /* terrane-site: src/main.trn:57:20-57:52 */); __terrane_traced(__terrane_await({ let
                    __terrane_future = { let __terrane_call = crate
                    ::__terrane_dependency_unwind(| | __terrane_native_input_0.fetch());
                    Box::pin(async move { { let value = crate
                    ::__terrane_dependency_await_unwind(__terrane_call,
                    std::convert::identity). await .map_err(| payload | crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-future-witness",
                    "terrane_borrowed_future_witness::TextQuery::fetch")) ?; Ok:: < _,
                    crate ::TerraneForeignError > (value) } }) }; async move {
                    __terrane_raised_err(__terrane_future. await, 24 /* terrane-site: src/main.trn:57:19-57:60 */) } }). await, 24 /* terrane-site: src/main.trn:57:19-57:60 */) })
                );
                group = TerraneTaskGroup::<()>::new();
                {
                    let __terrane_child = {
                        let __terrane_scope = group.scope();
                        let __terrane_cancel = __terrane_scope.cancellation();
                        let __terrane_deadline = __terrane_scope.deadline.clone();
                        let __terrane_spawned_task = exercise();
                        TerraneScopedTask::spawn(async move {
                            match __terrane_cancellable(
                                    __terrane_spawned_task,
                                    __terrane_cancel,
                                    __terrane_deadline,
                                )
                                .await
                            {
                                Some(Ok(value)) => TerraneTaskResult::Completed(value),
                                Some(Err(error)) => {
                                    __terrane_scope.cancel();
                                    TerraneTaskResult::Failed(error)
                                }
                                None => TerraneTaskResult::Cancelled,
                            }
                        })
                    };
                    group.spawn(__terrane_child);
                };
                outcomes = __terrane_await(std::boxed::Box::pin(group.prepare_drain()))
                    .await;
                wrapped = {
                    let __terrane_conversion_input_0 = true;
                    __terrane_raised(
                        terrane_static_trn_456e76656c6f7065_new::<
                            bool,
                        >(__terrane_conversion_input_0),
                        26 /* terrane-site: src/main.trn:61:32-61:61 */,
                    )
                };
                println!(
                    "{}{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | ->
                    Result < _, crate ::TerraneForeignError > { { let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok(wrapped.into_value()) })) {
                    Ok(result) => result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-future-witness",
                    "terrane_borrowed_future_witness::Envelope::into_value")) }; Ok:: <
                    _, crate ::TerraneForeignError > (value) } } (),
                    27 /* terrane-site: src/main.trn:62:13-62:32 */)),
                    terrane_scalar_support::scalar_text(&{ let __terrane_index =
                    __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                    28 /* terrane-site: src/main.trn:62:44-62:45 */);
                    __terrane_raised(outcomes.get_or_error(__terrane_index),
                    29 /* terrane-site: src/main.trn:62:35-62:46 */) } .completed)
                );
                handler = std::sync::Arc::new(move |
                    argument_0: Option<Builder>,
                | -> std::pin::Pin<Box<dyn Future<Output = _> + Send>> {
                    Box::pin(rejected(argument_0))
                });
                let __terrane_completion_0: TerraneCompletion<()> = async {
                    let __terrane_try_0: TerraneCompletion<()> = async {
                        __terrane_traced_completion!(
                            __terrane_await(invoke(handler.clone())). await,
                            30 /* terrane-site: src/main.trn:65:15-65:30 */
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
                                    == TerraneErrorKind::Custom(DescriptorId(2))
                            {
                                __terrane_handled_0 = true;
                                let _ = error.insert(__terrane_error_0.clone());
                                println!("{}", String::from("caught method error"));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&describe(error
                                    .take().expect("flow-proven availability")))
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
                let __terrane_completion_1: TerraneCompletion<()> = async {
                    let __terrane_try_1: TerraneCompletion<()> = async {
                        __terrane_traced_completion!(
                            __terrane_await(invoke(std::sync::Arc::new(move | argument_0
                            : Option < Builder >| -> std::pin::Pin < Box < dyn Future <
                            Output = _ > + Send >> { Box::pin(rejected_free(argument_0))
                            }))). await, 31 /* terrane-site: src/main.trn:70:15-70:36 */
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
                            if !__terrane_handled_1 {
                                __terrane_handled_1 = true;
                                println!("{}", String::from("caught function error"));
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
                discarded = __terrane_raised(
                    terrane_static_trn_4275696c646572_new(),
                    32 /* terrane-site: src/main.trn:73:17-73:30 */,
                );
                {
                    let _: terrane_int_support::Int = {
                        let __terrane_native_input_0 = &mut discarded;
                        __terrane_traced(
                            __terrane_await({
                                    let __terrane_future = {
                                        let __terrane_call = crate::__terrane_dependency_unwind(|| {
                                            __terrane_native_input_0.advance()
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
                                                        "terrane-borrowed-future-witness",
                                                        "terrane_borrowed_future_witness::Builder::advance",
                                                    ))?;
                                                Ok::<
                                                    _,
                                                    crate::TerraneForeignError,
                                                >(terrane_int_support::Int::from_u128(value as u128))
                                            }
                                        })
                                    };
                                    async move {
                                        __terrane_raised_err(
                                            __terrane_future.await,
                                            33 /* terrane-site: src/main.trn:74:15-74:33 */,
                                        )
                                    }
                                })
                                .await,
                            33 /* terrane-site: src/main.trn:74:15-74:33 */,
                        )
                    };
                }
                advanced = {
                    let __terrane_native_input_0 = &discarded;
                    __terrane_traced(
                        __terrane_await({
                                let __terrane_future = {
                                    let __terrane_call = crate::__terrane_dependency_unwind(|| {
                                        __terrane_native_input_0.serve()
                                    });
                                    Box::pin(async move {
                                        match crate::__terrane_dependency_await_unwind(
                                                __terrane_call,
                                                std::convert::identity,
                                            )
                                            .await
                                            .map_err(|payload| crate::__terrane_dependency_panic(
                                                payload,
                                                "terrane-borrowed-future-witness",
                                                "terrane_borrowed_future_witness::Builder::serve",
                                            ))?
                                        {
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
                                                                "terrane-borrowed-future-witness",
                                                                "terrane_borrowed_future_witness::Builder::serve"
                                                            ),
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
                                        34 /* terrane-site: src/main.trn:75:22-75:38 */,
                                    )
                                }
                            })
                            .await,
                        34 /* terrane-site: src/main.trn:75:22-75:38 */,
                    )
                };
                println!("{}", terrane_scalar_support::scalar_text(&advanced));
                let __terrane_completion_2: TerraneCompletion<()> = async {
                    let __terrane_try_2: TerraneCompletion<()> = async {
                        {
                            let _: terrane_int_support::Int = {
                                let __terrane_native_input_0 = &discarded;
                                __terrane_traced_completion!(
                                    __terrane_await({ let __terrane_future = { let
                                    __terrane_call = crate ::__terrane_dependency_unwind(| |
                                    __terrane_native_input_0.reject_value()); Box::pin(async
                                    move { match crate
                                    ::__terrane_dependency_await_unwind(__terrane_call,
                                    std::convert::identity). await .map_err(| payload | crate
                                    ::__terrane_dependency_panic(payload,
                                    "terrane-borrowed-future-witness",
                                    "terrane_borrowed_future_witness::Builder::reject_value")) ?
                                    { Ok(value) => Ok(terrane_int_support::Int::from_u128(value
                                    as u128)), Err(error) => Err(crate
                                    ::TerraneForeignError(crate
                                    ::TerraneError::custom_raised(crate ::DescriptorId(2), error
                                    .to_string(), crate ::TERRANE_NO_SITE))) } }) }; async move
                                    { __terrane_raised_err(__terrane_future. await,
                                    35 /* terrane-site: src/main.trn:78:19-78:42 */) } }).
                                    await, 35 /* terrane-site: src/main.trn:78:19-78:42 */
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
                                    == TerraneErrorKind::Custom(DescriptorId(2))
                            {
                                __terrane_handled_2 = true;
                                println!("{}", String::from("discard rejected"));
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
                        let _ = local
                            .insert(
                                __terrane_raised_completion!(
                                    terrane_static_trn_4275696c646572_new(),
                                    36 /* terrane-site: src/main.trn:82:17-82:30 */
                                ),
                            );
                        let _ = local_result
                            .insert({
                                let __terrane_native_input_0 = local
                                    .as_ref()
                                    .expect("flow-proven available binding");
                                __terrane_traced_completion!(
                                    __terrane_await({ let __terrane_future = { let
                                    __terrane_call = crate ::__terrane_dependency_unwind(| |
                                    __terrane_native_input_0.serve()); Box::pin(async move {
                                    match crate
                                    ::__terrane_dependency_await_unwind(__terrane_call,
                                    std::convert::identity). await .map_err(| payload | crate
                                    ::__terrane_dependency_panic(payload,
                                    "terrane-borrowed-future-witness",
                                    "terrane_borrowed_future_witness::Builder::serve")) ? {
                                    Ok(value) => Ok(terrane_int_support::Int::from_u128(value as
                                    u128)), Err(error) => Err(crate ::TerraneForeignError(crate
                                    ::TerraneError::custom_raised(crate
                                    ::TERRANE_DEPENDENCY_ERROR,
                                    format!("Rust dependency `{}` member `{}` failed: {error}",
                                    "terrane-borrowed-future-witness",
                                    "terrane_borrowed_future_witness::Builder::serve"), crate
                                    ::TERRANE_NO_SITE))) } }) }; async move {
                                    __terrane_raised_err(__terrane_future. await,
                                    37 /* terrane-site: src/main.trn:83:30-83:42 */) } }).
                                    await, 37 /* terrane-site: src/main.trn:83:30-83:42 */
                                )
                            });
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&local_result
                            .as_ref().expect("flow-proven available binding"))
                        );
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
                            if !__terrane_handled_3 {
                                __terrane_handled_3 = true;
                                println!("{}", String::from("unexpected local failure"));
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
                let mut __terrane_finally_guard_4 = __terrane_finally_guard();
                let __terrane_maybe_completion_4: Option<TerraneCompletion<()>> = __terrane_cancel_operation(
                        &__terrane_finally_guard_4,
                        async {
                            let __terrane_try_4: TerraneCompletion<()> = async {
                                let _ = counter
                                    .insert(
                                        __terrane_raised_completion!(
                                            terrane_static_trn_4275696c646572_new(),
                                            38 /* terrane-site: src/main.trn:88:19-88:32 */
                                        ),
                                    );
                                {
                                    let _: terrane_int_support::Int = {
                                        let __terrane_native_input_0 = counter
                                            .as_mut()
                                            .expect("flow-proven available binding");
                                        __terrane_traced_completion!(
                                            __terrane_await({ let __terrane_future = { let
                                            __terrane_call = crate ::__terrane_dependency_unwind(| |
                                            __terrane_native_input_0.advance()); Box::pin(async move { {
                                            let value = crate
                                            ::__terrane_dependency_await_unwind(__terrane_call,
                                            std::convert::identity). await .map_err(| payload | crate
                                            ::__terrane_dependency_panic(payload,
                                            "terrane-borrowed-future-witness",
                                            "terrane_borrowed_future_witness::Builder::advance")) ?;
                                            Ok:: < _, crate ::TerraneForeignError >
                                            (terrane_int_support::Int::from_u128(value as u128)) } }) };
                                            async move { __terrane_raised_err(__terrane_future. await,
                                            39 /* terrane-site: src/main.trn:89:19-89:37 */) } }).
                                            await, 39 /* terrane-site: src/main.trn:89:19-89:37 */
                                        )
                                    };
                                }
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&{ let
                                    __terrane_native_input_0 = counter.as_ref()
                                    .expect("flow-proven available binding");
                                    __terrane_traced_completion!(__terrane_await({ let
                                    __terrane_future = { let __terrane_call = crate
                                    ::__terrane_dependency_unwind(| | __terrane_native_input_0
                                    .serve()); Box::pin(async move { match crate
                                    ::__terrane_dependency_await_unwind(__terrane_call,
                                    std::convert::identity). await .map_err(| payload | crate
                                    ::__terrane_dependency_panic(payload,
                                    "terrane-borrowed-future-witness",
                                    "terrane_borrowed_future_witness::Builder::serve")) ? {
                                    Ok(value) => Ok(terrane_int_support::Int::from_u128(value as
                                    u128)), Err(error) => Err(crate ::TerraneForeignError(crate
                                    ::TerraneError::custom_raised(crate
                                    ::TERRANE_DEPENDENCY_ERROR,
                                    format!("Rust dependency `{}` member `{}` failed: {error}",
                                    "terrane-borrowed-future-witness",
                                    "terrane_borrowed_future_witness::Builder::serve"), crate
                                    ::TERRANE_NO_SITE))) } }) }; async move {
                                    __terrane_raised_err(__terrane_future. await,
                                    40 /* terrane-site: src/main.trn:90:22-90:36 */) } }).
                                    await, 40 /* terrane-site: src/main.trn:90:22-90:36 */)
                                    })
                                );
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&{ let
                                    __terrane_native_input_0 = &mut
                                    __terrane_raised_completion!(terrane_static_trn_4275696c646572_new(),
                                    41 /* terrane-site: src/main.trn:91:23-91:36 */);
                                    __terrane_traced_completion!(__terrane_await({ let
                                    __terrane_future = { let __terrane_call = crate
                                    ::__terrane_dependency_unwind(| | __terrane_native_input_0
                                    .advance()); Box::pin(async move { { let value = crate
                                    ::__terrane_dependency_await_unwind(__terrane_call,
                                    std::convert::identity). await .map_err(| payload | crate
                                    ::__terrane_dependency_panic(payload,
                                    "terrane-borrowed-future-witness",
                                    "terrane_borrowed_future_witness::Builder::advance")) ?;
                                    Ok:: < _, crate ::TerraneForeignError >
                                    (terrane_int_support::Int::from_u128(value as u128)) } }) };
                                    async move { __terrane_raised_err(__terrane_future. await,
                                    42 /* terrane-site: src/main.trn:91:22-91:46 */) } }).
                                    await, 42 /* terrane-site: src/main.trn:91:22-91:46 */)
                                    })
                                );
                                TerraneCompletion::Normal
                            }
                                .await;
                            match __terrane_try_4 {
                                TerraneCompletion::Return(value) => {
                                    return TerraneCompletion::Return(value);
                                }
                                TerraneCompletion::Break => return TerraneCompletion::Break,
                                TerraneCompletion::Continue => {
                                    return TerraneCompletion::Continue;
                                }
                                TerraneCompletion::Normal => {}
                                TerraneCompletion::Error(__terrane_error_4) => {
                                    let mut __terrane_handled_4 = false;
                                    if !__terrane_handled_4 {
                                        return TerraneCompletion::Error(__terrane_error_4);
                                    }
                                }
                            }
                            TerraneCompletion::Normal
                        },
                    )
                    .await;
                let __terrane_cancelled_4 = __terrane_maybe_completion_4.is_none();
                let mut __terrane_completion_4 = __terrane_maybe_completion_4
                    .unwrap_or(TerraneCompletion::Normal);
                let __terrane_finally_4: TerraneCompletion<()> = (|| {
                    println!("{}", String::from("counter finished"));
                    TerraneCompletion::Normal
                })();
                match __terrane_finally_4 {
                    TerraneCompletion::Normal => {}
                    replacement => __terrane_completion_4 = replacement,
                }
                if __terrane_cancelled_4
                    && matches!(&__terrane_completion_4, TerraneCompletion::Normal)
                {
                    __terrane_finish_cancelled_finally(__terrane_finally_guard_4).await;
                }
                __terrane_finally_guard_4.finish();
                match __terrane_completion_4 {
                    TerraneCompletion::Normal => {}
                    TerraneCompletion::Return(value) => return value,
                    TerraneCompletion::Error(error) => __terrane_uncaught(error),
                    TerraneCompletion::Break | TerraneCompletion::Continue => {
                        __terrane_generated_defect("loop control escaped a non-loop try")
                    }
                }
            })
            .await
    });
}
