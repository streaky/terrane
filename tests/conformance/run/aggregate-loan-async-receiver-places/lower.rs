// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: async-receiver
async fn pause() {
    println!("{}", String::from("pause"));
}
#[derive(Clone)]
pub struct Bag<'loan_fields> {
    pub storage: terrane_collection_support::List<&'loan_fields String>,
    pub count: terrane_int_support::Int,
}
impl<'loan_fields> Bag<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            storage: terrane_collection_support::List::<&String>::new(Vec::new()),
            count: terrane_int_support::Int::from(1_i128),
        }
    }
    pub async fn inspect(&self) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:12:29-12:30 */); __terrane_raised(self.storage
            .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:12:16-12:31 */) })
        );
    }
    pub async fn __terrane_shared_async_inspect(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:12:29-12:30 */);
            __terrane_raised(__terrane_shared_handle.lock()
            .expect("shared async receiver lock poisoned").storage
            .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:12:16-12:31 */) })
        );
    }
    pub async fn count_live(&self) {
        println!("{}", terrane_scalar_support::scalar_text(&self.count));
    }
    pub async fn __terrane_shared_async_count_live(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_snapshot =
            __terrane_shared_handle.lock().expect("shared async receiver lock poisoned")
            .count.clone(); __terrane_snapshot })
        );
    }
}
#[derive(Clone)]
pub struct GenericBag<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub storage: terrane_collection_support::List<TerraneType54>,
}
impl<TerraneType54> GenericBag<TerraneType54> {
    pub fn terrane_construct() -> Self {
        Self {
            __terrane_phantom: std::marker::PhantomData,
            storage: terrane_collection_support::List::<TerraneType54>::new(Vec::new()),
        }
    }
    pub async fn inspect(&self) {
        let view: &terrane_collection_support::List<TerraneType54>;
        let readonly: &terrane_collection_support::List<TerraneType54>;
        view = &self.storage;
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(view
            .length()))
        );
        readonly = &self.storage;
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(readonly
            .length()))
        );
    }
    pub async fn __terrane_shared_async_inspect(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_read_guard_0 =
            __terrane_shared_handle.lock().expect("shared async receiver lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_0.storage.length()) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_read_guard_1 =
            __terrane_shared_handle.lock().expect("shared async receiver lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_1.storage.length()) })
        );
    }
    pub async fn inspect_across_await(&self) {
        let view: &terrane_collection_support::List<TerraneType54>;
        view = &self.storage;
        __terrane_await(pause()).await;
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(view
            .length()))
        );
    }
}
#[derive(Clone)]
pub struct BaseStorage {
    pub storage: terrane_collection_support::List<terrane_int_support::Int>,
}
impl BaseStorage {
    pub fn terrane_construct() -> Self {
        Self {
            storage: terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(Vec::new()),
        }
    }
    pub async fn inspect(&self) {
        let view: &terrane_collection_support::List<terrane_int_support::Int>;
        view = &self.storage;
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(view
            .length()))
        );
    }
    pub async fn __terrane_shared_async_inspect(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_read_guard_2 =
            __terrane_shared_handle.lock().expect("shared async receiver lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_2.storage.length()) })
        );
    }
}
#[derive(Clone)]
pub enum Base {
    Own(BaseStorage),
    Child(Child),
}
impl Base {
    pub fn terrane_construct() -> Self {
        Self::Own(BaseStorage::terrane_construct())
    }
    pub async fn inspect(&self) {
        match self {
            Self::Own(value) => value.inspect().await,
            Self::Child(value) => value.inspect().await,
        }
    }
    pub async fn __terrane_shared_async_inspect(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) {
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
                BaseStorage::__terrane_shared_async_inspect(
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
                    )
                    .await
            }
            1 => {
                Child::__terrane_shared_async_inspect(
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
                    )
                    .await
            }
            _ => unreachable!("invalid shared receiver variant"),
        }
    }
    pub fn terrane_field_storage(
        &self,
    ) -> &terrane_collection_support::List<terrane_int_support::Int> {
        match self {
            Self::Own(value) => &value.storage,
            Self::Child(value) => &value.storage,
        }
    }
    pub fn terrane_field_storage_mut(
        &mut self,
    ) -> &mut terrane_collection_support::List<terrane_int_support::Int> {
        match self {
            Self::Own(value) => &mut value.storage,
            Self::Child(value) => &mut value.storage,
        }
    }
}
#[derive(Clone)]
pub struct Child {
    pub storage: terrane_collection_support::List<terrane_int_support::Int>,
}
impl Child {
    pub fn terrane_construct() -> Self {
        Self {
            storage: terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(Vec::new()),
        }
    }
    pub async fn inspect(&self) {
        let view: &terrane_collection_support::List<terrane_int_support::Int>;
        view = &self.storage;
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(view
            .length()))
        );
    }
    pub async fn __terrane_shared_async_inspect(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_read_guard_3 =
            __terrane_shared_handle.lock().expect("shared async receiver lock poisoned");
            terrane_int_support::Int::from(__terrane_read_guard_3.storage.length()) })
        );
    }
}
fn main() {
    __terrane_run(async move {
        let first: String;
        let mut old: Bag<'_>;
        let mut bag_item: Bag<'_>;
        let first_loan: &String;
        let view: &Bag<'_>;
        let pending;
        let second: String;
        let mut element: Bag<'_>;
        let second_loan: &String;
        let rack: terrane_collection_support::List<Bag<'_>>;
        let rack_view: &Bag<'_>;
        let element_job;
        let inline_job;
        let direct_job;
        let temporary;
        let third: String;
        let mut ordinary: GenericBag<&String>;
        let third_loan: &String;
        let ordinary_job;
        let shared: std::sync::Arc<
            TerraneSharedCell<GenericBag<terrane_int_support::Int>>,
        >;
        let inherited: std::sync::Arc<TerraneSharedCell<Child>>;
        first = String::from("retarget");
        old = Bag::terrane_construct();
        bag_item = Bag::terrane_construct();
        first_loan = &first;
        {
            let __terrane_collection_argument_0 = first_loan;
            bag_item.storage.append(__terrane_collection_argument_0);
        };
        view = &old;
        let _ = &view;
        let view = &bag_item;
        pending = (*view).inspect();
        old = Bag::terrane_construct();
        __terrane_await(pending).await;
        println!("{}", terrane_scalar_support::scalar_text(&first));
        println!("{}", terrane_scalar_support::scalar_text(&old.count));
        second = String::from("element");
        element = Bag::terrane_construct();
        second_loan = &second;
        {
            let __terrane_collection_argument_0 = second_loan;
            element.storage.append(__terrane_collection_argument_0);
        };
        rack = terrane_collection_support::List::<Bag<'_>>::new(vec![element]);
        rack_view = {
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                ),
                2 /* terrane-site: case.trn:61:21-61:28 */,
            );
            __terrane_raised(
                rack
                    .get(__terrane_index)
                    .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                        __terrane_index,
                    )),
                2 /* terrane-site: case.trn:61:21-61:28 */,
            )
        };
        element_job = (*rack_view).inspect();
        __terrane_await(element_job).await;
        inline_job = {
            let __terrane_receiver_reference_4 = {
                let __terrane_index = __terrane_raised(
                    terrane_collection_support::index_from_int(
                        &terrane_int_support::Int::from(0_i128),
                    ),
                    3 /* terrane-site: case.trn:64:23-64:30 */,
                );
                __terrane_raised(
                    rack
                        .get(__terrane_index)
                        .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                            __terrane_index,
                        )),
                    3 /* terrane-site: case.trn:64:23-64:30 */,
                )
            };
            (*__terrane_receiver_reference_4).inspect()
        };
        __terrane_await(inline_job).await;
        direct_job = {
            let __terrane_receiver_index_5 = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                ),
                5 /* terrane-site: case.trn:66:18-66:25 */,
            );
            __terrane_raised(
                ((__terrane_receiver_index_5 as i128) < rack.length())
                    .then_some(())
                    .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                        __terrane_receiver_index_5,
                    )),
                5 /* terrane-site: case.trn:66:18-66:25 */,
            );
            __terrane_raised(
                    rack
                        .get(__terrane_receiver_index_5)
                        .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                            __terrane_receiver_index_5,
                        )),
                    5 /* terrane-site: case.trn:66:18-66:25 */,
                )
                .inspect()
        };
        __terrane_await(direct_job).await;
        println!("{}", terrane_scalar_support::scalar_text(&second));
        temporary = {
            let __terrane_receiver_owner_6 = Bag::terrane_construct();
            async move { __terrane_receiver_owner_6.count_live().await }
        };
        __terrane_await(temporary).await;
        third = String::from("generic");
        ordinary = GenericBag::<&String>::terrane_construct();
        third_loan = &third;
        {
            let __terrane_collection_argument_0 = third_loan;
            ordinary.storage.append(__terrane_collection_argument_0);
        };
        ordinary_job = ordinary.inspect();
        __terrane_await(ordinary_job).await;
        __terrane_await(ordinary.inspect_across_await()).await;
        println!("{}", terrane_scalar_support::scalar_text(&third));
        shared = std::sync::Arc::new(
            TerraneSharedCell::new(
                GenericBag::<terrane_int_support::Int>::terrane_construct(),
            ),
        );
        {
            let __terrane_owner_7 = shared.clone();
            let __terrane_collection_argument_0 = terrane_int_support::Int::from(
                10_i128,
            );
            __terrane_owner_7
                .lock()
                .expect("shared reference lock poisoned")
                .storage
                .append(__terrane_collection_argument_0);
        };
        {
            let __terrane_owner_8 = shared.clone();
            let __terrane_collection_argument_0 = terrane_int_support::Int::from(
                20_i128,
            );
            __terrane_owner_8
                .lock()
                .expect("shared reference lock poisoned")
                .storage
                .append(__terrane_collection_argument_0);
        };
        {
            let __terrane_shared_call_handle = shared.clone();
            __terrane_await(
                    GenericBag::<
                        terrane_int_support::Int,
                    >::__terrane_shared_async_inspect(__terrane_shared_call_handle),
                )
                .await
        };
        inherited = std::sync::Arc::new(
            TerraneSharedCell::new(Child::terrane_construct()),
        );
        {
            let __terrane_owner_10 = inherited.clone();
            let __terrane_collection_argument_0 = terrane_int_support::Int::from(
                30_i128,
            );
            __terrane_owner_10
                .lock()
                .expect("shared reference lock poisoned")
                .storage
                .append(__terrane_collection_argument_0);
        };
        {
            let __terrane_shared_call_handle = inherited.clone();
            __terrane_await(
                    Child::__terrane_shared_async_inspect(__terrane_shared_call_handle),
                )
                .await
        };
    });
}
