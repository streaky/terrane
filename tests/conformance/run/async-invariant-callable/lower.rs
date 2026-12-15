// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF0S1300<A0, A1> {
    Arm0(A0),
    Arm1(A1),
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF0S1731<A0, A1> {
    Arm0(A0),
    Arm1(A1),
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF0S2359<A0, A1> {
    Arm0(A0),
    Arm1(A1),
}
async fn mutable_left<'loan_arg0: 'loan_result, 'loan_result>(
    left: &mut terrane_collection_support::List<&'loan_arg0 String>,
    right: &mut terrane_collection_support::List<&String>,
    observer: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&right, &observer);
    return terrane_collection_support::List::<
        &String,
    >::new(
        vec![
            { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:6:23-6:24 */); __terrane_raised((* left)
            .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:6:18-6:25 */)
            }, { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            2 /* terrane-site: case.trn:6:32-6:33 */); __terrane_raised((* left)
            .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:6:27-6:34 */)
            }
        ],
    );
}
async fn mutable_right<'loan_arg1: 'loan_result, 'loan_result>(
    left: &mut terrane_collection_support::List<&String>,
    right: &mut terrane_collection_support::List<&'loan_arg1 String>,
    observer: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&left, &observer);
    return terrane_collection_support::List::<
        &String,
    >::new(
        vec![
            { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            4 /* terrane-site: case.trn:9:24-9:25 */); __terrane_raised((* right)
            .get_or_error(__terrane_index), 5 /* terrane-site: case.trn:9:18-9:26 */)
            }
        ],
    );
}
async fn shared_left<'loan_arg0: 'loan_result, 'loan_result>(
    left: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
    >,
    right: std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    observer: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&right, &observer);
    return terrane_collection_support::List::<
        &String,
    >::new(
        vec![
            { let __terrane_owner_0 = &left; { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            6 /* terrane-site: case.trn:12:23-12:24 */);
            __terrane_raised(__terrane_owner_0.lock()
            .expect("shared reference lock poisoned").get_or_error(__terrane_index),
            7 /* terrane-site: case.trn:12:18-12:25 */) } }
        ],
    );
}
async fn shared_right<'loan_arg1: 'loan_result, 'loan_result>(
    left: std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    right: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_arg1 String>>,
    >,
    observer: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&left, &observer);
    return terrane_collection_support::List::<
        &String,
    >::new(
        vec![
            { let __terrane_owner_1 = &right; { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            8 /* terrane-site: case.trn:15:24-15:25 */);
            __terrane_raised(__terrane_owner_1.lock()
            .expect("shared reference lock poisoned").get_or_error(__terrane_index),
            9 /* terrane-site: case.trn:15:18-15:26 */) } }, { let __terrane_owner_2 =
            &right; { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            10 /* terrane-site: case.trn:15:34-15:35 */);
            __terrane_raised(__terrane_owner_2.lock()
            .expect("shared reference lock poisoned").get_or_error(__terrane_index),
            11 /* terrane-site: case.trn:15:28-15:36 */) } }
        ],
    );
}
async fn retain_cell<'loan_arg0: 'loan_result, 'loan_result: 'loan_arg0>(
    left: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
    >,
    right: std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    observer: &String,
) -> terrane_collection_support::List<
    std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_result String>>,
    >,
> {
    let _ = (&right, &observer);
    return terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(vec![left.clone(), left.clone()]);
}
async fn retain_nothing<'loan_result>(
    left: std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    right: std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    observer: &String,
) -> terrane_collection_support::List<
    std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_result String>>,
    >,
