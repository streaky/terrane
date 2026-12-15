// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
#[derive(Clone)]
pub struct F<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub number: terrane_int_support::Int,
    pub values: terrane_collection_support::List<terrane_int_support::Int>,
}
impl<TerraneType54> F<TerraneType54> {
    pub fn terrane_construct() -> Self {
        Self {
            __terrane_phantom: std::marker::PhantomData,
            number: terrane_int_support::Int::from(3_i128),
            values: terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(
                vec![
                    terrane_int_support::Int::from(5_i128),
                    terrane_int_support::Int::from(8_i128)
                ],
            ),
        }
    }
}
pub struct G {
    pub value: Option<F<Holder>>,
}
impl G {
    pub fn terrane_construct(value: F<Holder>) -> Self {
        let mut __terrane_constructed_value = Self { value: None };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: F<Holder>) {
        {
            let __terrane_value: F<Holder> = value;
            self.value = Some(__terrane_value);
        }
    }
}
#[derive(Clone)]
pub struct Item<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub value: Option<TerraneType54>,
    pub n: terrane_int_support::Int,
}
impl<TerraneType54> Item<TerraneType54> {
    pub fn terrane_construct(value: TerraneType54) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_phantom: std::marker::PhantomData,
            value: None,
            n: terrane_int_support::Int::from(7_i128),
        };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: TerraneType54) {
        {
            let __terrane_value: TerraneType54 = value;
            self.value = Some(__terrane_value);
        }
    }
}
#[derive(Clone)]
pub enum TerraneNsAppResultIdentity2F61707000726573756C74 {
    Found(terrane_int_support::Int),
}
fn read<TerraneType54>(
    items: terrane_collection_support::List<Item<TerraneType54>>,
) -> terrane_int_support::Int {
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_0 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: src/main.trn:25:12-25:20 */); let __terrane_index_place_1 =
        __terrane_raised(items.get(__terrane_index_0).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_index_0)),
        0 /* terrane-site: src/main.trn:25:12-25:20 */); let __terrane_snapshot =
        __terrane_index_place_1.n.clone(); __terrane_snapshot })
    );
    return {
        let __terrane_index_2 = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            1 /* terrane-site: src/main.trn:26:12-26:20 */,
        );
        let __terrane_index_place_3 = __terrane_raised(
            items
                .get(__terrane_index_2)
                .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                    __terrane_index_2,
                )),
            1 /* terrane-site: src/main.trn:26:12-26:20 */,
        );
        let __terrane_snapshot = __terrane_index_place_3.n.clone();
        __terrane_snapshot
    };
}
fn next_number(
    items: &terrane_collection_support::List<F<Holder>>,
) -> terrane_int_support::Int {
    return {
        let __terrane_index_4 = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            2 /* terrane-site: src/main.trn:29:12-29:20 */,
        );
        let __terrane_index_place_5 = __terrane_raised(
            items
                .get(__terrane_index_4)
                .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                    __terrane_index_4,
                )),
            2 /* terrane-site: src/main.trn:29:12-29:20 */,
        );
        let __terrane_snapshot = __terrane_index_place_5.number.clone();
        __terrane_snapshot
    } + terrane_int_support::Int::from(1_i128);
}
fn select_key(name: String) -> String {
    println!("{}", terrane_scalar_support::scalar_text(&name));
    return String::from("key");
}
fn main() {
    let mut g: G;
    let f: F<Holder>;
    let items: terrane_collection_support::List<F<Holder>>;
    let numbers: terrane_collection_support::List<terrane_int_support::Int>;
    let selected: TerraneNsAppResultIdentity2F61707000726573756C74;
    let number: terrane_int_support::Int;
    let mut value: terrane_int_support::Int;
    let wrapped: terrane_collection_support::List<Item<F<Holder>>>;
    let ordered: terrane_collection_support::Map<String, F<Holder>>;
    let unordered: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::UnorderedMap<String, F<Holder>>>,
    >;
    let held: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::UnorderedMap<String, F<Holder>>>,
    >;
    let selected_key: String;
    g = G::terrane_construct(F::<Holder>::terrane_construct());
    f = g.value.take().expect("required field initialized");
    println!("{}", terrane_scalar_support::scalar_text(&f.number));
    items = terrane_collection_support::List::<F<Holder>>::new(vec![f]);
    if {
        let __terrane_index_6 = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            3 /* terrane-site: src/main.trn:41:8-41:16 */,
        );
        let __terrane_index_place_7 = __terrane_raised(
            items
                .get(__terrane_index_6)
                .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                    __terrane_index_6,
                )),
            3 /* terrane-site: src/main.trn:41:8-41:16 */,
        );
        let __terrane_snapshot = __terrane_index_place_7.number.clone();
        __terrane_snapshot
    } > terrane_int_support::Int::from(0_i128)
    {
        println!(
            "{}", terrane_scalar_support::scalar_text(&({ let __terrane_index_8 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            4 /* terrane-site: src/main.trn:42:16-42:24 */); let
            __terrane_index_place_9 = __terrane_raised(items.get(__terrane_index_8)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_8)),
            4 /* terrane-site: src/main.trn:42:16-42:24 */); let __terrane_snapshot =
            __terrane_index_place_9.number.clone(); __terrane_snapshot } +
            terrane_int_support::Int::from(2_i128)))
        );
    }
    println!("{}", terrane_scalar_support::scalar_text(&next_number(&items)));
    numbers = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            { let __terrane_index_10 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            5 /* terrane-site: src/main.trn:44:21-44:29 */); let
            __terrane_index_place_11 = __terrane_raised(items.get(__terrane_index_10)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_10)),
            5 /* terrane-site: src/main.trn:44:21-44:29 */); let __terrane_snapshot =
            __terrane_index_place_11.number.clone(); __terrane_snapshot },
            terrane_int_support::Int::from(10_i128),
            terrane_int_support::Int::from(20_i128),
            terrane_int_support::Int::from(30_i128)
        ],
    );
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        6 /* terrane-site: src/main.trn:45:20-45:21 */); __terrane_raised(numbers
        .get_or_error(__terrane_index), 7 /* terrane-site: src/main.trn:45:12-45:22 */) }), String::from(":"),
        terrane_scalar_support::scalar_text(&{ let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&{ let
        __terrane_index_12 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        8 /* terrane-site: src/main.trn:45:37-45:45 */); let __terrane_index_place_13
        = __terrane_raised(items.get(__terrane_index_12).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_index_12)),
        8 /* terrane-site: src/main.trn:45:37-45:45 */); let __terrane_snapshot =
        __terrane_index_place_13.number.clone(); __terrane_snapshot }),
        9 /* terrane-site: src/main.trn:45:37-45:52 */); __terrane_raised(numbers
        .get_or_error(__terrane_index), 10 /* terrane-site: src/main.trn:45:29-45:53 */) })
    );
    selected = {
        let __terrane_enum_payload_0 = {
            let __terrane_index_14 = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                ),
                11 /* terrane-site: src/main.trn:46:49-46:57 */,
            );
            let __terrane_index_place_15 = __terrane_raised(
                items
                    .get(__terrane_index_14)
                    .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                        __terrane_index_14,
                    )),
                11 /* terrane-site: src/main.trn:46:49-46:57 */,
            );
            let __terrane_snapshot = __terrane_index_place_15.number.clone();
            __terrane_snapshot
        };
        TerraneNsAppResultIdentity2F61707000726573756C74::Found(__terrane_enum_payload_0)
    };
    let __terrane_match_value_1150 = selected.clone();
    match __terrane_match_value_1150 {
        TerraneNsAppResultIdentity2F61707000726573756C74::Found(
            __terrane_pattern_1173_number,
        ) => {
            number = __terrane_pattern_1173_number;
            println!("{}", terrane_scalar_support::scalar_text(&number));
        }
    }
    let __terrane_switch_value_1230 = &{
        let __terrane_index_16 = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            12 /* terrane-site: src/main.trn:50:12-50:20 */,
        );
        let __terrane_index_place_17 = __terrane_raised(
            items
                .get(__terrane_index_16)
                .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                    __terrane_index_16,
                )),
            12 /* terrane-site: src/main.trn:50:12-50:20 */,
        );
        let __terrane_snapshot = __terrane_index_place_17.number.clone();
        __terrane_snapshot
    };
    if __terrane_switch_value_1230 == &terrane_int_support::Int::from(3_i128) {
        println!("{}", String::from("three"));
    } else {
        println!("{}", String::from("unexpected"));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let _ = { let __terrane_index_18 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        13 /* terrane-site: src/main.trn:55:13-55:21 */); let __terrane_index_place_19
        = __terrane_raised(items.get(__terrane_index_18).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_index_18)),
        13 /* terrane-site: src/main.trn:55:13-55:21 */); let __terrane_snapshot =
        __terrane_index_place_19.number.clone(); __terrane_snapshot }; true })
    );
    let __terrane_iterable_0 = {
        let __terrane_index_20 = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            14 /* terrane-site: src/main.trn:56:18-56:26 */,
        );
        let __terrane_index_place_21 = __terrane_raised(
            items
                .get(__terrane_index_20)
                .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                    __terrane_index_20,
                )),
            14 /* terrane-site: src/main.trn:56:18-56:26 */,
        );
        let __terrane_snapshot = __terrane_index_place_21.values.clone();
        __terrane_snapshot
    };
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        value = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&value));
    }
    wrapped = terrane_collection_support::List::<
        Item<F<Holder>>,
    >::new(
        vec![
            Item::< F < Holder >>::terrane_construct(F::< Holder >::terrane_construct())
        ],
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_22 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        15 /* terrane-site: src/main.trn:60:14-60:24 */); let __terrane_index_place_23
        = __terrane_raised(wrapped.get(__terrane_index_22).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_index_22)),
        15 /* terrane-site: src/main.trn:60:14-60:24 */); let __terrane_snapshot =
        __terrane_index_place_23.value.as_ref().expect("required field initialized")
        .number.clone(); __terrane_snapshot })
    );
    println!("{}", terrane_scalar_support::scalar_text(&read(wrapped)));
    ordered = terrane_collection_support::Map::<
        String,
        F<Holder>,
    >::new(
        vec![
            terrane_collection_support::Entry::new(String::from("key"), F::< Holder
            >::terrane_construct())
        ],
    );
    unordered = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::UnorderedMap::<
                String,
                F<Holder>,
            >::new(
                vec![
                    terrane_collection_support::Entry::new(String::from("key"), F::<
                    Holder >::terrane_construct())
                ],
            ),
        ),
    );
    held = unordered.clone();
    selected_key = select_key(String::from("shared-key"));
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&{ let __terrane_map_key_24 =
        &select_key(String::from("ordered-key")); let __terrane_index_place_25 =
        __terrane_raised(ordered.get(__terrane_map_key_24)
        .ok_or(terrane_collection_support::MissingKey), 16 /* terrane-site: src/main.trn:67:12-67:48 */); let __terrane_snapshot = __terrane_index_place_25
        .number.clone(); __terrane_snapshot }), String::from(":"),
        terrane_scalar_support::scalar_text(&{ let __terrane_owner_26 = &held; let
        __terrane_read_guard_27 = __terrane_owner_26.lock()
        .expect("shared reference lock poisoned"); let __terrane_map_key_28 =
        &selected_key; let __terrane_index_place_29 =
        __terrane_raised(__terrane_read_guard_27.get(__terrane_map_key_28)
        .ok_or(terrane_collection_support::MissingKey), 17 /* terrane-site: src/main.trn:67:62-67:80 */); let __terrane_snapshot = __terrane_index_place_29
        .number.clone(); __terrane_snapshot })
    );
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_30 =
                __terrane_raised_completion!(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
                18 /* terrane-site: src/main.trn:69:16-69:24 */); let
                __terrane_index_place_31 = __terrane_raised_completion!(items
                .get(__terrane_index_30).ok_or_else(| |
                terrane_collection_support::IndexError::from_usize(__terrane_index_30)),
                18 /* terrane-site: src/main.trn:69:16-69:24 */); let
                __terrane_snapshot = __terrane_index_place_31.number.clone();
                __terrane_snapshot })
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0
                    && __terrane_error_0.kind == TerraneErrorKind::IndexError
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("bad-index"));
                }
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{ let __terrane_map_key_32 =
                &String::from("absent"); let __terrane_index_place_33 =
                __terrane_raised_completion!(ordered.get(__terrane_map_key_32)
                .ok_or(terrane_collection_support::MissingKey), 19 /* terrane-site: src/main.trn:73:16-73:33 */); let __terrane_snapshot =
                __terrane_index_place_33.number.clone(); __terrane_snapshot })
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_1 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_1) => {
                let mut __terrane_handled_1 = false;
                if !__terrane_handled_1
                    && __terrane_error_1.kind == TerraneErrorKind::MissingKey
                {
                    __terrane_handled_1 = true;
                    println!("{}", String::from("bad-key"));
                }
                if !__terrane_handled_1 {
                    return TerraneCompletion::Error(__terrane_error_1);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_1 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
