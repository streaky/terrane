// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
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
                Option<&'run &'loan ()>,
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
                Option<&'run &'loan ()>,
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
            "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(selected
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:19:12-19:23 */)), 0 /* terrane-site: case.trn:19:12-19:23 */))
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
            "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(named_result
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            1 /* terrane-site: case.trn:27:12-27:27 */)), 1 /* terrane-site: case.trn:27:12-27:27 */))
        );
        println!("{}", terrane_scalar_support::scalar_text(&named));
        choose = {
            {
                let __terrane_callable: std::sync::Arc<
                    dyn for<'run, 'loan> Fn(
                        &'loan String,
                        &'run String,
                        Option<&'run &'loan ()>,
                    ) -> std::pin::Pin<
                            Box<
                                dyn Future<
                                    Output = terrane_collection_support::List<&'loan String>,
                                > + 'run,
                            >,
                        > + Send + Sync,
                > = std::sync::Arc::new(move |retained, transient, _| {
                    Box::pin(async move {
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&* transient)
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
        picked = __terrane_await(choose(&kept, &observed, None)).await;
        println!("{}", terrane_scalar_support::scalar_text(&observed));
        println!(
            "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(picked
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            2 /* terrane-site: case.trn:37:12-37:21 */)), 2 /* terrane-site: case.trn:37:12-37:21 */))
        );
        println!("{}", terrane_scalar_support::scalar_text(&kept));
        second = {
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'run String,
                    &'loan String,
                    Option<&'run &'loan ()>,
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
        second_task = second(&first_value, &second_value, None);
        second_result = __terrane_await(second_task).await;
        println!("{}", terrane_scalar_support::scalar_text(&first_value));
        println!(
            "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(second_result
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            3 /* terrane-site: case.trn:46:12-46:28 */)), 3 /* terrane-site: case.trn:46:12-46:28 */))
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
            "{}", terrane_scalar_support::scalar_text(&* __terrane_raised(inline_result
            .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            4 /* terrane-site: case.trn:53:12-53:28 */)), 4 /* terrane-site: case.trn:53:12-53:28 */))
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
    });
}
