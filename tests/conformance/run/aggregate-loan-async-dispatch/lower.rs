// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct ParentStorage {}
impl ParentStorage {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub async fn pick<'loan_result>(
        &self,
        source: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = &source;
        return terrane_collection_support::List::<&String>::new(Vec::new());
    }
    pub async fn __terrane_shared_async_pick<'loan_result>(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        source: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = &source;
        return terrane_collection_support::List::<&String>::new(Vec::new());
    }
    pub async fn borrow<'loan_arg0: 'loan_result, 'loan_result>(
        &self,
        original: &'loan_arg0 String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        return terrane_collection_support::List::<&String>::new(vec![original]);
    }
    pub async fn __terrane_shared_async_borrow<'loan_arg0: 'loan_result, 'loan_result>(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        original: &'loan_arg0 String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        return terrane_collection_support::List::<&String>::new(vec![original]);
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
    pub async fn pick<'loan_result>(
        &self,
        source: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        match self {
            Self::Own(value) => value.pick(source).await,
            Self::Child(value) => value.pick(source).await,
        }
    }
    pub async fn __terrane_shared_async_pick<'loan_result>(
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
                    )
                    .await
            }
            _ => unreachable!("invalid shared receiver variant"),
        }
    }
    pub async fn borrow<'loan_arg0: 'loan_result, 'loan_result>(
        &self,
        original: &'loan_arg0 String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        match self {
            Self::Own(value) => value.borrow(original).await,
            Self::Child(value) => value.borrow(original).await,
        }
    }
    pub async fn __terrane_shared_async_borrow<'loan_arg0: 'loan_result, 'loan_result>(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        original: &'loan_arg0 String,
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
                ParentStorage::__terrane_shared_async_borrow(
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
                        original,
                    )
                    .await
            }
            1 => {
                Child::__terrane_shared_async_borrow(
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
                        original,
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
    pub async fn pick<'loan_result>(
        &self,
        source: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = &source;
        return terrane_collection_support::List::<&String>::new(Vec::new());
    }
    pub async fn __terrane_shared_async_pick<'loan_result>(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        source: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = &source;
        return terrane_collection_support::List::<&String>::new(Vec::new());
    }
    pub async fn borrow<'loan_arg0: 'loan_result, 'loan_result>(
        &self,
        original: &'loan_arg0 String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        return terrane_collection_support::List::<
            &String,
        >::new(vec![original, original]);
    }
    pub async fn __terrane_shared_async_borrow<'loan_arg0: 'loan_result, 'loan_result>(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        original: &'loan_arg0 String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        return terrane_collection_support::List::<
            &String,
        >::new(vec![original, original]);
    }
}
fn main() {
    __terrane_run(async move {
        let source: String;
        let original: &String;
        let value: std::sync::Arc<TerraneSharedCell<Parent>>;
        let empty: terrane_collection_support::List<&String>;
        let owner: std::sync::Arc<TerraneSharedCell<Parent>>;
        let picked: terrane_collection_support::List<&String>;
        let items: terrane_collection_support::List<&String>;
        source = String::from("observed");
        original = &source;
        value = std::sync::Arc::new(
            TerraneSharedCell::new(Parent::Child(Child::terrane_construct())),
        );
        empty = __terrane_await({
                let __terrane_shared_call_handle = value.clone();
                let __terrane_shared_argument_0 = original;
                let __terrane_shared_argument_1 = __terrane_shared_argument_0;
                Parent::__terrane_shared_async_pick(
                    __terrane_shared_call_handle,
                    __terrane_shared_argument_1,
                )
            })
            .await;
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(empty
            .length()))
        );
        owner = value.clone();
        picked = __terrane_await({
                let __terrane_shared_call_handle = owner.clone();
                let __terrane_shared_argument_0 = original;
                let __terrane_shared_argument_1 = __terrane_shared_argument_0;
                Parent::__terrane_shared_async_pick(
                    __terrane_shared_call_handle,
                    __terrane_shared_argument_1,
                )
            })
            .await;
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(picked
            .length()))
        );
        items = __terrane_await({
                let __terrane_shared_call_handle = owner.clone();
                let __terrane_shared_argument_0 = original;
                let __terrane_shared_argument_1 = __terrane_shared_argument_0;
                Parent::__terrane_shared_async_borrow(
                    __terrane_shared_call_handle,
                    __terrane_shared_argument_1,
                )
            })
            .await;
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(items
            .length()))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            0 /* terrane-site: case.trn:27:18-27:19 */); __terrane_raised(items
            .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:27:12-27:20 */) })
        );
    });
}
