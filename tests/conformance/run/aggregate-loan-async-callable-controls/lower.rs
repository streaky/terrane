// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF0S1447<A0, A1, A2> {
    Arm0(A0),
    Arm1(A1),
    Arm2(A2),
}
async fn pick<'loan_arg0: 'loan_result, 'loan_result>(
    value: &'loan_arg0 String,
) -> terrane_collection_support::List<&'loan_result String> {
    return terrane_collection_support::List::<&String>::new(vec![value]);
}
async fn pick_second<'loan_arg1: 'loan_result, 'loan_result>(
    observed: &String,
    kept: &'loan_arg1 String,
) -> terrane_collection_support::List<&'loan_result String> {
    println!("{}", terrane_scalar_support::scalar_text(&* observed));
    return terrane_collection_support::List::<&String>::new(vec![kept]);
}
fn wrap<'loan_arg0: 'loan_result, 'loan_result>(
    value: &'loan_arg0 String,
) -> terrane_collection_support::List<&'loan_result String> {
    return terrane_collection_support::List::<&String>::new(vec![value]);
}
async fn keep_last<'loan_arg1: 'loan_result, 'loan_result>(
    observed: terrane_collection_support::List<&String>,
    kept: &'loan_arg1 String,
) -> terrane_collection_support::List<&'loan_result String> {
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:16:21-16:22 */); __terrane_raised(observed
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:16:12-16:23 */) })
    );
    return terrane_collection_support::List::<&String>::new(vec![kept]);
}
async fn observe_contents(observed: terrane_collection_support::List<&String>) {
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:20:21-20:22 */); __terrane_raised(observed
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:20:12-20:23 */) })
    );
}
async fn trial(alternate: bool) {
    let mut callback: std::sync::Arc<
        dyn for<'run, 'loan> Fn(
            &'run String,
            &'loan String,
            std::marker::PhantomData<(&'run &'loan (),)>,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = terrane_collection_support::List<&'loan String>,
                    > + 'run,
                >,
            > + Send + Sync,
    >;
    let snapshot: std::sync::Arc<
        dyn for<'run, 'loan> Fn(
            &'run String,
            &'loan String,
            std::marker::PhantomData<(&'run &'loan (),)>,
        ) -> std::pin::Pin<
                Box<
                    dyn Future<
                        Output = terrane_collection_support::List<&'loan String>,
                    > + 'run,
                >,
            > + Send + Sync,
    >;
    let observed: String;
    let kept: String;
    let chosen: terrane_collection_support::List<&String>;
    callback = {
        let __terrane_callable: std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'run String,
                &'loan String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        > = std::sync::Arc::new(move |argument_0, argument_1, _| {
            Box::pin(pick_second(argument_0, argument_1)) as _
        });
        __terrane_callable
    };
    if alternate {
        callback = {
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan> Fn(
                        &'run String,
                        &'loan String,
                        std::marker::PhantomData<(&'run &'loan (),)>,
                    ) -> std::pin::Pin<
                            Box<
                                dyn Future<
                                    Output = terrane_collection_support::List<&'loan String>,
                                > + 'run,
                            >,
                        > + Send + Sync,
                > = std::sync::Arc::new(move |observed_2, kept_2, _| {
                    Box::pin(async move {
                        let _ = &observed_2;
                        println!("{}", String::from("alternate"));
                        return terrane_collection_support::List::<
                            &String,
                        >::new(vec![kept_2]);
                    }) as _
                });
                __terrane_callable
            }
        };
    }
    snapshot = callback.clone();
    observed = String::from("branch input");
    kept = String::from("branch lender");
    chosen = __terrane_await(snapshot(&observed, &kept, std::marker::PhantomData)).await;
    println!("{}", terrane_scalar_support::scalar_text(&observed));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        4 /* terrane-site: case.trn:33:19-33:20 */); __terrane_raised(chosen
        .get_or_error(__terrane_index), 5 /* terrane-site: case.trn:33:12-33:21 */) })
    );
}
async fn keep_left<'loan_arg0: 'loan_result, 'loan_result>(
    left: &'loan_arg0 String,
    right: &String,
    observed: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = &right;
    println!("{}", terrane_scalar_support::scalar_text(&* observed));
    return terrane_collection_support::List::<&String>::new(vec![left]);
}
async fn keep_right<'loan_arg1: 'loan_result, 'loan_result>(
    left: &String,
    right: &'loan_arg1 String,
    observed: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = &left;
    println!("{}", terrane_scalar_support::scalar_text(&* observed));
    return terrane_collection_support::List::<&String>::new(vec![right]);
}
async fn keep_neither<'loan_result>(
    left: &String,
    right: &String,
    observed: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&left, &right);
    println!("{}", terrane_scalar_support::scalar_text(&* observed));
    return terrane_collection_support::List::<&String>::new(Vec::new());
}
async fn switching(alternate: bool, early: bool) {
    let mut callback: TerraneUnionF0S1447<
        std::sync::Arc<
            dyn for<'loan> Fn(
                &'loan String,
                &'loan String,
                &'loan String,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'static String>,
                        > + 'loan,
                    >,
                > + Send + Sync,
        >,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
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
    let right: String;
    let ignored: String;
    let early_label: String;
    let selected: terrane_collection_support::List<&String>;
    let before_left: String;
    let before_right: String;
    let before_label: String;
    let before: terrane_collection_support::List<&String>;
    let joined_left: String;
    let joined_right: String;
    let transient: String;
    let joined: terrane_collection_support::List<&String>;
    let snapshot: std::sync::Arc<
        dyn for<'run, 'loan> Fn(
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
    let snapshot_label: String;
    let saved: terrane_collection_support::List<&String>;
    let after_left: String;
    let after_right: String;
    let after_label: String;
    let after: terrane_collection_support::List<&String>;
    let unused: String;
    let empty_label: String;
    let maybe: terrane_collection_support::List<&String>;
    callback = TerraneUnionF0S1447::Arm1({
        let __terrane_callable: std::sync::Arc<
            dyn for<'run, 'loan> Fn(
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
        > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
            Box::pin(keep_left(argument_0, argument_1, argument_2)) as _
        });
        __terrane_callable
    });
    if early {
        callback = TerraneUnionF0S1447::Arm2({
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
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
            > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                Box::pin(keep_right(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        });
        right = String::from("early lender");
        ignored = String::from("ignored");
        early_label = String::from("early");
        selected = __terrane_await(
                match &callback {
                    TerraneUnionF0S1447::Arm2(value) => value,
                    _ => unreachable!("flow-proven storage refinement"),
                }(&ignored, &right, &early_label, std::marker::PhantomData),
            )
            .await;
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            6 /* terrane-site: case.trn:55:25-55:26 */); __terrane_raised(selected
            .get_or_error(__terrane_index), 7 /* terrane-site: case.trn:55:16-55:27 */) })
        );
        return ();
    }
    before_left = String::from("before lender");
    before_right = String::from("before independent");
    before_label = String::from("before");
    before = __terrane_await(
            match &callback {
                TerraneUnionF0S1447::Arm1(value) => value,
                _ => unreachable!("flow-proven storage refinement"),
            }(&before_left, &before_right, &before_label, std::marker::PhantomData),
        )
        .await;
    println!("{}", terrane_scalar_support::scalar_text(&before_right));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        8 /* terrane-site: case.trn:62:19-62:20 */); __terrane_raised(before
        .get_or_error(__terrane_index), 9 /* terrane-site: case.trn:62:12-62:21 */) })
    );
    if alternate {
        callback = TerraneUnionF0S1447::Arm2({
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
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
            > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                Box::pin(keep_right(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        });
    }
    joined_left = String::from("joined left");
    joined_right = String::from("joined right");
    transient = String::from("joined");
    joined = __terrane_await(
            match (&callback, (&joined_left, &joined_right, &transient)) {
                (
                    TerraneUnionF0S1447::Arm1(callable),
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
                    TerraneUnionF0S1447::Arm2(callable),
                    (__terrane_argument_0, __terrane_argument_1, __terrane_argument_2),
                ) => {
                    callable(
                        __terrane_argument_0,
                        __terrane_argument_1,
                        __terrane_argument_2,
                        std::marker::PhantomData,
                    )
                }
                _ => unreachable!("flow-proven async callable origin"),
            },
        )
        .await;
    println!("{}", terrane_scalar_support::scalar_text(&transient));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        10 /* terrane-site: case.trn:71:19-71:20 */); __terrane_raised(joined
        .get_or_error(__terrane_index), 11 /* terrane-site: case.trn:71:12-71:21 */)
        })
    );
    snapshot = match &callback {
        TerraneUnionF0S1447::Arm1(callable) => {
            let callable = callable.clone();
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan> Fn(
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
        TerraneUnionF0S1447::Arm2(callable) => {
            let callable = callable.clone();
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan> Fn(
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
        _ => unreachable!("flow-proven async callable origin"),
    };
    snapshot_label = String::from("snapshot");
    saved = __terrane_await(
            snapshot(
                &joined_left,
                &joined_right,
                &snapshot_label,
                std::marker::PhantomData,
            ),
        )
        .await;
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        12 /* terrane-site: case.trn:75:18-75:19 */); __terrane_raised(saved
        .get_or_error(__terrane_index), 13 /* terrane-site: case.trn:75:12-75:20 */)
        })
    );
    callback = TerraneUnionF0S1447::Arm2({
        let __terrane_callable: std::sync::Arc<
            dyn for<'run, 'loan> Fn(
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
        > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
            Box::pin(keep_right(argument_0, argument_1, argument_2)) as _
        });
        __terrane_callable
    });
    after_left = String::from("after independent");
    after_right = String::from("after lender");
    after_label = String::from("after");
    after = __terrane_await(
            match &callback {
                TerraneUnionF0S1447::Arm2(value) => value,
                _ => unreachable!("flow-proven storage refinement"),
            }(&after_left, &after_right, &after_label, std::marker::PhantomData),
        )
        .await;
    println!("{}", terrane_scalar_support::scalar_text(&after_left));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        14 /* terrane-site: case.trn:83:18-83:19 */); __terrane_raised(after
        .get_or_error(__terrane_index), 15 /* terrane-site: case.trn:83:12-83:20 */)
        })
    );
    if alternate {
        callback = TerraneUnionF0S1447::Arm0({
            let __terrane_callable: std::sync::Arc<
                dyn for<'loan> Fn(
                    &'loan String,
                    &'loan String,
                    &'loan String,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'static String>,
                            > + 'loan,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |argument_0, argument_1, argument_2| {
                Box::pin(keep_neither(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        });
    }
    unused = String::from("unused input");
    empty_label = String::from("empty alternative");
    maybe = __terrane_await(
            match (&callback, (&unused, &after_right, &empty_label)) {
                (
                    TerraneUnionF0S1447::Arm0(callable),
                    (__terrane_argument_0, __terrane_argument_1, __terrane_argument_2),
                ) => {
                    let callable_future = callable(
                        __terrane_argument_0,
                        __terrane_argument_1,
                        __terrane_argument_2,
                    );
                    Box::pin(async move {
                        let value: terrane_collection_support::List<&String> = callable_future
                            .await;
                        value
                    }) as _
                }
                (
                    TerraneUnionF0S1447::Arm2(callable),
                    (__terrane_argument_0, __terrane_argument_1, __terrane_argument_2),
                ) => {
                    callable(
                        __terrane_argument_0,
                        __terrane_argument_1,
                        __terrane_argument_2,
                        std::marker::PhantomData,
                    )
                }
                _ => unreachable!("flow-proven async callable origin"),
            },
        )
        .await;
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(maybe
        .length()))
    );
}
fn main() {
    __terrane_run(async move {
        let callback: std::sync::Arc<
            dyn for<'loan> Fn(
                &'loan String,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'loan,
                    >,
                > + Send + Sync,
        >;
        let owned: String;
        let pending;
        let transferred;
        let selected: terrane_collection_support::List<&String>;
        let alias: std::sync::Arc<
            dyn for<'loan> Fn(
                &'loan String,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'loan,
                    >,
                > + Send + Sync,
        >;
        let copy: std::sync::Arc<
            dyn for<'loan> Fn(
                &'loan String,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'loan,
                    >,
                > + Send + Sync,
        >;
        let named: String;
        let named_task;
        let named_result: terrane_collection_support::List<&String>;
        let choose: std::sync::Arc<
            dyn for<'run, 'loan> Fn(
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
        let kept: String;
        let observed: String;
        let picked: terrane_collection_support::List<&String>;
        let second: std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'run String,
                &'loan String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = terrane_collection_support::List<&'loan String>,
                        > + 'run,
                    >,
                > + Send + Sync,
        >;
        let first_value: String;
        let second_value: String;
        let second_task;
        let second_result: terrane_collection_support::List<&String>;
        let inline_value: String;
        let inline_result: terrane_collection_support::List<&String>;
        let scalar: std::sync::Arc<
            dyn Fn(
                terrane_int_support::Int,
            ) -> std::pin::Pin<
                    Box<dyn Future<Output = terrane_int_support::Int> + Send>,
                > + Send + Sync,
        >;
        let contents: String;
        let lender: String;
        let wrapped: terrane_collection_support::List<&String>;
        let aggregate_task;
        let detached: terrane_collection_support::List<&String>;
        let aggregate_result: terrane_collection_support::List<&String>;
        let transient: String;
        let owned_task;
        let broad: std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'run String,
                &'loan String,
                std::marker::PhantomData<(&'run &'loan (),)>,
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
        let broad_closure: std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                terrane_collection_support::List<&'run String>,
                &'loan String,
                std::marker::PhantomData<(&'run &'loan (),)>,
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
        let mut alias_observed: Option<String> = None;
        let alias_kept: String;
        let mut closure_observed: Option<String> = None;
        let closure_kept: String;
        let mut alias_result: Option<terrane_collection_support::List<&String>> = None;
        let mut closure_result: Option<terrane_collection_support::List<&String>> = None;
        let mut original_input: Option<String> = None;
        let mut original: Option<terrane_collection_support::List<&String>> = None;
        callback = {
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'loan> Fn(
                        &'loan String,
                    ) -> std::pin::Pin<
                            Box<
                                dyn Future<
                                    Output = terrane_collection_support::List<&'loan String>,
                                > + 'loan,
                            >,
                        > + Send + Sync,
                > = std::sync::Arc::new(move |value| {
                    Box::pin(async move {
                        return terrane_collection_support::List::<
                            &String,
                        >::new(vec![value]);
                    }) as _
                });
                __terrane_callable
            }
        };
        owned = String::from("closure");
        pending = callback(&owned);
        transferred = pending;
        selected = __terrane_await(transferred).await;
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            16 /* terrane-site: case.trn:99:21-99:22 */); __terrane_raised(selected
            .get_or_error(__terrane_index), 17 /* terrane-site: case.trn:99:12-99:23 */) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&owned));
        alias = {
            let __terrane_callable: std::sync::Arc<
                dyn for<'loan> Fn(
                    &'loan String,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'loan,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |argument_0| {
                Box::pin(pick(argument_0)) as _
            });
            __terrane_callable
        };
        copy = alias.clone();
        named = String::from("alias");
        named_task = copy(&named);
        named_result = __terrane_await(named_task).await;
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            18 /* terrane-site: case.trn:107:25-107:26 */);
            __terrane_raised(named_result.get_or_error(__terrane_index),
            19 /* terrane-site: case.trn:107:12-107:27 */) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&named));
        choose = {
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan> Fn(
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
                > = std::sync::Arc::new(move |retained, transient_2, _| {
                    Box::pin(async move {
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&* transient_2)
                        );
                        return terrane_collection_support::List::<
                            &String,
                        >::new(vec![retained]);
                    }) as _
                });
                __terrane_callable
            }
        };
        kept = String::from("lender");
        observed = String::from("not retained");
        picked = __terrane_await(choose(&kept, &observed, std::marker::PhantomData))
            .await;
        println!("{}", terrane_scalar_support::scalar_text(&observed));
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            20 /* terrane-site: case.trn:117:19-117:20 */); __terrane_raised(picked
            .get_or_error(__terrane_index), 21 /* terrane-site: case.trn:117:12-117:21 */) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&kept));
        second = {
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'run String,
                    &'loan String,
                    std::marker::PhantomData<(&'run &'loan (),)>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = terrane_collection_support::List<&'loan String>,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |argument_0, argument_1, _| {
                Box::pin(pick_second(argument_0, argument_1)) as _
            });
            __terrane_callable
        };
        first_value = String::from("first input");
        second_value = String::from("second input");
        second_task = second(&first_value, &second_value, std::marker::PhantomData);
        second_result = __terrane_await(second_task).await;
        println!("{}", terrane_scalar_support::scalar_text(&first_value));
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            22 /* terrane-site: case.trn:126:26-126:27 */);
            __terrane_raised(second_result.get_or_error(__terrane_index),
            23 /* terrane-site: case.trn:126:12-126:28 */) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&second_value));
        inline_value = String::from("inline");
        inline_result = __terrane_await(
                {
                    {
                        let __terrane_callable: std::sync::Arc<
                            dyn for<'loan> Fn(
                                &'loan String,
                            ) -> std::pin::Pin<
                                    Box<
                                        dyn Future<
                                            Output = terrane_collection_support::List<&'loan String>,
                                        > + 'loan,
                                    >,
                                > + Send + Sync,
                        > = std::sync::Arc::new(move |item| {
                            Box::pin(async move {
                                return terrane_collection_support::List::<
                                    &String,
                                >::new(vec![item]);
                            }) as _
                        });
                        __terrane_callable
                    }
                }(&inline_value),
            )
            .await;
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            24 /* terrane-site: case.trn:133:26-133:27 */);
            __terrane_raised(inline_result.get_or_error(__terrane_index),
            25 /* terrane-site: case.trn:133:12-133:28 */) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&inline_value));
        scalar = {
            std::sync::Arc::new(move |
                value: terrane_int_support::Int,
            | -> std::pin::Pin<
                Box<dyn Future<Output = terrane_int_support::Int> + Send>,
            > {
                Box::pin(async move {
                    return value.clone();
                })
            })
        };
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_await(scalar(terrane_int_support::Int::from(7_i128)))
            . await)
        );
        __terrane_await(trial(false)).await;
        __terrane_await(trial(true)).await;
        __terrane_await(switching(false, false)).await;
        __terrane_await(switching(true, false)).await;
        __terrane_await(switching(false, true)).await;
        contents = String::from("aggregate input");
        lender = String::from("aggregate lender");
        wrapped = wrap(&contents);
        aggregate_task = keep_last(wrapped.clone(), &lender);
        detached = wrapped;
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(detached
            .length()))
        );
        aggregate_result = __terrane_await(aggregate_task).await;
        println!("{}", terrane_scalar_support::scalar_text(&contents));
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            26 /* terrane-site: case.trn:154:29-154:30 */);
            __terrane_raised(aggregate_result.get_or_error(__terrane_index),
            27 /* terrane-site: case.trn:154:12-154:31 */) })
        );
        transient = String::from("owned completion input");
        owned_task = observe_contents(wrap(&transient));
        __terrane_await(owned_task).await;
        println!("{}", terrane_scalar_support::scalar_text(&transient));
        broad = {
            let callable = second.clone();
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan> Fn(
                        &'run String,
                        &'loan String,
                        std::marker::PhantomData<(&'run &'loan (),)>,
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
                > = std::sync::Arc::new(move |argument_0, argument_1, _| {
                    {
                        let callable_future = callable(
                            argument_0,
                            argument_1,
                            std::marker::PhantomData,
                        );
                        Box::pin(async move { Ok(callable_future.await) }) as _
                    }
                });
                __terrane_callable
            }
        };
        broad_closure = {
            let callable = {
                {
                    let __terrane_callable: std::sync::Arc<
                        dyn for<'run, 'loan> Fn(
                            terrane_collection_support::List<&'run String>,
                            &'loan String,
                            std::marker::PhantomData<(&'run &'loan (),)>,
                        ) -> std::pin::Pin<
                                Box<
                                    dyn Future<
                                        Output = terrane_collection_support::List<&'loan String>,
                                    > + 'run,
                                >,
                            > + Send + Sync,
                    > = std::sync::Arc::new(move |observed, kept, _| {
                        Box::pin(async move {
                            println!(
                                "{}",
                                terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(observed
                                .length()))
                            );
                            return terrane_collection_support::List::<
                                &String,
                            >::new(vec![kept]);
                        }) as _
                    });
                    __terrane_callable
                }
            };
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan> Fn(
                        terrane_collection_support::List<&'run String>,
                        &'loan String,
                        std::marker::PhantomData<(&'run &'loan (),)>,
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
                > = std::sync::Arc::new(move |argument_0, argument_1, _| {
                    {
                        let callable_future = callable(
                            argument_0,
                            argument_1,
                            std::marker::PhantomData,
                        );
                        Box::pin(async move { Ok(callable_future.await) }) as _
                    }
                });
                __terrane_callable
            }
        };
        let _ = alias_observed.insert(String::from("widened alias input"));
        alias_kept = String::from("widened alias lender");
        let _ = closure_observed.insert(String::from("widened closure input"));
        closure_kept = String::from("widened closure lender");
        let __terrane_completion_0: TerraneCompletion<()> = async {
            let __terrane_try_0: TerraneCompletion<()> = async {
                let _ = alias_result
                    .insert(
                        __terrane_traced_completion!(
                            __terrane_await(broad(alias_observed.as_ref()
                            .expect("flow-proven available binding"), &alias_kept,
                            std::marker::PhantomData)). await, 28 /* terrane-site: case.trn:170:30-170:65 */
                        ),
                    );
                println!(
                    "{}", terrane_scalar_support::scalar_text(&alias_observed.take()
                    .expect("flow-proven availability"))
                );
                println!(
                    "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
                    __terrane_raised_completion!(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                    29 /* terrane-site: case.trn:172:29-172:30 */);
                    __terrane_raised_completion!(alias_result.as_ref()
                    .expect("flow-proven available binding")
                    .get_or_error(__terrane_index), 30 /* terrane-site: case.trn:172:16-172:31 */) })
                );
                let _ = closure_result
                    .insert(
                        __terrane_traced_completion!(
                            __terrane_await(broad_closure(wrap(closure_observed.as_ref()
                            .expect("flow-proven available binding")), &closure_kept,
                            std::marker::PhantomData)). await, 31 /* terrane-site: case.trn:174:32-174:87 */
                        ),
                    );
                println!(
                    "{}", terrane_scalar_support::scalar_text(&closure_observed.take()
                    .expect("flow-proven availability"))
                );
                println!(
                    "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
                    __terrane_raised_completion!(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                    32 /* terrane-site: case.trn:176:31-176:32 */);
                    __terrane_raised_completion!(closure_result.as_ref()
                    .expect("flow-proven available binding")
                    .get_or_error(__terrane_index), 33 /* terrane-site: case.trn:176:16-176:33 */) })
                );
                let _ = original_input.insert(String::from("original alias"));
                let _ = original
                    .insert(
                        __terrane_await(
                                second(
                                    original_input
                                        .as_ref()
                                        .expect("flow-proven available binding"),
                                    &alias_kept,
                                    std::marker::PhantomData,
                                ),
                            )
                            .await,
                    );
                println!(
                    "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
                    __terrane_raised_completion!(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                    34 /* terrane-site: case.trn:180:25-180:26 */);
                    __terrane_raised_completion!(original.as_ref()
                    .expect("flow-proven available binding")
                    .get_or_error(__terrane_index), 35 /* terrane-site: case.trn:180:16-180:27 */) })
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
                        __terrane_handled_0 = true;
                        println!("{}", String::from("unexpected error"));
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
    });
}
