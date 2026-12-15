// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF0S1816<A0, A1, A2> {
    Arm0(A0),
    Arm1(A1),
    Arm2(A2),
}
fn wrap<'loan_arg0: 'loan_result, 'loan_result>(
    item: &'loan_arg0 String,
) -> terrane_collection_support::List<&'loan_result String> {
    return terrane_collection_support::List::<&String>::new(vec![item]);
}
async fn inspect(
    data: terrane_collection_support::List<terrane_collection_support::List<&String>>,
) {
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_receiver_index_0 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:9:12-9:19 */);
        __terrane_raised(((__terrane_receiver_index_0 as i128) < data.length())
        .then_some(()).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_0)),
        0 /* terrane-site: case.trn:9:12-9:19 */); { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: case.trn:9:20-9:21 */);
        __terrane_raised(__terrane_raised(data.get(__terrane_receiver_index_0)
        .ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_0)),
        0 /* terrane-site: case.trn:9:12-9:19 */).get_or_error(__terrane_index),
        2 /* terrane-site: case.trn:9:12-9:22 */) } })
    );
}
pub trait ObserverProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn ObserverProtocol>;
    fn separate_box(&self) -> Box<dyn ObserverProtocol>;
    fn inspect<'loan_run, 'loan_arg0: 'loan_run>(
        &'loan_run self,
        data: terrane_collection_support::List<
            terrane_collection_support::List<&'loan_arg0 String>,
        >,
    ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'loan_run>>;
}
impl Clone for Box<dyn ObserverProtocol> {
    fn clone(&self) -> Self {
        ObserverProtocol::clone_box(&**self)
    }
}
pub struct Observer(Box<dyn ObserverProtocol>);
impl Clone for Observer {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl Observer {
    pub async fn inspect<'loan_run, 'loan_arg0: 'loan_run>(
        &'loan_run self,
        data: terrane_collection_support::List<
            terrane_collection_support::List<&'loan_arg0 String>,
        >,
    ) {
        self.0.inspect(data).await
    }
}
#[derive(Clone)]
pub struct Concrete {}
impl Concrete {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub async fn inspect(
        &self,
        data: terrane_collection_support::List<terrane_collection_support::List<&String>>,
    ) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_receiver_index_1
            =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            3 /* terrane-site: case.trn:16:16-16:23 */);
            __terrane_raised(((__terrane_receiver_index_1 as i128) < data.length())
            .then_some(()).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_1)),
            3 /* terrane-site: case.trn:16:16-16:23 */); { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            4 /* terrane-site: case.trn:16:24-16:25 */);
            __terrane_raised(__terrane_raised(data.get(__terrane_receiver_index_1)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_1)),
            3 /* terrane-site: case.trn:16:16-16:23 */).get_or_error(__terrane_index),
            5 /* terrane-site: case.trn:16:16-16:26 */) } })
        );
    }
    pub async fn __terrane_shared_async_inspect(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        data: terrane_collection_support::List<terrane_collection_support::List<&String>>,
    ) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_receiver_index_2
            =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            3 /* terrane-site: case.trn:16:16-16:23 */);
            __terrane_raised(((__terrane_receiver_index_2 as i128) < data.length())
            .then_some(()).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_2)),
            3 /* terrane-site: case.trn:16:16-16:23 */); { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            4 /* terrane-site: case.trn:16:24-16:25 */);
            __terrane_raised(__terrane_raised(data.get(__terrane_receiver_index_2)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_2)),
            3 /* terrane-site: case.trn:16:16-16:23 */).get_or_error(__terrane_index),
            5 /* terrane-site: case.trn:16:16-16:26 */) } })
        );
    }
}
impl ObserverProtocol for Concrete {
    fn clone_box(&self) -> Box<dyn ObserverProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn ObserverProtocol> {
        Box::new(self.clone())
    }
    fn inspect<'loan_run, 'loan_arg0: 'loan_run>(
        &'loan_run self,
        data: terrane_collection_support::List<
            terrane_collection_support::List<&'loan_arg0 String>,
        >,
    ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'loan_run>> {
        Box::pin(async move { Concrete::inspect(&*self, data).await })
    }
}
impl From<Concrete> for Observer {
    fn from(value: Concrete) -> Self {
        Self(Box::new(value))
    }
}
async fn through_alias() {
    let owner: String;
    let inner: terrane_collection_support::List<&String>;
    let deep: terrane_collection_support::List<
        terrane_collection_support::List<&String>,
    >;
    let copied: std::sync::Arc<
        dyn for<'loan> Fn(
            terrane_collection_support::List<
                terrane_collection_support::List<&'loan String>,
            >,
        ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'loan>> + Send + Sync,
    >;
    let task;
    owner = String::from("alias owner");
    inner = wrap(&owner);
    deep = terrane_collection_support::List::<
        terrane_collection_support::List<&String>,
    >::new(vec![inner]);
    copied = {
        let __terrane_callable: std::sync::Arc<
            dyn for<'loan> Fn(
                terrane_collection_support::List<
                    terrane_collection_support::List<&'loan String>,
                >,
            ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'loan>> + Send + Sync,
        > = std::sync::Arc::new(move |argument_0| {
            Box::pin(inspect(argument_0)) as _
        });
        __terrane_callable
    };
    task = copied(deep);
    __terrane_await(task).await;
    println!("{}", terrane_scalar_support::scalar_text(&owner));
}
async fn through_closure() {
    let owner: String;
    let inner: terrane_collection_support::List<&String>;
    let deep: terrane_collection_support::List<
        terrane_collection_support::List<&String>,
    >;
    let callback: std::sync::Arc<
        dyn for<'loan> Fn(
            terrane_collection_support::List<
                terrane_collection_support::List<&'loan String>,
            >,
        ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'loan>> + Send + Sync,
    >;
    let task;
    owner = String::from("closure owner");
    inner = wrap(&owner);
    deep = terrane_collection_support::List::<
        terrane_collection_support::List<&String>,
    >::new(vec![inner]);
    callback = {
        {
            let __terrane_callable: std::sync::Arc<
                dyn for<'loan> Fn(
                    terrane_collection_support::List<
                        terrane_collection_support::List<&'loan String>,
                    >,
                ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'loan>> + Send + Sync,
            > = std::sync::Arc::new(move |data| {
                Box::pin(async move {
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&* { let
                        __terrane_receiver_index_3 =
                        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                        6 /* terrane-site: case.trn:32:16-32:23 */);
                        __terrane_raised(((__terrane_receiver_index_3 as i128) < data
                        .length()).then_some(()).ok_or_else(| |
                        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_3)),
                        6 /* terrane-site: case.trn:32:16-32:23 */); { let
                        __terrane_index =
                        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                        7 /* terrane-site: case.trn:32:24-32:25 */);
                        __terrane_raised(__terrane_raised(data
                        .get(__terrane_receiver_index_3).ok_or_else(| |
                        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_3)),
                        6 /* terrane-site: case.trn:32:16-32:23 */)
                        .get_or_error(__terrane_index), 8 /* terrane-site: case.trn:32:16-32:26 */) } })
                    );
                    ()
                }) as _
            });
            __terrane_callable
        }
    };
    task = callback(deep);
    __terrane_await(task).await;
    println!("{}", terrane_scalar_support::scalar_text(&owner));
}
async fn through_interface() {
    let owner: String;
    let inner: terrane_collection_support::List<&String>;
    let deep: terrane_collection_support::List<
        terrane_collection_support::List<&String>,
    >;
    let observer_box: Observer;
    let task;
    owner = String::from("interface owner");
    inner = wrap(&owner);
    deep = terrane_collection_support::List::<
        terrane_collection_support::List<&String>,
    >::new(vec![inner]);
    observer_box = <Observer>::from(Concrete::terrane_construct());
    task = {
        let __terrane_shared_argument_0 = deep;
        let __terrane_shared_argument_1 = __terrane_shared_argument_0;
        observer_box.inspect(__terrane_shared_argument_1)
    };
    __terrane_await(task).await;
    println!("{}", terrane_scalar_support::scalar_text(&owner));
}
async fn through_bound_method() {
    let owner: String;
    let inner: terrane_collection_support::List<&String>;
    let deep: terrane_collection_support::List<
        terrane_collection_support::List<&String>,
    >;
    let observer_box: Observer;
    let copied: std::sync::Arc<
        dyn for<'loan> Fn(
            terrane_collection_support::List<
                terrane_collection_support::List<&'loan String>,
            >,
        ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'loan>> + Send + Sync,
    >;
    let task;
    owner = String::from("bound owner");
    inner = wrap(&owner);
    deep = terrane_collection_support::List::<
        terrane_collection_support::List<&String>,
    >::new(vec![inner]);
    observer_box = <Observer>::from(Concrete::terrane_construct());
    copied = {
        let receiver = std::sync::Arc::new(observer_box);
        {
            let __terrane_callable: std::sync::Arc<
                dyn for<'loan> Fn(
                    terrane_collection_support::List<
                        terrane_collection_support::List<&'loan String>,
                    >,
                ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'loan>> + Send + Sync,
            > = std::sync::Arc::new(move |argument_0| {
                let receiver = receiver.clone();
                Box::pin(async move { receiver.inspect(argument_0).await }) as _
            });
            __terrane_callable
        }
    };
    task = copied(deep);
    __terrane_await(task).await;
    println!("{}", terrane_scalar_support::scalar_text(&owner));
}
async fn pick_left<'loan_arg0: 'loan_result, 'loan_result>(
    left: &'loan_arg0 String,
    middle: &String,
    right: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&middle, &right);
    return terrane_collection_support::List::<&String>::new(vec![left]);
}
async fn pick_middle<'loan_arg1: 'loan_result, 'loan_result>(
    left: &String,
    middle: &'loan_arg1 String,
    right: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&left, &right);
    return terrane_collection_support::List::<&String>::new(vec![middle]);
}
async fn pick_right<'loan_arg2: 'loan_result, 'loan_result>(
    left: &String,
    middle: &String,
    right: &'loan_arg2 String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = (&left, &middle);
    return terrane_collection_support::List::<&String>::new(vec![right]);
}
async fn through_capture(position: terrane_int_support::Int) {
    let left: String;
    let middle: String;
    let right: String;
    let mut callback: TerraneUnionF0S1816<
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
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'run String,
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
        >,
    >;
    let invoke: std::sync::Arc<
        dyn Fn() -> std::pin::Pin<Box<dyn Future<Output = ()>>> + Send + Sync,
    >;
    left = String::from("left");
    middle = String::from("middle");
    right = String::from("right");
    callback = TerraneUnionF0S1816::Arm0({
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
            Box::pin(pick_left(argument_0, argument_1, argument_2)) as _
        });
        __terrane_callable
    });
    if position == terrane_int_support::Int::from(1_i128) {
        callback = TerraneUnionF0S1816::Arm1({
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
                Box::pin(pick_middle(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        });
    }
    if position == terrane_int_support::Int::from(2_i128) {
        callback = TerraneUnionF0S1816::Arm2({
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'run String,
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
            > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                Box::pin(pick_right(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        });
    }
    invoke = {
        let callback = callback.clone();
        let left = left.clone();
        let middle = middle.clone();
        let right = right.clone();
        std::sync::Arc::new(move || -> std::pin::Pin<Box<dyn Future<Output = ()>>> {
            let callback = callback.clone();
            let left = left.clone();
            let middle = middle.clone();
            let right = right.clone();
            Box::pin(async move {
                let result: terrane_collection_support::List<&String>;
                result = __terrane_await(
                        match (&callback, (&left, &middle, &right)) {
                            (
                                TerraneUnionF0S1816::Arm0(callable),
                                (
                                    __terrane_argument_0,
                                    __terrane_argument_1,
                                    __terrane_argument_2,
                                ),
                            ) => {
                                callable(
                                    __terrane_argument_0,
                                    __terrane_argument_1,
                                    __terrane_argument_2,
                                    std::marker::PhantomData,
                                )
                            }
                            (
                                TerraneUnionF0S1816::Arm1(callable),
                                (
                                    __terrane_argument_0,
                                    __terrane_argument_1,
                                    __terrane_argument_2,
                                ),
                            ) => {
                                callable(
                                    __terrane_argument_0,
                                    __terrane_argument_1,
                                    __terrane_argument_2,
                                    std::marker::PhantomData,
                                )
                            }
                            (
                                TerraneUnionF0S1816::Arm2(callable),
                                (
                                    __terrane_argument_0,
                                    __terrane_argument_1,
                                    __terrane_argument_2,
                                ),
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
                println!(
                    "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
                    __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                    9 /* terrane-site: case.trn:76:23-76:24 */);
                    __terrane_raised(result.get_or_error(__terrane_index),
                    10 /* terrane-site: case.trn:76:16-76:25 */) })
                );
                ()
            })
        })
    };
    __terrane_await(invoke()).await;
}
async fn through_transferable() {
    __terrane_group_frame(async move {
            let callback: std::sync::Arc<
                dyn Fn(
                    terrane_int_support::Int,
                ) -> std::pin::Pin<
                        Box<dyn Future<Output = terrane_int_support::Int> + Send>,
                    > + Send + Sync,
            >;
            let invoke: std::sync::Arc<
                dyn Fn(
                ) -> std::pin::Pin<
                        Box<dyn Future<Output = terrane_int_support::Int> + Send>,
                    > + Send + Sync,
            >;
            let group: TerraneTaskGroup<terrane_int_support::Int>;
            let outcomes: terrane_collection_support::List<
                TerraneTaskOutcome<terrane_int_support::Int>,
            >;
            let value: Option<terrane_int_support::Int>;
            callback = {
                std::sync::Arc::new(move |
                    value_2: terrane_int_support::Int,
                | -> std::pin::Pin<
                    Box<dyn Future<Output = terrane_int_support::Int> + Send>,
                > {
                    Box::pin(async move {
                        return value_2.clone();
                    })
                })
            };
            invoke = {
                let callback = callback.clone();
                std::sync::Arc::new(move || -> std::pin::Pin<
                    Box<dyn Future<Output = terrane_int_support::Int> + Send>,
                > {
                    let callback = callback.clone();
                    Box::pin(async move {
                        return __terrane_await(
                                callback(terrane_int_support::Int::from(42_i128)),
                            )
                            .await;
                    })
                })
            };
            group = TerraneTaskGroup::<terrane_int_support::Int>::new();
            {
                let __terrane_child = {
                    let __terrane_scope = group.scope();
                    let __terrane_cancel = __terrane_scope.cancellation();
                    let __terrane_deadline = __terrane_scope.deadline.clone();
                    let __terrane_spawned_task = invoke();
                    TerraneScopedTask::spawn(async move {
                        match __terrane_cancellable(
                                __terrane_spawned_task,
                                __terrane_cancel,
                                __terrane_deadline,
                            )
                            .await
                        {
                            Some(value) => TerraneTaskResult::Completed(value),
                            None => TerraneTaskResult::Cancelled,
                        }
                    })
                };
                group.spawn(__terrane_child);
            };
            outcomes = __terrane_await(std::boxed::Box::pin(group.prepare_drain()))
                .await;
            value = {
                let __terrane_index = __terrane_raised(
                    terrane_collection_support::index_from_int(
                        &terrane_int_support::Int::from(0_i128),
                    ),
                    11 /* terrane-site: case.trn:87:22-87:23 */,
                );
                __terrane_raised(
                    outcomes.get_or_error(__terrane_index),
                    12 /* terrane-site: case.trn:87:13-87:24 */,
                )
            }
                .value
                .clone();
            if (&value).is_some() {
                println!(
                    "{}", terrane_scalar_support::scalar_text(&match &value { Some(value)
                    => value, _ => unreachable!("flow-proven storage refinement") })
                );
            } else {
                println!("{}", String::from("missing result"));
            }
        })
        .await
}
fn main() {
    __terrane_run(async move {
        __terrane_await(through_alias()).await;
        __terrane_await(through_closure()).await;
        __terrane_await(through_interface()).await;
        __terrane_await(through_bound_method()).await;
        __terrane_await(through_capture(terrane_int_support::Int::from(0_i128))).await;
        __terrane_await(through_capture(terrane_int_support::Int::from(1_i128))).await;
        __terrane_await(through_capture(terrane_int_support::Int::from(2_i128))).await;
        __terrane_await(through_transferable()).await;
    });
}
