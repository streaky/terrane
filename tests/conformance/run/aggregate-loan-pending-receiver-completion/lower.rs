// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct BagStorage<'loan_fields> {
    pub storage: terrane_collection_support::List<&'loan_fields String>,
}
impl<'loan_fields> BagStorage<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            storage: terrane_collection_support::List::<&String>::new(Vec::new()),
        }
    }
    pub async fn inspect(&self) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:8:29-8:30 */); __terrane_raised(self.storage
            .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:8:16-8:31 */)
            })
        );
    }
    pub async fn __terrane_shared_async_inspect(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:8:29-8:30 */);
            __terrane_raised(__terrane_shared_handle.lock()
            .expect("shared async receiver lock poisoned").storage
            .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:8:16-8:31 */)
            })
        );
    }
}
#[derive(Clone)]
pub enum Bag<'loan_fields> {
    Own(BagStorage<'loan_fields>),
    Child(Child<'loan_fields>),
}
impl<'loan_fields> Bag<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self::Own(BagStorage::terrane_construct())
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
                BagStorage::<
                    'loan_fields,
                >::__terrane_shared_async_inspect(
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
    ) -> &terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &value.storage,
            Self::Child(value) => &value.storage,
        }
    }
    pub fn terrane_field_storage_mut(
        &mut self,
    ) -> &mut terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &mut value.storage,
            Self::Child(value) => &mut value.storage,
        }
    }
}
#[derive(Clone)]
pub struct Child<'loan_fields> {
    pub storage: terrane_collection_support::List<&'loan_fields String>,
    pub count: terrane_int_support::Int,
}
impl<'loan_fields> Child<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            storage: terrane_collection_support::List::<&String>::new(Vec::new()),
            count: terrane_int_support::Int::from(0_i128),
        }
    }
    pub async fn inspect(&self) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:8:29-8:30 */); __terrane_raised(self.storage
            .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:8:16-8:31 */)
            })
        );
    }
    pub async fn __terrane_shared_async_inspect(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:8:29-8:30 */);
            __terrane_raised(__terrane_shared_handle.lock()
            .expect("shared async receiver lock poisoned").storage
            .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:8:16-8:31 */)
            })
        );
    }
    pub async fn inspect_mutable(&mut self) {
        {
            let __terrane_value: terrane_int_support::Int = self.count.clone()
                + terrane_int_support::Int::from(1_i128);
            self.count = __terrane_value;
        }
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            2 /* terrane-site: case.trn:17:29-17:30 */); __terrane_raised(self.storage
            .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:17:16-17:31 */) })
        );
    }
    pub async fn __terrane_shared_async_inspect_mutable(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) {
        {
            let __terrane_value: terrane_int_support::Int = {
                let __terrane_snapshot = __terrane_shared_handle
                    .lock()
                    .expect("shared async receiver lock poisoned")
                    .count
                    .clone();
                __terrane_snapshot
            } + terrane_int_support::Int::from(1_i128);
            __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned")
                .count = __terrane_value;
        }
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            2 /* terrane-site: case.trn:17:29-17:30 */);
            __terrane_raised(__terrane_shared_handle.lock()
            .expect("shared async receiver lock poisoned").storage
            .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:17:16-17:31 */) })
        );
    }
    pub async fn consume(self) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            4 /* terrane-site: case.trn:20:29-20:30 */); __terrane_raised(self.storage
            .get_or_error(__terrane_index), 5 /* terrane-site: case.trn:20:16-20:31 */) })
        );
    }
}
fn wrap<'loan_arg0: 'loan_result, 'loan_result>(
    item: &'loan_arg0 String,
) -> terrane_collection_support::List<&'loan_result String> {
    return terrane_collection_support::List::<&String>::new(vec![item]);
}
async fn opaque_read(
    data: terrane_collection_support::List<terrane_collection_support::List<&String>>,
) {
    {
        let _ = 1;
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_receiver_index_0 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        6 /* terrane-site: case.trn:28:12-28:19 */);
        __terrane_raised(((__terrane_receiver_index_0 as i128) < data.length())
        .then_some(()).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_0)),
        6 /* terrane-site: case.trn:28:12-28:19 */); { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        7 /* terrane-site: case.trn:28:20-28:21 */);
        __terrane_raised(__terrane_raised(data.get(__terrane_receiver_index_0)
        .ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_0)),
        6 /* terrane-site: case.trn:28:12-28:19 */).get_or_error(__terrane_index),
        8 /* terrane-site: case.trn:28:12-28:22 */) } })
    );
}
fn main() {
    __terrane_run(async move {
        let shared_owner: String;
        let shared_loan: &String;
        let shared: std::sync::Arc<TerraneSharedCell<Bag<'_>>>;
        let shared_task;
        let moved_shared: String;
        let ordinary_owner: String;
        let ordinary_loan: &String;
        let mut ordinary: Child<'_>;
        let ordinary_task;
        let moved_item: Child<'_>;
        let moved_owner: String;
        let opaque_owner: String;
        let inner: terrane_collection_support::List<&String>;
        let deep: terrane_collection_support::List<
            terrane_collection_support::List<&String>,
        >;
        let opaque_task;
        let moved_opaque: String;
        shared_owner = String::from("shared");
        shared_loan = &shared_owner;
        shared = std::sync::Arc::new(TerraneSharedCell::new(Bag::terrane_construct()));
        {
            let __terrane_owner_1 = shared.clone();
            let __terrane_collection_argument_0 = shared_loan;
            __terrane_owner_1
                .lock()
                .expect("shared reference lock poisoned")
                .terrane_field_storage_mut()
                .append(__terrane_collection_argument_0);
        };
        shared_task = {
            let __terrane_shared_call_handle = shared.clone();
            Bag::__terrane_shared_async_inspect(__terrane_shared_call_handle)
        };
        __terrane_await(shared_task).await;
        moved_shared = shared_owner;
        println!("{}", terrane_scalar_support::scalar_text(&moved_shared));
        ordinary_owner = String::from("ordinary");
        ordinary_loan = &ordinary_owner;
        ordinary = Child::terrane_construct();
        {
            let __terrane_collection_argument_0 = ordinary_loan;
            ordinary.storage.append(__terrane_collection_argument_0);
        };
        ordinary_task = ordinary.inspect_mutable();
        __terrane_await(ordinary_task).await;
        moved_item = ordinary;
        __terrane_await(moved_item.consume()).await;
        moved_owner = ordinary_owner;
        println!("{}", terrane_scalar_support::scalar_text(&moved_owner));
        opaque_owner = String::from("opaque");
        inner = wrap(&opaque_owner);
        deep = terrane_collection_support::List::<
            terrane_collection_support::List<&String>,
        >::new(vec![inner]);
        opaque_task = opaque_read(deep);
        __terrane_await(opaque_task).await;
        moved_opaque = opaque_owner;
        println!("{}", terrane_scalar_support::scalar_text(&moved_opaque));
    });
}
