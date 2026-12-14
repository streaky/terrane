// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
async fn pick<'loan_arg0: 'loan_result, 'loan_result>(
    source: &'loan_arg0 String,
) -> terrane_collection_support::List<&'loan_result String> {
    return terrane_collection_support::List::<&String>::new(vec![source]);
}
async fn forward<'loan_arg0: 'loan_result, 'loan_result>(
    source: &'loan_arg0 String,
) -> terrane_collection_support::List<&'loan_result String> {
    let pending;
    pending = pick(source);
    return __terrane_await(pending).await;
}
#[derive(Clone)]
pub struct ParentStorage {}
impl ParentStorage {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub async fn pick<'loan_result>(
        &self,
        source: &String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = (&source, &ignored);
        return terrane_collection_support::List::<&String>::new(Vec::new());
    }
    pub async fn __terrane_shared_async_pick<'loan_result>(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        source: &String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = (&source, &ignored);
        return terrane_collection_support::List::<&String>::new(Vec::new());
    }
    pub async fn empty<'loan_result>(
        &self,
        source: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        println!("{}", terrane_scalar_support::scalar_text(&* source));
        return terrane_collection_support::List::<&String>::new(Vec::new());
    }
    pub async fn __terrane_shared_async_empty<'loan_result>(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        source: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        println!("{}", terrane_scalar_support::scalar_text(&* source));
        return terrane_collection_support::List::<&String>::new(Vec::new());
    }
}
#[derive(Clone)]
pub enum Parent {
    Own(ParentStorage),
    Child(Child),
}
impl Parent {
    pub fn terrane_construct() -> Self {
        Self::Own(ParentStorage::terrane_construct())
    }
    pub async fn pick<'loan_arg0: 'loan_result, 'loan_result>(
        &self,
        source: &'loan_arg0 String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        match self {
            Self::Own(value) => value.pick(source, ignored).await,
            Self::Child(value) => value.pick(source, ignored).await,
        }
    }
    pub async fn __terrane_shared_async_pick<'loan_arg0: 'loan_result, 'loan_result>(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        source: &'loan_arg0 String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let __terrane_variant = {
            let value = __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned");
            match &*value {
                Self::Own(_) => 0,
                Self::Child(_) => 1,
            }
        };
        match __terrane_variant {
            0 => {
                ParentStorage::__terrane_shared_async_pick(
                        TerraneSharedProjection::new(
                            __terrane_shared_handle,
                            |value: &Self| match value {
                                Self::Own(value) => value,
                                _ => unreachable!("shared receiver variant changed"),
                            },
                            |value: &mut Self| match value {
                                Self::Own(value) => value,
                                _ => unreachable!("shared receiver variant changed"),
                            },
                        ),
                        source,
                        ignored,
                    )
                    .await
            }
            1 => {
                Child::__terrane_shared_async_pick(
                        TerraneSharedProjection::new(
                            __terrane_shared_handle,
                            |value: &Self| match value {
                                Self::Child(value) => value,
                                _ => unreachable!("shared receiver variant changed"),
                            },
                            |value: &mut Self| match value {
                                Self::Child(value) => value,
                                _ => unreachable!("shared receiver variant changed"),
                            },
                        ),
                        source,
                        ignored,
                    )
                    .await
            }
            _ => unreachable!("invalid shared receiver variant"),
        }
    }
    pub async fn empty<'loan_result>(
        &self,
        source: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        match self {
            Self::Own(value) => value.empty(source).await,
            Self::Child(value) => value.empty(source).await,
        }
    }
    pub async fn __terrane_shared_async_empty<'loan_result>(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        source: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let __terrane_variant = {
            let value = __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned");
            match &*value {
                Self::Own(_) => 0,
                Self::Child(_) => 1,
            }
        };
        match __terrane_variant {
            0 => {
                ParentStorage::__terrane_shared_async_empty(
                        TerraneSharedProjection::new(
                            __terrane_shared_handle,
                            |value: &Self| match value {
                                Self::Own(value) => value,
                                _ => unreachable!("shared receiver variant changed"),
                            },
                            |value: &mut Self| match value {
                                Self::Own(value) => value,
                                _ => unreachable!("shared receiver variant changed"),
                            },
                        ),
                        source,
                    )
                    .await
            }
            1 => {
                Child::__terrane_shared_async_empty(
                        TerraneSharedProjection::new(
                            __terrane_shared_handle,
                            |value: &Self| match value {
                                Self::Child(value) => value,
                                _ => unreachable!("shared receiver variant changed"),
                            },
                            |value: &mut Self| match value {
                                Self::Child(value) => value,
                                _ => unreachable!("shared receiver variant changed"),
                            },
                        ),
                        source,
                    )
                    .await
            }
            _ => unreachable!("invalid shared receiver variant"),
        }
    }
}
#[derive(Clone)]
pub struct Child {}
impl Child {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub async fn pick<'loan_arg0: 'loan_result, 'loan_result>(
        &self,
        source: &'loan_arg0 String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = &ignored;
        return terrane_collection_support::List::<&String>::new(vec![source, source]);
    }
    pub async fn __terrane_shared_async_pick<'loan_arg0: 'loan_result, 'loan_result>(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        source: &'loan_arg0 String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = &ignored;
        return terrane_collection_support::List::<&String>::new(vec![source, source]);
    }
    pub async fn empty<'loan_result>(
        &self,
        source: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        println!("{}", terrane_scalar_support::scalar_text(&* source));
        return terrane_collection_support::List::<&String>::new(Vec::new());
    }
    pub async fn __terrane_shared_async_empty<'loan_result>(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        source: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        println!("{}", terrane_scalar_support::scalar_text(&* source));
        return terrane_collection_support::List::<&String>::new(Vec::new());
    }
}
async fn trial(receiver: Parent) {
    let source: String;
    let ignored: String;
    let pending;
    let picked: terrane_collection_support::List<&String>;
    let observed: String;
    let empty_task;
    let empty: terrane_collection_support::List<&String>;
    source = String::from("kept");
    ignored = String::from("not retained");
    pending = {
        let __terrane_shared_argument_0 = &source;
        let __terrane_shared_argument_1 = &ignored;
        let __terrane_shared_argument_2 = __terrane_shared_argument_0;
        let __terrane_shared_argument_3 = __terrane_shared_argument_1;
        receiver.pick(__terrane_shared_argument_2, __terrane_shared_argument_3)
    };
    picked = __terrane_await(pending).await;
    println!("{}", terrane_scalar_support::scalar_text(&ignored));
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(picked
        .length()))
    );
    println!("{}", terrane_scalar_support::scalar_text(&source));
    observed = String::from("observed while polling");
    empty_task = {
        let __terrane_shared_argument_0 = &observed;
        let __terrane_shared_argument_1 = __terrane_shared_argument_0;
        receiver.empty(__terrane_shared_argument_1)
    };
    empty = __terrane_await(empty_task).await;
    println!("{}", terrane_scalar_support::scalar_text(&observed));
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(empty
        .length()))
    );
}
fn main() {
    __terrane_run(async move {
        let source: String;
        let picked: terrane_collection_support::List<&String>;
        source = String::from("forwarded");
        picked = __terrane_await(forward(&source)).await;
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:42:19-42:20 */); __terrane_raised(picked
            .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:42:12-42:21 */) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&source));
        __terrane_await(trial(Parent::Child(Child::terrane_construct()))).await;
    });
}