> {
    let _ = (&left, &right, &observer);
    return terrane_collection_support::List::<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >::new(Vec::new());
}
async fn call_mutable(alternate: bool) {
    let a: String;
    let b: String;
    let a_ref: &String;
    let b_ref: &String;
    let mut left: terrane_collection_support::List<&String>;
    let mut right: terrane_collection_support::List<&String>;
    let observer: String;
    let mut callback: TerraneUnionF0S1300<
        std::sync::Arc<
            dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                &'loan mut terrane_collection_support::List<&'arg0 String>,
                &'run mut terrane_collection_support::List<&'arg1 String>,
                &'run String,
                std::marker::PhantomData<
                    (&'run &'loan (), &'loan &'arg0 (), &'run &'arg1 ()),
                >,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
        std::sync::Arc<
            dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                &'run mut terrane_collection_support::List<&'arg0 String>,
                &'loan mut terrane_collection_support::List<&'arg1 String>,
                &'run String,
                std::marker::PhantomData<
                    (&'run &'loan (), &'run &'arg0 (), &'loan &'arg1 ()),
                >,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let result: terrane_collection_support::List<&String>;
    a = String::from("a");
    b = String::from("b");
    a_ref = &a;
    b_ref = &b;
    left = terrane_collection_support::List::<&String>::new(vec![a_ref]);
    right = terrane_collection_support::List::<&String>::new(vec![b_ref]);
    observer = String::from("mutable observer");
    callback = TerraneUnionF0S1300::Arm0({
        let __terrane_callable: std::sync::Arc<
            dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                &'loan mut terrane_collection_support::List<&'arg0 String>,
                &'run mut terrane_collection_support::List<&'arg1 String>,
                &'run String,
                std::marker::PhantomData<
                    (&'run &'loan (), &'loan &'arg0 (), &'run &'arg1 ()),
                >,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
            Box::pin(mutable_left(argument_0, argument_1, argument_2)) as _
        });
        __terrane_callable
    });
    if alternate {
        callback = TerraneUnionF0S1300::Arm1({
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                    &'run mut terrane_collection_support::List<&'arg0 String>,
                    &'loan mut terrane_collection_support::List<&'arg1 String>,
                    &'run String,
                    std::marker::PhantomData<
                        (&'run &'loan (), &'run &'arg0 (), &'loan &'arg1 ()),
                    >,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                Box::pin(mutable_right(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        });
    }
    result = __terrane_await(
            match (&callback, (&mut left, &mut right, &observer)) {
                (
                    TerraneUnionF0S1300::Arm0(callable),
                    (__terrane_argument_0, __terrane_argument_1, __terrane_argument_2),
                ) => {
                    callable(
                        __terrane_argument_0,
                        __terrane_argument_1,
                        __terrane_argument_2,
                        std::marker::PhantomData,
                    )
                }
                (
                    TerraneUnionF0S1300::Arm1(callable),
                    (__terrane_argument_0, __terrane_argument_1, __terrane_argument_2),
                ) => {
                    callable(
                        __terrane_argument_0,
                        __terrane_argument_1,
                        __terrane_argument_2,
                        std::marker::PhantomData,
                    )
                }
            },
        )
        .await;
    println!("{}", terrane_scalar_support::scalar_text(&observer));
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(result
        .length()))
    );
}
async fn call_shared(alternate: bool) {
    let a: String;
    let b: String;
    let a_ref: &String;
    let b_ref: &String;
    let left: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let right: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let left_cell: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let right_cell: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let observer: String;
    let mut callback: TerraneUnionF0S1731<
        std::sync::Arc<
            dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg0 String>>,
                >,
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg1 String>>,
                >,
                &'run String,
                std::marker::PhantomData<
                    (&'run &'loan (), &'loan &'arg0 (), &'run &'arg1 ()),
                >,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
        std::sync::Arc<
            dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg0 String>>,
                >,
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg1 String>>,
                >,
                &'run String,
                std::marker::PhantomData<
                    (&'run &'loan (), &'run &'arg0 (), &'loan &'arg1 ()),
                >,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let saved: std::sync::Arc<
        dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
            std::sync::Arc<
                TerraneSharedCell<terrane_collection_support::List<&'arg0 String>>,
            >,
            std::sync::Arc<
                TerraneSharedCell<terrane_collection_support::List<&'arg1 String>>,
            >,
            &'run String,
            std::marker::PhantomData<
                (&'run &'loan (), &'loan &'arg0 (), &'loan &'arg1 ()),
            >,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = terrane_collection_support::List<&'loan String>,
                    > + 'run,
                >,
            > + Send + Sync,
    >;
    let widened: std::sync::Arc<
        dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
            std::sync::Arc<
                TerraneSharedCell<terrane_collection_support::List<&'arg0 String>>,
            >,
            std::sync::Arc<
                TerraneSharedCell<terrane_collection_support::List<&'arg1 String>>,
            >,
            &'run String,
            std::marker::PhantomData<
                (&'run &'loan (), &'loan &'arg0 (), &'loan &'arg1 ()),
            >,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = Result<
                            terrane_collection_support::List<&'loan String>,
                            TerraneError,
                        >,
                    > + 'run,
                >,
            > + Send + Sync,
    >;
    let result: terrane_collection_support::List<&String>;
    a = String::from("a");
    b = String::from("b");
    a_ref = &a;
    b_ref = &b;
    left = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![a_ref]),
        ),
    );
    right = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![b_ref]),
        ),
    );
    left_cell = left.clone();
    right_cell = right.clone();
    observer = String::from("shared observer");
    callback = TerraneUnionF0S1731::Arm0({
        let __terrane_callable: std::sync::Arc<
            dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg0 String>>,
                >,
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg1 String>>,
                >,
                &'run String,
                std::marker::PhantomData<
                    (&'run &'loan (), &'loan &'arg0 (), &'run &'arg1 ()),
                >,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
            Box::pin(shared_left(argument_0, argument_1, argument_2)) as _
        });
        __terrane_callable
    });
    if alternate {
        callback = TerraneUnionF0S1731::Arm1({
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                    std::sync::Arc<
                        TerraneSharedCell<
                            terrane_collection_support::List<&'arg0 String>,
                        >,
                    >,
                    std::sync::Arc<
                        TerraneSharedCell<
                            terrane_collection_support::List<&'arg1 String>,
                        >,
                    >,
                    &'run String,
                    std::marker::PhantomData<
                        (&'run &'loan (), &'run &'arg0 (), &'loan &'arg1 ()),
                    >,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                Box::pin(shared_right(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        });
    }
    saved = match &callback {
        TerraneUnionF0S1731::Arm0(callable) => {
            let callable = callable.clone();
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                        std::sync::Arc<
                            TerraneSharedCell<
                                terrane_collection_support::List<&'arg0 String>,
                            >,
                        >,
                        std::sync::Arc<
                            TerraneSharedCell<
                                terrane_collection_support::List<&'arg1 String>,
                            >,
                        >,
                        &'run String,
                        std::marker::PhantomData<
                            (&'run &'loan (), &'loan &'arg0 (), &'loan &'arg1 ()),
                        >,
                    ) -> std::pin::Pin<
                            Box<
                                dyn Future<
                                    Output = terrane_collection_support::List<&'loan String>,
                                > + 'run,
                            >,
                        > + Send + Sync,
                > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                    callable(
                        argument_0,
                        argument_1,
                        argument_2,
                        std::marker::PhantomData,
                    )
                });
                __terrane_callable
            }
        }
        TerraneUnionF0S1731::Arm1(callable) => {
            let callable = callable.clone();
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                        std::sync::Arc<
                            TerraneSharedCell<
                                terrane_collection_support::List<&'arg0 String>,
                            >,
                        >,
                        std::sync::Arc<
                            TerraneSharedCell<
                                terrane_collection_support::List<&'arg1 String>,
                            >,
                        >,
                        &'run String,
                        std::marker::PhantomData<
                            (&'run &'loan (), &'loan &'arg0 (), &'loan &'arg1 ()),
                        >,
                    ) -> std::pin::Pin<
                            Box<
                                dyn Future<
                                    Output = terrane_collection_support::List<&'loan String>,
                                > + 'run,
                            >,
                        > + Send + Sync,
                > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                    callable(
                        argument_0,
                        argument_1,
                        argument_2,
                        std::marker::PhantomData,
                    )
                });
                __terrane_callable
            }
        }
    };
    widened = {
        let callable = saved.clone();
        {
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                    std::sync::Arc<
                        TerraneSharedCell<
                            terrane_collection_support::List<&'arg0 String>,
                        >,
                    >,
                    std::sync::Arc<
                        TerraneSharedCell<
                            terrane_collection_support::List<&'arg1 String>,
                        >,
                    >,
                    &'run String,
                    std::marker::PhantomData<
                        (&'run &'loan (), &'loan &'arg0 (), &'loan &'arg1 ()),
                    >,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = Result<
                                    terrane_collection_support::List<&'loan String>,
                                    TerraneError,
                                >,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                {
                    let callable_future = callable(
                        argument_0,
                        argument_1,
                        argument_2,
                        std::marker::PhantomData,
                    );
                    Box::pin(async move { Ok(callable_future.await) }) as _
                }
            });
            __terrane_callable
        }
    };
    result = __terrane_traced(
        __terrane_await(
                widened(
                    left_cell.clone(),
                    right_cell.clone(),
                    &observer,
                    std::marker::PhantomData,
                ),
            )
            .await,
        12 /* terrane-site: case.trn:53:20-53:62 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&observer));
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(result
        .length()))
    );
}
async fn call_invariant_result(retain: bool) {
    let a: String;
    let b: String;
    let a_ref: &String;
    let b_ref: &String;
    let left: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let right: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let left_cell: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let right_cell: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let observer: String;
    let mut callback: TerraneUnionF0S2359<
        std::sync::Arc<
            dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg0 String>>,
                >,
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg1 String>>,
                >,
                &'run String,
                std::marker::PhantomData<
                    (&'run &'loan (), &'run &'arg0 (), &'run &'arg1 ()),
                >,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<
                                std::sync::Arc<
                                    TerraneSharedCell<
                                        terrane_collection_support::List<&'loan String>,
                                    >,
                                >,
                            >,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
        std::sync::Arc<
            dyn for<'run, 'loan, 'arg1> Fn(
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'loan String>>,
                >,
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg1 String>>,
                >,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (), &'run &'arg1 ())>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<
                                std::sync::Arc<
                                    TerraneSharedCell<
                                        terrane_collection_support::List<&'loan String>,
                                    >,
                                >,
                            >,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let saved: std::sync::Arc<
        dyn for<'run, 'loan, 'arg1> Fn(
            std::sync::Arc<
                TerraneSharedCell<terrane_collection_support::List<&'loan String>>,
            >,
            std::sync::Arc<
                TerraneSharedCell<terrane_collection_support::List<&'arg1 String>>,
            >,
            &'run String,
            std::marker::PhantomData<(&'run &'loan (), &'run &'arg1 ())>,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = terrane_collection_support::List<
                            std::sync::Arc<
                                TerraneSharedCell<
                                    terrane_collection_support::List<&'loan String>,
                                >,
                            >,
                        >,
                    > + 'run,
                >,
            > + Send + Sync,
    >;
    let result: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<terrane_collection_support::List<&String>>>,
    >;
    a = String::from("a");
    b = String::from("b");
    a_ref = &a;
    b_ref = &b;
    left = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![a_ref]),
        ),
    );
    right = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![b_ref]),
        ),
    );
    left_cell = left.clone();
    right_cell = right.clone();
    observer = String::from("invariant output observer");
    callback = TerraneUnionF0S2359::Arm0({
        let __terrane_callable: std::sync::Arc<
            dyn for<'run, 'loan, 'arg0, 'arg1> Fn(
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg0 String>>,
                >,
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg1 String>>,
                >,
                &'run String,
                std::marker::PhantomData<
                    (&'run &'loan (), &'run &'arg0 (), &'run &'arg1 ()),
                >,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<
                                std::sync::Arc<
                                    TerraneSharedCell<
                                        terrane_collection_support::List<&'loan String>,
                                    >,
                                >,
                            >,
                        > + 'run,
                    >,
                > + Send + Sync,
        > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
            Box::pin(retain_nothing(argument_0, argument_1, argument_2)) as _
        });
        __terrane_callable
    });
    if retain {
        callback = TerraneUnionF0S2359::Arm1({
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan, 'arg1> Fn(
                    std::sync::Arc<
                        TerraneSharedCell<
                            terrane_collection_support::List<&'loan String>,
                        >,
                    >,
                    std::sync::Arc<
                        TerraneSharedCell<
                            terrane_collection_support::List<&'arg1 String>,
                        >,
                    >,
                    &'run String,
                    std::marker::PhantomData<(&'run &'loan (), &'run &'arg1 ())>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<
                                    std::sync::Arc<
                                        TerraneSharedCell<
                                            terrane_collection_support::List<&'loan String>,
                                        >,
                                    >,
                                >,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                Box::pin(retain_cell(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        });
    }
    saved = match &callback {
        TerraneUnionF0S2359::Arm0(callable) => {
            let callable = callable.clone();
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan, 'arg1> Fn(
                        std::sync::Arc<
                            TerraneSharedCell<
                                terrane_collection_support::List<&'loan String>,
                            >,
                        >,
                        std::sync::Arc<
                            TerraneSharedCell<
                                terrane_collection_support::List<&'arg1 String>,
                            >,
                        >,
                        &'run String,
                        std::marker::PhantomData<(&'run &'loan (), &'run &'arg1 ())>,
                    ) -> std::pin::Pin<
                            Box<
                                dyn Future<
                                    Output = terrane_collection_support::List<
                                        std::sync::Arc<
                                            TerraneSharedCell<
                                                terrane_collection_support::List<&'loan String>,
                                            >,
                                        >,
                                    >,
                                > + 'run,
                            >,
                        > + Send + Sync,
                > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                    callable(
                        argument_0,
                        argument_1,
                        argument_2,
                        std::marker::PhantomData,
                    )
                });
                __terrane_callable
            }
        }
        TerraneUnionF0S2359::Arm1(callable) => callable.clone(),
    };
    result = __terrane_await(
            saved(
                left_cell.clone(),
                right_cell.clone(),
                &observer,
                std::marker::PhantomData,
            ),
        )
        .await;
    println!("{}", terrane_scalar_support::scalar_text(&observer));
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(result
        .length()))
    );
}
fn main() {
    __terrane_run(async move {
        __terrane_await(call_mutable(false)).await;
        __terrane_await(call_mutable(true)).await;
        __terrane_await(call_shared(false)).await;
        __terrane_await(call_shared(true)).await;
        __terrane_await(call_invariant_result(false)).await;
        __terrane_await(call_invariant_result(true)).await;
    });
}
