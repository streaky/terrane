// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF0S771<A0, A1> {
    Arm0(A0),
    Arm1(A1),
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF0S801<A0, A1> {
    Arm0(A0),
    Arm1(A1),
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF0S1473<A0, A1> {
    Arm0(A0),
    Arm1(A1),
}
async fn pick_first<'loan_arg0: 'loan_result, 'loan_result>(
    first: &'loan_arg0 String,
    second: &String,
    spare: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&second, &spare);
    return terrane_collection_support::List::<&String>::new(vec![first]);
}
async fn pick_second<'loan_arg1: 'loan_result, 'loan_result>(
    first: &String,
    second: &'loan_arg1 String,
    spare: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&first, &spare);
    return terrane_collection_support::List::<&String>::new(vec![second]);
}
async fn homogeneous() {
    let first: String;
    let second: String;
    let spare: String;
    let choices: terrane_collection_support::List<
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
    let pending;
    let result: terrane_collection_support::List<&String>;
    let independent: String;
    let released: String;
    first = String::from("one");
    second = String::from("two");
    spare = String::from("spare");
    choices = terrane_collection_support::List::<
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
    >::new(
        vec![
            { let __terrane_callable : std::sync::Arc < dyn for <'run, 'loan > Fn(&'run
            String, &'loan String, &'run String, std::marker::PhantomData < (&'run
            &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List <&'loan String >> + 'run >> + Send + Sync >
            = std::sync::Arc::new(move | argument_0, argument_1, argument_2, _ | {
            Box::pin(pick_second(argument_0, argument_1, argument_2)) as _ });
            __terrane_callable }, { let __terrane_callable : std::sync::Arc < dyn for
            <'run, 'loan > Fn(&'run String, &'loan String, &'run String,
            std::marker::PhantomData < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn
            Future < Output = terrane_collection_support::List <&'loan String >> + 'run
            >> + Send + Sync > = std::sync::Arc::new(move | argument_0, argument_1,
            argument_2, _ | { Box::pin(pick_second(argument_0, argument_1, argument_2))
            as _ }); __terrane_callable }
        ],
    );
    pending = {
        let __terrane_index = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            0 /* terrane-site: case.trn:16:23-16:24 */,
        );
        __terrane_raised(
            choices.get_or_error(__terrane_index),
            1 /* terrane-site: case.trn:16:15-16:25 */,
        )
    }(&first, &second, &spare, std::marker::PhantomData);
    result = __terrane_await(pending).await;
    independent = first;
    println!("{}", terrane_scalar_support::scalar_text(&independent));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:20:19-20:20 */); __terrane_raised(result
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:20:12-20:21 */) })
    );
    released = second;
    println!("{}", terrane_scalar_support::scalar_text(&released));
}
async fn mixed(flag: bool) {
    let first: String;
    let second: String;
    let spare: String;
    let choices: terrane_collection_support::List<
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
    let alias: terrane_collection_support::List<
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
    let mut direct_first: TerraneUnionF0S771<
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
    let mut indexed_first: TerraneUnionF0S801<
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
    let out_a: terrane_collection_support::List<&String>;
    let out_b: terrane_collection_support::List<&String>;
    let independent: String;
    first = String::from("one");
    second = String::from("two");
    spare = String::from("spare");
    choices = terrane_collection_support::List::<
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
    >::new(
        vec![
            { let __terrane_callable : std::sync::Arc < dyn for <'run, 'loan > Fn(&'run
            String, &'loan String, &'run String, std::marker::PhantomData < (&'run
            &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List <&'loan String >> + 'run >> + Send + Sync >
            = std::sync::Arc::new(move | argument_0, argument_1, argument_2, _ | {
            Box::pin(pick_second(argument_0, argument_1, argument_2)) as _ });
            __terrane_callable }
        ],
    );
    alias = choices;
    direct_first = TerraneUnionF0S771::Arm0({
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
            Box::pin(pick_first(argument_0, argument_1, argument_2)) as _
        });
        __terrane_callable
    });
    indexed_first = TerraneUnionF0S801::Arm1({
        let __terrane_index = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            4 /* terrane-site: case.trn:31:27-31:28 */,
        );
        __terrane_raised(
            alias.get_or_error(__terrane_index),
            5 /* terrane-site: case.trn:31:21-31:29 */,
        )
    });
    if flag {
        direct_first = TerraneUnionF0S771::Arm1({
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                ),
                6 /* terrane-site: case.trn:33:30-33:31 */,
            );
            __terrane_raised(
                alias.get_or_error(__terrane_index),
                7 /* terrane-site: case.trn:33:24-33:32 */,
            )
        });
        indexed_first = TerraneUnionF0S801::Arm0({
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
                Box::pin(pick_first(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        });
    }
    out_a = __terrane_await(
            match (&direct_first, (&first, &second, &spare)) {
                (
                    TerraneUnionF0S771::Arm0(callable),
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
                    TerraneUnionF0S771::Arm1(callable),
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
    out_b = __terrane_await(
            match (&indexed_first, (&first, &second, &spare)) {
                (
                    TerraneUnionF0S801::Arm0(callable),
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
                    TerraneUnionF0S801::Arm1(callable),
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
    independent = spare;
    println!("{}", terrane_scalar_support::scalar_text(&independent));
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        8 /* terrane-site: case.trn:39:18-39:19 */); __terrane_raised(out_a
        .get_or_error(__terrane_index), 9 /* terrane-site: case.trn:39:12-39:20 */)
        }), String::from(" "), terrane_scalar_support::scalar_text(&* { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        10 /* terrane-site: case.trn:39:33-39:34 */); __terrane_raised(out_b
        .get_or_error(__terrane_index), 11 /* terrane-site: case.trn:39:27-39:35 */)
        })
    );
}
async fn collection(index: terrane_int_support::Int) {
    let first: String;
    let second: String;
    let spare: String;
    let choices: terrane_collection_support::List<
        std::sync::Arc<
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
        >,
    >;
    let result: terrane_collection_support::List<&String>;
    let independent: String;
    first = String::from("one");
    second = String::from("two");
    spare = String::from("spare");
    choices = terrane_collection_support::List::<
        std::sync::Arc<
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
        >,
    >::new(
        vec![
            { let __terrane_callable : std::sync::Arc < dyn for <'run, 'loan > Fn(&'loan
            String, &'loan String, &'run String, std::marker::PhantomData < (&'run
            &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List <&'loan String >> + 'run >> + Send + Sync >
            = std::sync::Arc::new(move | argument_0, argument_1, argument_2, _ | {
            Box::pin(pick_first(argument_0, argument_1, argument_2)) as _ });
            __terrane_callable }, { let __terrane_callable : std::sync::Arc < dyn for
            <'run, 'loan > Fn(&'loan String, &'loan String, &'run String,
            std::marker::PhantomData < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn
            Future < Output = terrane_collection_support::List <&'loan String >> + 'run
            >> + Send + Sync > = std::sync::Arc::new(move | argument_0, argument_1,
            argument_2, _ | { Box::pin(pick_second(argument_0, argument_1, argument_2))
            as _ }); __terrane_callable }
        ],
    );
    result = __terrane_await(
            {
                let __terrane_index = __terrane_raised(
                    terrane_collection_support::index_from_int(&index.clone()),
                    12 /* terrane-site: case.trn:46:29-46:34 */,
                );
                __terrane_raised(
                    choices.get_or_error(__terrane_index),
                    13 /* terrane-site: case.trn:46:21-46:35 */,
                )
            }(&first, &second, &spare, std::marker::PhantomData),
        )
        .await;
    independent = spare;
    println!("{}", terrane_scalar_support::scalar_text(&independent));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        14 /* terrane-site: case.trn:49:19-49:20 */); __terrane_raised(result
        .get_or_error(__terrane_index), 15 /* terrane-site: case.trn:49:12-49:21 */)
        })
    );
}
async fn stored_join(flag: bool) {
    let first: String;
    let second: String;
    let spare: String;
    let mut callback: TerraneUnionF0S1473<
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
    let choices: terrane_collection_support::List<
        std::sync::Arc<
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
        >,
    >;
    let alias: terrane_collection_support::List<
        std::sync::Arc<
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
        >,
    >;
    let copy: std::sync::Arc<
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
    let result: terrane_collection_support::List<&String>;
    let independent: String;
    first = String::from("one");
    second = String::from("two");
    spare = String::from("spare");
    callback = TerraneUnionF0S1473::Arm0({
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
            Box::pin(pick_first(argument_0, argument_1, argument_2)) as _
        });
        __terrane_callable
    });
    if flag {
        callback = TerraneUnionF0S1473::Arm1({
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
                Box::pin(pick_second(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        });
    }
    choices = terrane_collection_support::List::<
        std::sync::Arc<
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
        >,
    >::new(
        vec![
            match &callback { TerraneUnionF0S1473::Arm0(callable) => { let callable =
            callable.clone(); { let __terrane_callable : std::sync::Arc < dyn for < 'run,
            'loan > Fn(&'loan String, &'loan String, &'run String,
            std::marker::PhantomData < (&'run &'loan(),) >) -> std::pin::Pin < Box < dyn
            Future < Output = terrane_collection_support::List < &'loan String > > + 'run
            > > + Send + Sync > = std::sync::Arc::new(move | argument_0, argument_1,
            argument_2, _ | { callable(argument_0, argument_1, argument_2,
            std::marker::PhantomData) }); __terrane_callable } },
            TerraneUnionF0S1473::Arm1(callable) => { let callable = callable.clone(); {
            let __terrane_callable : std::sync::Arc < dyn for < 'run, 'loan > Fn(&'loan
            String, &'loan String, &'run String, std::marker::PhantomData < (&'run
            &'loan(),) >) -> std::pin::Pin < Box < dyn Future < Output =
            terrane_collection_support::List < &'loan String > > + 'run > > + Send + Sync
            > = std::sync::Arc::new(move | argument_0, argument_1, argument_2, _ | {
            callable(argument_0, argument_1, argument_2, std::marker::PhantomData) });
            __terrane_callable } }, }
        ],
    );
    alias = choices;
    copy = {
        let __terrane_index = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            16 /* terrane-site: case.trn:60:18-60:19 */,
        );
        __terrane_raised(
            alias.get_or_error(__terrane_index),
            17 /* terrane-site: case.trn:60:12-60:20 */,
        )
    };
    callback = TerraneUnionF0S1473::Arm0({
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
            Box::pin(pick_first(argument_0, argument_1, argument_2)) as _
        });
        __terrane_callable
    });
    let _ = &callback;
    result = __terrane_await(copy(&first, &second, &spare, std::marker::PhantomData))
        .await;
    independent = spare;
    println!("{}", terrane_scalar_support::scalar_text(&independent));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        18 /* terrane-site: case.trn:65:19-65:20 */); __terrane_raised(result
        .get_or_error(__terrane_index), 19 /* terrane-site: case.trn:65:12-65:21 */)
        })
    );
}
fn main() {
    __terrane_run(async move {
        __terrane_await(homogeneous()).await;
        __terrane_await(mixed(false)).await;
        __terrane_await(mixed(true)).await;
        __terrane_await(collection(terrane_int_support::Int::from(0_i128))).await;
        __terrane_await(collection(terrane_int_support::Int::from(1_i128))).await;
        __terrane_await(stored_join(false)).await;
        __terrane_await(stored_join(true)).await;
    });
}
