// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF0S691<A0, A1> {
    Arm0(A0),
    Arm1(A1),
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF0S1642<A0, A1, A2> {
    Arm0(A0),
    Arm1(A1),
    Arm2(A2),
}
async fn left<'loan_arg0: 'loan_result, 'loan_result>(
    a: &'loan_arg0 String,
    b: &String,
    c: &String,
    spare: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&b, &c, &spare);
    return terrane_collection_support::List::<&String>::new(vec![a]);
}
async fn middle<'loan_arg1: 'loan_result, 'loan_result>(
    a: &String,
    b: &'loan_arg1 String,
    c: &String,
    spare: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&a, &c, &spare);
    return terrane_collection_support::List::<&String>::new(vec![b]);
}
async fn right<'loan_arg2: 'loan_result, 'loan_result>(
    a: &String,
    b: &String,
    c: &'loan_arg2 String,
    spare: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&a, &b, &spare);
    return terrane_collection_support::List::<&String>::new(vec![c]);
}
#[derive(Clone)]
pub struct Rack {
    pub callback: std::sync::Arc<
        dyn for<'loan> Fn(
            &'loan String,
            &'loan String,
            &'loan String,
            &'loan String,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = terrane_collection_support::List<&'loan String>,
                    > + 'loan,
                >,
            > + Send + Sync,
    >,
}
impl Rack {
    pub fn terrane_construct() -> Self {
        Self {
            callback: {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'loan> Fn(
                        &'loan String,
                        &'loan String,
                        &'loan String,
                        &'loan String,
                    ) -> std::pin::Pin<
                            Box<
                                dyn Future<
                                    Output = terrane_collection_support::List<&'loan String>,
                                > + 'loan,
                            >,
                        > + Send + Sync,
                > = std::sync::Arc::new(move |
                    argument_0,
                    argument_1,
                    argument_2,
                    argument_3|
                { Box::pin(left(argument_0, argument_1, argument_2, argument_3)) as _ });
                __terrane_callable
            },
        }
    }
}
fn choose(
    alternate: bool,
) -> std::sync::Arc<
    dyn for<'loan> Fn(
        &'loan String,
        &'loan String,
        &'loan String,
        &'loan String,
    ) -> std::pin::Pin<
            Box<
                dyn Future<
                    Output = terrane_collection_support::List<&'loan String>,
                > + 'loan,
            >,
        > + Send + Sync,
> {
    let mut callback: TerraneUnionF0S691<
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'run String,
                &'run String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'run String,
                &'run String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    callback = TerraneUnionF0S691::Arm0({
        let __terrane_callable: std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'run String,
                &'run String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, argument_3, _| {
            Box::pin(left(argument_0, argument_1, argument_2, argument_3)) as _
        });
        __terrane_callable
    });
    if alternate {
        callback = TerraneUnionF0S691::Arm1({
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'run String,
                    &'run String,
                    &'loan String,
                    &'run String,
                    std::marker::PhantomData<(&'run &'loan (),)>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                _|
            { Box::pin(right(argument_0, argument_1, argument_2, argument_3)) as _ });
            __terrane_callable
        });
    }
    return {
        let callable = match &callback {
            TerraneUnionF0S691::Arm0(callable) => {
                let callable = callable.clone();
                {
                    let __terrane_callable: std::sync::Arc<
                        dyn for<'run, 'loan> Fn(
                            &'loan String,
                            &'run String,
                            &'loan String,
                            &'run String,
                            std::marker::PhantomData<(&'run &'loan (),)>,
                        ) -> std::pin::Pin<
                                Box<
                                    dyn Future<
                                        Output = terrane_collection_support::List<&'loan String>,
                                    > + 'run,
                                >,
                            > + Send + Sync,
                    > = std::sync::Arc::new(move |
                        argument_0,
                        argument_1,
                        argument_2,
                        argument_3,
                        _|
                    {
                        callable(
                            argument_0,
                            argument_1,
                            argument_2,
                            argument_3,
                            std::marker::PhantomData,
                        )
                    });
                    __terrane_callable
                }
            }
            TerraneUnionF0S691::Arm1(callable) => {
                let callable = callable.clone();
                {
                    let __terrane_callable: std::sync::Arc<
                        dyn for<'run, 'loan> Fn(
                            &'loan String,
                            &'run String,
                            &'loan String,
                            &'run String,
                            std::marker::PhantomData<(&'run &'loan (),)>,
                        ) -> std::pin::Pin<
                                Box<
                                    dyn Future<
                                        Output = terrane_collection_support::List<&'loan String>,
                                    > + 'run,
                                >,
                            > + Send + Sync,
                    > = std::sync::Arc::new(move |
                        argument_0,
                        argument_1,
                        argument_2,
                        argument_3,
                        _|
                    {
                        callable(
                            argument_0,
                            argument_1,
                            argument_2,
                            argument_3,
                            std::marker::PhantomData,
                        )
                    });
                    __terrane_callable
                }
            }
        };
        {
            let __terrane_callable: std::sync::Arc<
                dyn for<'loan> Fn(
                    &'loan String,
                    &'loan String,
                    &'loan String,
                    &'loan String,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'loan,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |
                argument_0,
                argument_1,
                argument_2,
                argument_3|
            {
                callable(
                    argument_0,
                    argument_1,
                    argument_2,
                    argument_3,
                    std::marker::PhantomData,
                )
            });
            __terrane_callable
        }
    };
}
async fn invoke<
    'loan_arg1: 'loan_result,
    'loan_arg2: 'loan_result,
    'loan_arg3: 'loan_result,
    'loan_arg4: 'loan_result,
    'loan_result,
>(
    callback: std::sync::Arc<
        dyn for<'loan> Fn(
            &'loan String,
            &'loan String,
            &'loan String,
            &'loan String,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = terrane_collection_support::List<&'loan String>,
                    > + 'loan,
                >,
            > + Send + Sync,
    >,
    a: &'loan_arg1 String,
    b: &'loan_arg2 String,
    c: &'loan_arg3 String,
    d: &'loan_arg4 String,
) -> terrane_collection_support::List<&'loan_result String> {
    return __terrane_await(callback(a, b, c, d)).await;
}
async fn sequences(index: terrane_int_support::Int) {
    let a: String;
    let b: String;
    let c: String;
    let spare: String;
    let mut callbacks: terrane_collection_support::List<
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let get: std::sync::Arc<
        dyn for<'run, 'loan> Fn(
            &'loan String,
            &'loan String,
            &'loan String,
            &'run String,
            std::marker::PhantomData<(&'run &'loan (),)>,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = terrane_collection_support::List<&'loan String>,
                    > + 'run,
                >,
            > + Send + Sync,
    >;
    let indexed: std::sync::Arc<
        dyn for<'run, 'loan> Fn(
            &'loan String,
            &'loan String,
            &'loan String,
            &'run String,
            std::marker::PhantomData<(&'run &'loan (),)>,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = terrane_collection_support::List<&'loan String>,
                    > + 'run,
                >,
            > + Send + Sync,
    >;
    let removed: std::sync::Arc<
        dyn for<'run, 'loan> Fn(
            &'loan String,
            &'loan String,
            &'loan String,
            &'run String,
            std::marker::PhantomData<(&'run &'loan (),)>,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = terrane_collection_support::List<&'loan String>,
                    > + 'run,
                >,
            > + Send + Sync,
    >;
    let from_get: terrane_collection_support::List<&String>;
    let from_index: terrane_collection_support::List<&String>;
    let from_remove: terrane_collection_support::List<&String>;
    let moved: String;
    a = String::from("a");
    b = String::from("b");
    c = String::from("c");
    spare = String::from("spare");
    callbacks = terrane_collection_support::List::<
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >::new(
        vec![
            { let __terrane_callable : std::sync::Arc < dyn for <'run, 'loan > Fn(&'loan
            String, &'loan String, &'loan String, &'run String, std::marker::PhantomData
            < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List <&'loan String >> + 'run >> + Send + Sync >
            = std::sync::Arc::new(move | argument_0, argument_1, argument_2, argument_3,
            _ | { Box::pin(left(argument_0, argument_1, argument_2, argument_3)) as _ });
            __terrane_callable }, { let __terrane_callable : std::sync::Arc < dyn for
            <'run, 'loan > Fn(&'loan String, &'loan String, &'loan String, &'run String,
            std::marker::PhantomData < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn
            Future < Output = terrane_collection_support::List <&'loan String >> + 'run
            >> + Send + Sync > = std::sync::Arc::new(move | argument_0, argument_1,
            argument_2, argument_3, _ | { Box::pin(middle(argument_0, argument_1,
            argument_2, argument_3)) as _ }); __terrane_callable }
        ],
    );
    {
        let __terrane_collection_argument_0 = {
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'loan String,
                    &'loan String,
                    &'loan String,
                    &'run String,
                    std::marker::PhantomData<(&'run &'loan (),)>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                _|
            { Box::pin(right(argument_0, argument_1, argument_2, argument_3)) as _ });
            __terrane_callable
        };
        callbacks.append(__terrane_collection_argument_0);
    };
    get = {
        let __terrane_result = {
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(&index.clone()),
                0 /* terrane-site: case.trn:33:11-33:31 */,
            );
            __terrane_raised(
                callbacks.get_or_error(__terrane_index),
                0 /* terrane-site: case.trn:33:11-33:31 */,
            )
        };
        __terrane_result
    };
    indexed = {
        let __terrane_index = __terrane_raised(
            terrane_collection_support::index_from_int(&index.clone()),
            1 /* terrane-site: case.trn:34:25-34:30 */,
        );
        __terrane_raised(
            callbacks.get_or_error(__terrane_index),
            2 /* terrane-site: case.trn:34:15-34:31 */,
        )
    };
    {
        let __terrane_collection_argument_0 = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            3 /* terrane-site: case.trn:35:5-35:28 */,
        );
        let __terrane_collection_argument_1 = {
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'loan String,
                    &'loan String,
                    &'loan String,
                    &'run String,
                    std::marker::PhantomData<(&'run &'loan (),)>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                _|
            { Box::pin(right(argument_0, argument_1, argument_2, argument_3)) as _ });
            __terrane_callable
        };
        __terrane_raised(
            callbacks
                .set(__terrane_collection_argument_0, __terrane_collection_argument_1),
            3 /* terrane-site: case.trn:35:5-35:28 */,
        );
    };
    {
        let __terrane_index = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(1_i128),
            ),
            4 /* terrane-site: case.trn:36:5-36:25 */,
        );
        let __terrane_value = {
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'loan String,
                    &'loan String,
                    &'loan String,
                    &'run String,
                    std::marker::PhantomData<(&'run &'loan (),)>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                _|
            { Box::pin(right(argument_0, argument_1, argument_2, argument_3)) as _ });
            __terrane_callable
        };
        let _ = __terrane_raised(
            callbacks.set(__terrane_index, __terrane_value),
            4 /* terrane-site: case.trn:36:5-36:25 */,
        );
    }
    removed = {
        let __terrane_result = {
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(1_i128),
                ),
                5 /* terrane-site: case.trn:37:15-37:34 */,
            );
            __terrane_raised(
                callbacks.remove(__terrane_index),
                5 /* terrane-site: case.trn:37:15-37:34 */,
            )
        };
        __terrane_result
    };
    from_get = __terrane_await(get(&a, &b, &c, &spare, std::marker::PhantomData)).await;
    from_index = __terrane_await(indexed(&a, &b, &c, &spare, std::marker::PhantomData))
        .await;
    from_remove = __terrane_await(removed(&a, &b, &c, &spare, std::marker::PhantomData))
        .await;
    moved = spare;
    println!(
        "{}{}{}{}{}", terrane_scalar_support::scalar_text(&moved), String::from(":"),
        terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        6 /* terrane-site: case.trn:42:33-42:34 */); __terrane_raised(from_get
        .get_or_error(__terrane_index), 7 /* terrane-site: case.trn:42:24-42:35 */)
        }), terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        8 /* terrane-site: case.trn:42:48-42:49 */); __terrane_raised(from_index
        .get_or_error(__terrane_index), 9 /* terrane-site: case.trn:42:37-42:50 */)
        }), terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        10 /* terrane-site: case.trn:42:64-42:65 */); __terrane_raised(from_remove
        .get_or_error(__terrane_index), 11 /* terrane-site: case.trn:42:52-42:66 */)
        })
    );
}
async fn stored_join(index: terrane_int_support::Int) {
    let a: String;
    let b: String;
    let c: String;
    let spare: String;
    let mut callback: TerraneUnionF0S1642<
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'run String,
                &'run String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'run String,
                &'loan String,
                &'run String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'run String,
                &'run String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let alias: std::sync::Arc<
        dyn for<'run, 'loan> Fn(
            &'loan String,
            &'loan String,
            &'loan String,
            &'run String,
            std::marker::PhantomData<(&'run &'loan (),)>,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = terrane_collection_support::List<&'loan String>,
                    > + 'run,
                >,
            > + Send + Sync,
    >;
    let callbacks: terrane_collection_support::List<
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let pair: terrane_collection_support::Tuple<
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let mapped: terrane_collection_support::Map<
        String,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let unordered: terrane_collection_support::UnorderedMap<
        String,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let from_list: terrane_collection_support::List<&String>;
    let from_tuple: terrane_collection_support::List<&String>;
    let from_map: terrane_collection_support::List<&String>;
    let from_unordered: terrane_collection_support::List<&String>;
    let moved: String;
    a = String::from("a");
    b = String::from("b");
    c = String::from("c");
    spare = String::from("joined");
    callback = TerraneUnionF0S1642::Arm0({
        let __terrane_callable: std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'run String,
                &'run String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, argument_3, _| {
            Box::pin(left(argument_0, argument_1, argument_2, argument_3)) as _
        });
        __terrane_callable
    });
    if index == terrane_int_support::Int::from(1_i128) {
        callback = TerraneUnionF0S1642::Arm1({
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'run String,
                    &'loan String,
                    &'run String,
                    &'run String,
                    std::marker::PhantomData<(&'run &'loan (),)>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                _|
            { Box::pin(middle(argument_0, argument_1, argument_2, argument_3)) as _ });
            __terrane_callable
        });
    }
    if index == terrane_int_support::Int::from(2_i128) {
        callback = TerraneUnionF0S1642::Arm2({
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'run String,
                    &'run String,
                    &'loan String,
                    &'run String,
                    std::marker::PhantomData<(&'run &'loan (),)>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                _|
            { Box::pin(right(argument_0, argument_1, argument_2, argument_3)) as _ });
            __terrane_callable
        });
    }
    alias = match &callback {
        TerraneUnionF0S1642::Arm0(callable) => {
            let callable = callable.clone();
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan> Fn(
                        &'loan String,
                        &'loan String,
                        &'loan String,
                        &'run String,
                        std::marker::PhantomData<(&'run &'loan (),)>,
                    ) -> std::pin::Pin<
                            Box<
                                dyn Future<
                                    Output = terrane_collection_support::List<&'loan String>,
                                > + 'run,
                            >,
                        > + Send + Sync,
                > = std::sync::Arc::new(move |
                    argument_0,
                    argument_1,
                    argument_2,
                    argument_3,
                    _|
                {
                    callable(
                        argument_0,
                        argument_1,
                        argument_2,
                        argument_3,
                        std::marker::PhantomData,
                    )
                });
                __terrane_callable
            }
        }
        TerraneUnionF0S1642::Arm1(callable) => {
            let callable = callable.clone();
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan> Fn(
                        &'loan String,
                        &'loan String,
                        &'loan String,
                        &'run String,
                        std::marker::PhantomData<(&'run &'loan (),)>,
                    ) -> std::pin::Pin<
                            Box<
                                dyn Future<
                                    Output = terrane_collection_support::List<&'loan String>,
                                > + 'run,
                            >,
                        > + Send + Sync,
                > = std::sync::Arc::new(move |
                    argument_0,
                    argument_1,
                    argument_2,
                    argument_3,
                    _|
                {
                    callable(
                        argument_0,
                        argument_1,
                        argument_2,
                        argument_3,
                        std::marker::PhantomData,
                    )
                });
                __terrane_callable
            }
        }
        TerraneUnionF0S1642::Arm2(callable) => {
            let callable = callable.clone();
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan> Fn(
                        &'loan String,
                        &'loan String,
                        &'loan String,
                        &'run String,
                        std::marker::PhantomData<(&'run &'loan (),)>,
                    ) -> std::pin::Pin<
                            Box<
                                dyn Future<
                                    Output = terrane_collection_support::List<&'loan String>,
                                > + 'run,
                            >,
                        > + Send + Sync,
                > = std::sync::Arc::new(move |
                    argument_0,
                    argument_1,
                    argument_2,
                    argument_3,
                    _|
                {
                    callable(
                        argument_0,
                        argument_1,
                        argument_2,
                        argument_3,
                        std::marker::PhantomData,
                    )
                });
                __terrane_callable
            }
        }
    };
    callbacks = terrane_collection_support::List::<
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >::new(vec![alias.clone()]);
    pair = terrane_collection_support::Tuple::<
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >::new(
        vec![
            match &callback { TerraneUnionF0S1642::Arm0(callable) => { let callable =
            callable.clone(); { let __terrane_callable : std::sync::Arc < dyn for < 'run,
            'loan > Fn(&'loan String, &'loan String, &'loan String, &'run String,
            std::marker::PhantomData < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn
            Future < Output = terrane_collection_support::List < &'loan String > > + 'run
            > > + Send + Sync > = std::sync::Arc::new(move | argument_0, argument_1,
            argument_2, argument_3, _ | { callable(argument_0, argument_1, argument_2,
            argument_3, std::marker::PhantomData) }); __terrane_callable } },
            TerraneUnionF0S1642::Arm1(callable) => { let callable = callable.clone(); {
            let __terrane_callable : std::sync::Arc < dyn for < 'run, 'loan > Fn(&'loan
            String, &'loan String, &'loan String, &'run String, std::marker::PhantomData
            < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List < &'loan String > > + 'run > > + Send + Sync
            > = std::sync::Arc::new(move | argument_0, argument_1, argument_2,
            argument_3, _ | { callable(argument_0, argument_1, argument_2, argument_3,
            std::marker::PhantomData) }); __terrane_callable } },
            TerraneUnionF0S1642::Arm2(callable) => { let callable = callable.clone(); {
            let __terrane_callable : std::sync::Arc < dyn for < 'run, 'loan > Fn(&'loan
            String, &'loan String, &'loan String, &'run String, std::marker::PhantomData
            < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List < &'loan String > > + 'run > > + Send + Sync
            > = std::sync::Arc::new(move | argument_0, argument_1, argument_2,
            argument_3, _ | { callable(argument_0, argument_1, argument_2, argument_3,
            std::marker::PhantomData) }); __terrane_callable } }, }, { let
            __terrane_callable : std::sync::Arc < dyn for < 'run, 'loan > Fn(&'loan
            String, &'loan String, &'loan String, &'run String, std::marker::PhantomData
            < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List < &'loan String > > + 'run > > + Send + Sync
            > = std::sync::Arc::new(move | argument_0, argument_1, argument_2,
            argument_3, _ | { Box::pin(left(argument_0, argument_1, argument_2,
            argument_3)) as _ }); __terrane_callable }
        ],
    );
    mapped = terrane_collection_support::Map::<
        String,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >::new(
        vec![
            terrane_collection_support::Entry::new(String::from("current"), match
            &callback { TerraneUnionF0S1642::Arm0(callable) => { let callable = callable
            .clone(); { let __terrane_callable : std::sync::Arc < dyn for < 'run, 'loan >
            Fn(&'loan String, &'loan String, &'loan String, &'run String,
            std::marker::PhantomData < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn
            Future < Output = terrane_collection_support::List < &'loan String > > + 'run
            > > + Send + Sync > = std::sync::Arc::new(move | argument_0, argument_1,
            argument_2, argument_3, _ | { callable(argument_0, argument_1, argument_2,
            argument_3, std::marker::PhantomData) }); __terrane_callable } },
            TerraneUnionF0S1642::Arm1(callable) => { let callable = callable.clone(); {
            let __terrane_callable : std::sync::Arc < dyn for < 'run, 'loan > Fn(&'loan
            String, &'loan String, &'loan String, &'run String, std::marker::PhantomData
            < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List < &'loan String > > + 'run > > + Send + Sync
            > = std::sync::Arc::new(move | argument_0, argument_1, argument_2,
            argument_3, _ | { callable(argument_0, argument_1, argument_2, argument_3,
            std::marker::PhantomData) }); __terrane_callable } },
            TerraneUnionF0S1642::Arm2(callable) => { let callable = callable.clone(); {
            let __terrane_callable : std::sync::Arc < dyn for < 'run, 'loan > Fn(&'loan
            String, &'loan String, &'loan String, &'run String, std::marker::PhantomData
            < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List < &'loan String > > + 'run > > + Send + Sync
            > = std::sync::Arc::new(move | argument_0, argument_1, argument_2,
            argument_3, _ | { callable(argument_0, argument_1, argument_2, argument_3,
            std::marker::PhantomData) }); __terrane_callable } }, })
        ],
    );
    unordered = terrane_collection_support::UnorderedMap::<
        String,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >::new(
        vec![
            terrane_collection_support::Entry::new(String::from("current"), match
            &callback { TerraneUnionF0S1642::Arm0(callable) => { let callable = callable
            .clone(); { let __terrane_callable : std::sync::Arc < dyn for < 'run, 'loan >
            Fn(&'loan String, &'loan String, &'loan String, &'run String,
            std::marker::PhantomData < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn
            Future < Output = terrane_collection_support::List < &'loan String > > + 'run
            > > + Send + Sync > = std::sync::Arc::new(move | argument_0, argument_1,
            argument_2, argument_3, _ | { callable(argument_0, argument_1, argument_2,
            argument_3, std::marker::PhantomData) }); __terrane_callable } },
            TerraneUnionF0S1642::Arm1(callable) => { let callable = callable.clone(); {
            let __terrane_callable : std::sync::Arc < dyn for < 'run, 'loan > Fn(&'loan
            String, &'loan String, &'loan String, &'run String, std::marker::PhantomData
            < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List < &'loan String > > + 'run > > + Send + Sync
            > = std::sync::Arc::new(move | argument_0, argument_1, argument_2,
            argument_3, _ | { callable(argument_0, argument_1, argument_2, argument_3,
            std::marker::PhantomData) }); __terrane_callable } },
            TerraneUnionF0S1642::Arm2(callable) => { let callable = callable.clone(); {
            let __terrane_callable : std::sync::Arc < dyn for < 'run, 'loan > Fn(&'loan
            String, &'loan String, &'loan String, &'run String, std::marker::PhantomData
            < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List < &'loan String > > + 'run > > + Send + Sync
            > = std::sync::Arc::new(move | argument_0, argument_1, argument_2,
            argument_3, _ | { callable(argument_0, argument_1, argument_2, argument_3,
            std::marker::PhantomData) }); __terrane_callable } }, })
        ],
    );
    from_list = __terrane_await(
            {
                let __terrane_index = __terrane_raised(
                    terrane_collection_support::index_from_int(
                        &terrane_int_support::Int::from(0_i128),
                    ),
                    12 /* terrane-site: case.trn:59:34-59:35 */,
                );
                __terrane_raised(
                    callbacks.get_or_error(__terrane_index),
                    13 /* terrane-site: case.trn:59:24-59:36 */,
                )
            }(&a, &b, &c, &spare, std::marker::PhantomData),
        )
        .await;
    from_tuple = __terrane_await(
            {
                let __terrane_index = __terrane_raised(
                    terrane_collection_support::index_from_int(
                        &terrane_int_support::Int::from(0_i128),
                    ),
                    14 /* terrane-site: case.trn:60:30-60:31 */,
                );
                __terrane_raised(
                    pair.get_or_error(__terrane_index),
                    15 /* terrane-site: case.trn:60:25-60:32 */,
                )
            }(&a, &b, &c, &spare, std::marker::PhantomData),
        )
        .await;
    from_map = __terrane_await(
            {
                let __terrane_key = &String::from("current");
                __terrane_raised(
                    mapped.get_or_error(__terrane_key),
                    16 /* terrane-site: case.trn:61:23-61:40 */,
                )
            }(&a, &b, &c, &spare, std::marker::PhantomData),
        )
        .await;
    from_unordered = __terrane_await(
            {
                let __terrane_key = &String::from("current");
                __terrane_raised(
                    unordered.get_or_error(__terrane_key),
                    17 /* terrane-site: case.trn:62:29-62:49 */,
                )
            }(&a, &b, &c, &spare, std::marker::PhantomData),
        )
        .await;
    moved = spare;
    println!(
        "{}{}{}{}{}{}", terrane_scalar_support::scalar_text(&moved), String::from(":"),
        terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        18 /* terrane-site: case.trn:64:34-64:35 */); __terrane_raised(from_list
        .get_or_error(__terrane_index), 19 /* terrane-site: case.trn:64:24-64:36 */)
        }), terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        20 /* terrane-site: case.trn:64:49-64:50 */); __terrane_raised(from_tuple
        .get_or_error(__terrane_index), 21 /* terrane-site: case.trn:64:38-64:51 */)
        }), terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        22 /* terrane-site: case.trn:64:62-64:63 */); __terrane_raised(from_map
        .get_or_error(__terrane_index), 23 /* terrane-site: case.trn:64:53-64:64 */)
        }), terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        24 /* terrane-site: case.trn:64:81-64:82 */); __terrane_raised(from_unordered
        .get_or_error(__terrane_index), 25 /* terrane-site: case.trn:64:66-64:83 */)
        })
    );
}
async fn keyed() {
    let a: String;
    let b: String;
    let c: String;
    let spare: String;
    let first_entry: terrane_collection_support::Entry<
        String,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'run String,
                &'run String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let mut callbacks: terrane_collection_support::Map<
        String,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let from_map: terrane_collection_support::List<&String>;
    let both: terrane_collection_support::Tuple<
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'run String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let picked: std::sync::Arc<
        dyn for<'run, 'loan> Fn(
            &'loan String,
            &'loan String,
            &'run String,
            &'run String,
            std::marker::PhantomData<(&'run &'loan (),)>,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = terrane_collection_support::List<&'loan String>,
                    > + 'run,
                >,
            > + Send + Sync,
    >;
    let from_tuple: terrane_collection_support::List<&String>;
    let moved: String;
    a = String::from("a");
    b = String::from("b");
    c = String::from("c");
    spare = String::from("keyed");
    first_entry = terrane_collection_support::Entry::<
        String,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'run String,
                &'run String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >::new(
        String::from("one"),
        {
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'loan String,
                    &'run String,
                    &'run String,
                    &'run String,
                    std::marker::PhantomData<(&'run &'loan (),)>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                _|
            { Box::pin(left(argument_0, argument_1, argument_2, argument_3)) as _ });
            __terrane_callable
        },
    );
    callbacks = terrane_collection_support::Map::<
        String,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >::new(
        vec![
            { let entry = first_entry; let callable = entry.value;
            terrane_collection_support::Entry::new(entry.key, { let __terrane_callable :
            std::sync::Arc < dyn for <'run, 'loan > Fn(&'loan String, &'loan String,
            &'loan String, &'run String, std::marker::PhantomData < (&'run &'loan(),) >)
            -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List <&'loan String >> + 'run >> + Send + Sync >
            = std::sync::Arc::new(move | argument_0, argument_1, argument_2, argument_3,
            _ | { callable(argument_0, argument_1, argument_2, argument_3,
            std::marker::PhantomData) }); __terrane_callable }) },
            terrane_collection_support::Entry::new(String::from("two"), { let
            __terrane_callable : std::sync::Arc < dyn for <'run, 'loan > Fn(&'loan
            String, &'loan String, &'loan String, &'run String, std::marker::PhantomData
            < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List <&'loan String >> + 'run >> + Send + Sync >
            = std::sync::Arc::new(move | argument_0, argument_1, argument_2, argument_3,
            _ | { Box::pin(middle(argument_0, argument_1, argument_2, argument_3)) as _
            }); __terrane_callable })
        ],
    );
    {
        let __terrane_collection_argument_0 = String::from("two");
        let __terrane_collection_argument_1 = {
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'loan String,
                    &'loan String,
                    &'loan String,
                    &'run String,
                    std::marker::PhantomData<(&'run &'loan (),)>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                _|
            { Box::pin(right(argument_0, argument_1, argument_2, argument_3)) as _ });
            __terrane_callable
        };
        callbacks.set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    {
        let __terrane_key = String::from("one");
        let __terrane_value = {
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'loan String,
                    &'loan String,
                    &'loan String,
                    &'run String,
                    std::marker::PhantomData<(&'run &'loan (),)>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                _|
            { Box::pin(middle(argument_0, argument_1, argument_2, argument_3)) as _ });
            __terrane_callable
        };
        callbacks.set(__terrane_key, __terrane_value);
    }
    from_map = __terrane_await(
            {
                let __terrane_key = &String::from("two");
                __terrane_raised(
                    callbacks.get_or_error(__terrane_key),
                    26 /* terrane-site: case.trn:75:23-75:39 */,
                )
            }(&a, &b, &c, &spare, std::marker::PhantomData),
        )
        .await;
    both = terrane_collection_support::Tuple::<
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'loan String,
                &'run String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >::new(
        vec![
            { let __terrane_callable : std::sync::Arc < dyn for <'run, 'loan > Fn(&'loan
            String, &'loan String, &'run String, &'run String, std::marker::PhantomData <
            (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List <&'loan String >> + 'run >> + Send + Sync >
            = std::sync::Arc::new(move | argument_0, argument_1, argument_2, argument_3,
            _ | { Box::pin(middle(argument_0, argument_1, argument_2, argument_3)) as _
            }); __terrane_callable }, { let __terrane_callable : std::sync::Arc < dyn for
            <'run, 'loan > Fn(&'loan String, &'loan String, &'run String, &'run String,
            std::marker::PhantomData < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn
            Future < Output = terrane_collection_support::List <&'loan String >> + 'run
            >> + Send + Sync > = std::sync::Arc::new(move | argument_0, argument_1,
            argument_2, argument_3, _ | { Box::pin(left(argument_0, argument_1,
            argument_2, argument_3)) as _ }); __terrane_callable }
        ],
    );
    picked = {
        let __terrane_result = {
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                ),
                27 /* terrane-site: case.trn:77:14-77:25 */,
            );
            __terrane_raised(
                both.get_or_error(__terrane_index),
                27 /* terrane-site: case.trn:77:14-77:25 */,
            )
        };
        __terrane_result
    };
    from_tuple = __terrane_await(picked(&a, &b, &c, &spare, std::marker::PhantomData))
        .await;
    moved = spare;
    println!(
        "{}{}{}{}", terrane_scalar_support::scalar_text(&moved), String::from(":"),
        terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        28 /* terrane-site: case.trn:80:33-80:34 */); __terrane_raised(from_map
        .get_or_error(__terrane_index), 29 /* terrane-site: case.trn:80:24-80:35 */)
        }), terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        30 /* terrane-site: case.trn:80:48-80:49 */); __terrane_raised(from_tuple
        .get_or_error(__terrane_index), 31 /* terrane-site: case.trn:80:37-80:50 */)
        })
    );
}
async fn interfaces() {
    let a: String;
    let b: String;
    let c: String;
    let spare: String;
    let mut __trn_626f78: Rack;
    let original: terrane_collection_support::List<&String>;
    let replaced: terrane_collection_support::List<&String>;
    let forwarded: terrane_collection_support::List<&String>;
    a = String::from("a");
    b = String::from("b");
    c = String::from("c");
    spare = String::from("opaque");
    __trn_626f78 = Rack::terrane_construct();
    original = __terrane_await((__trn_626f78.callback)(&a, &b, &c, &spare)).await;
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        32 /* terrane-site: case.trn:89:21-89:22 */); __terrane_raised(original
        .get_or_error(__terrane_index), 33 /* terrane-site: case.trn:89:12-89:23 */)
        })
    );
    {
        let __terrane_value: std::sync::Arc<
            dyn for<'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
                &'loan String,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'loan,
                    >,
                > + Send + Sync,
        > = choose(true);
        __trn_626f78.callback = __terrane_value;
    }
    replaced = __terrane_await((__trn_626f78.callback)(&a, &b, &c, &spare)).await;
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        34 /* terrane-site: case.trn:92:21-92:22 */); __terrane_raised(replaced
        .get_or_error(__terrane_index), 35 /* terrane-site: case.trn:92:12-92:23 */)
        })
    );
    forwarded = __terrane_await(
            invoke(
                {
                    let __terrane_callable: std::sync::Arc<
                        dyn for<'loan> Fn(
                            &'loan String,
                            &'loan String,
                            &'loan String,
                            &'loan String,
                        ) -> std::pin::Pin<
                                Box<
                                    dyn Future<
                                        Output = terrane_collection_support::List<&'loan String>,
                                    > + 'loan,
                                >,
                            > + Send + Sync,
                    > = std::sync::Arc::new(move |
                        argument_0,
                        argument_1,
                        argument_2,
                        argument_3|
                    {
                        Box::pin(middle(argument_0, argument_1, argument_2, argument_3))
                            as _
                    });
                    __terrane_callable
                },
                &a,
                &b,
                &c,
                &spare,
            ),
        )
        .await;
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        36 /* terrane-site: case.trn:94:22-94:23 */); __terrane_raised(forwarded
        .get_or_error(__terrane_index), 37 /* terrane-site: case.trn:94:12-94:24 */)
        })
    );
    println!("{}", terrane_scalar_support::scalar_text(&spare));
}
fn main() {
    __terrane_run(async move {
        __terrane_await(sequences(terrane_int_support::Int::from(0_i128))).await;
        __terrane_await(sequences(terrane_int_support::Int::from(1_i128))).await;
        __terrane_await(sequences(terrane_int_support::Int::from(2_i128))).await;
        __terrane_await(stored_join(terrane_int_support::Int::from(0_i128))).await;
        __terrane_await(stored_join(terrane_int_support::Int::from(1_i128))).await;
        __terrane_await(stored_join(terrane_int_support::Int::from(2_i128))).await;
        __terrane_await(keyed()).await;
        __terrane_await(interfaces()).await;
    });
}
