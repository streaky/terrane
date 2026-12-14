// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
#[derive(Clone)]
pub struct Holder {
    pub text: String,
    pub data: Vec<u8>,
    pub items: terrane_collection_support::List<String>,
    pub n: terrane_int_support::Int,
    pub key: String,
    pub entries: terrane_collection_support::Map<String, String>,
}
impl Holder {
    pub fn terrane_construct() -> Self {
        Self {
            text: String::from("source storage"),
            data: Vec::<u8>::from([65, 66, 67]),
            items: terrane_collection_support::List::<
                String,
            >::new(vec![String::from("al"), String::from("alpha")]),
            n: terrane_int_support::Int::from(1_i128),
            key: String::from("second"),
            entries: terrane_collection_support::Map::<
                String,
                String,
            >::new(
                vec![
                    terrane_collection_support::Entry::new(String::from("first"),
                    String::from("al")),
                    terrane_collection_support::Entry::new(String::from("second"),
                    String::from("alpha"))
                ],
            ),
        }
    }
    pub async fn joined_read(&mut self) -> String {
        {
            let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                1_i128,
            );
            self.n = __terrane_value;
        }
        return {
            let __terrane_index_0 = __terrane_raised(
                terrane_collection_support::index_from_int(&self.n.clone()),
                0 /* terrane-site: src/main.trn:16:28-16:46 */,
            );
            let __terrane_index_place_1 = __terrane_raised(
                self
                    .items
                    .get(__terrane_index_0)
                    .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                        __terrane_index_0,
                    )),
                0 /* terrane-site: src/main.trn:16:28-16:46 */,
            );
            let __terrane_native_reference_0 = &*__terrane_index_place_1;
            __terrane_raised(
                join_text(__terrane_native_reference_0, "tail"),
                1 /* terrane-site: src/main.trn:16:17-16:54 */,
            )
        };
    }
    pub async fn __terrane_shared_async_joined_read(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) -> String {
        {
            let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                1_i128,
            );
            __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned")
                .n = __terrane_value;
        }
        return {
            let __terrane_index_collection_3 = {
                let __terrane_snapshot_2 = (*&__terrane_shared_handle
                    .lock()
                    .expect("shared async receiver lock poisoned")
                    .items)
                    .clone();
                __terrane_snapshot_2
            };
            let __terrane_index_4 = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &{
                        let __terrane_snapshot = __terrane_shared_handle
                            .lock()
                            .expect("shared async receiver lock poisoned")
                            .n
                            .clone();
                        __terrane_snapshot
                    },
                ),
                0 /* terrane-site: src/main.trn:16:28-16:46 */,
            );
            let __terrane_index_place_5 = __terrane_raised(
                __terrane_index_collection_3
                    .get(__terrane_index_4)
                    .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                        __terrane_index_4,
                    )),
                0 /* terrane-site: src/main.trn:16:28-16:46 */,
            );
            let __terrane_native_reference_0 = &*__terrane_index_place_5;
            __terrane_raised(
                join_text(__terrane_native_reference_0, "tail"),
                1 /* terrane-site: src/main.trn:16:17-16:54 */,
            )
        };
    }
}
#[derive(Clone)]
pub struct Inspector {}
impl Inspector {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn marker(&self) -> bool {
        return true;
    }
}
impl InspectProtocol for Inspector {
    fn clone_box(&self) -> Box<dyn InspectProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InspectProtocol> {
        Box::new(self.clone())
    }
    fn inspect_strings(
        &self,
        left: &std::vec::Vec<String>,
        right: &std::vec::Vec<String>,
    ) -> bool {
        || -> Result<bool, crate::TerraneForeignError> {
            let __terrane_default = <Inspector as witness::Inspect>::inspect_strings(
                &*self,
                left,
                right,
            );
            Ok(__terrane_default)
        }()
            .unwrap_or_else(|error| std::panic::resume_unwind(
                std::boxed::Box::new(error.render()),
            ))
    }
    fn inspect_text(&self, left: &str, right: &str) -> bool {
        <Inspector as witness::Inspect>::inspect_text(&*self, left, right)
    }
    fn marker(&self) -> bool {
        Inspector::marker(&*self)
    }
}
impl From<Inspector> for Inspect {
    fn from(value: Inspector) -> Self {
        Self(Box::new(value))
    }
}
impl witness::Inspect for Inspector {
    fn marker(&self) -> bool {
        <Inspector>::marker(&*self)
    }
}
fn read_holder(item: &Holder) {
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_text(&item.text,
        &item.text), 2 /* terrane-site: src/main.trn:23:13-23:44 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_string(&item
        .text, &item.text), 3 /* terrane-site: src/main.trn:24:13-24:46 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_bytes(&item
        .data, &item.data), 4 /* terrane-site: src/main.trn:25:13-25:45 */))
    );
}
fn with_name(
    mut names: terrane_collection_support::List<String>,
    name: String,
) -> terrane_collection_support::List<String> {
    {
        let __terrane_collection_argument_0 = name;
        names.append(__terrane_collection_argument_0);
    };
    return names;
}
fn add_name(names: &mut terrane_collection_support::List<String>, name: String) {
    {
        let __terrane_collection_argument_0 = name;
        names.append(__terrane_collection_argument_0);
    };
}
fn main() {
    __terrane_run(async move {
        let text: String;
        let data: Vec<u8>;
        let mut item: Holder;
        let mut values: terrane_collection_support::List<String>;
        let nested: terrane_collection_support::List<
            terrane_collection_support::List<String>,
        >;
        let map_grid: terrane_collection_support::Map<
            String,
            terrane_collection_support::Map<String, String>,
        >;
        let values_copy: terrane_collection_support::List<String>;
        let mut names: terrane_collection_support::List<String>;
        let updated: terrane_collection_support::List<String>;
        let mut native: Record;
        let copy: Record;
        let reader: std::sync::Arc<dyn Fn(String, String) -> bool + Send + Sync>;
        let shared: std::sync::Arc<TerraneSharedCell<Holder>>;
        let pending;
        let async_reader: std::sync::Arc<
            dyn Fn(
                String,
            ) -> std::pin::Pin<Box<dyn Future<Output = String>>> + Send + Sync,
        >;
        let erased: Inspect;
        let observer: &Inspect;
        let inspect_callback: std::sync::Arc<
            dyn Fn(String, String) -> bool + Send + Sync,
        >;
        let mut word: &String;
        let list_reader: std::sync::Arc<
            dyn Fn(
                terrane_collection_support::List<String>,
                terrane_collection_support::List<String>,
            ) -> bool + Send + Sync,
        >;
        let list_inspector: std::sync::Arc<
            dyn Fn(
                terrane_collection_support::List<String>,
                terrane_collection_support::List<String>,
            ) -> bool + Send + Sync,
        >;
        let mut before: String;
        let pending_value;
        let address: terrane_int_support::Int;
        let pending_list;
        let observed: ReadObservation;
        let mut method_input: String;
        let alias: std::sync::Arc<TerraneSharedCell<Holder>>;
        text = String::from("ordinary storage");
        data = Vec::<u8>::from([65, 66, 67]);
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_text(&text,
            &text), 5 /* terrane-site: src/main.trn:37:13-37:34 */))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_string(&text,
            &text), 6 /* terrane-site: src/main.trn:38:13-38:36 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_bytes(&data,
            &data), 7 /* terrane-site: src/main.trn:39:13-39:35 */))
        );
        item = Holder::terrane_construct();
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_text(&item
            .text, &item.text), 8 /* terrane-site: src/main.trn:41:13-41:44 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_bytes(&item
            .data, &item.data), 9 /* terrane-site: src/main.trn:42:13-42:45 */))
        );
        read_holder(&item);
        values = terrane_collection_support::List::<
            String,
        >::new(vec![String::from("indexed storage"), String::from("second")]);
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_6 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            10 /* terrane-site: src/main.trn:45:24-45:33 */); let
            __terrane_index_place_7 = __terrane_raised(values.get(__terrane_index_6)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_6)),
            10 /* terrane-site: src/main.trn:45:24-45:33 */); let
            __terrane_native_reference_0 = &* __terrane_index_place_7; let
            __terrane_index_8 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            11 /* terrane-site: src/main.trn:45:35-45:44 */); let
            __terrane_index_place_9 = __terrane_raised(values.get(__terrane_index_8)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_8)),
            11 /* terrane-site: src/main.trn:45:35-45:44 */); let
            __terrane_native_reference_1 = &* __terrane_index_place_9;
            __terrane_raised(same_text(__terrane_native_reference_0,
            __terrane_native_reference_1), 12 /* terrane-site: src/main.trn:45:13-45:44 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_10 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            13 /* terrane-site: src/main.trn:46:24-46:33 */); let
            __terrane_index_place_11 = __terrane_raised(values.get(__terrane_index_10)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_10)),
            13 /* terrane-site: src/main.trn:46:24-46:33 */); let
            __terrane_native_reference_0 = &* __terrane_index_place_11; let
            __terrane_index_12 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            14 /* terrane-site: src/main.trn:46:35-46:44 */); let
            __terrane_index_place_13 = __terrane_raised(values.get(__terrane_index_12)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_12)),
            14 /* terrane-site: src/main.trn:46:35-46:44 */); let
            __terrane_native_reference_1 = &* __terrane_index_place_13;
            __terrane_raised(join_text(__terrane_native_reference_0,
            __terrane_native_reference_1), 15 /* terrane-site: src/main.trn:46:13-46:44 */) })
        );
        nested = terrane_collection_support::List::<
            terrane_collection_support::List<String>,
        >::new(
            vec![
                terrane_collection_support::List::< String >::new(vec![String::from("a"),
                String::from("b")]), terrane_collection_support::List::< String
                >::new(vec![String::from("c"), String::from("d")])
            ],
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_14 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            16 /* terrane-site: src/main.trn:48:24-48:33 */); let
            __terrane_index_place_15 = __terrane_raised(nested.get(__terrane_index_14)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_14)),
            16 /* terrane-site: src/main.trn:48:24-48:33 */); let __terrane_index_16 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            17 /* terrane-site: src/main.trn:48:24-48:36 */); let
            __terrane_index_place_17 = __terrane_raised(__terrane_index_place_15
            .get(__terrane_index_16).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_16)),
            17 /* terrane-site: src/main.trn:48:24-48:36 */); let
            __terrane_native_reference_0 = &* __terrane_index_place_17; let
            __terrane_index_18 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            18 /* terrane-site: src/main.trn:48:38-48:47 */); let
            __terrane_index_place_19 = __terrane_raised(nested.get(__terrane_index_18)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_18)),
            18 /* terrane-site: src/main.trn:48:38-48:47 */); let __terrane_index_20 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            19 /* terrane-site: src/main.trn:48:38-48:50 */); let
            __terrane_index_place_21 = __terrane_raised(__terrane_index_place_19
            .get(__terrane_index_20).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_20)),
            19 /* terrane-site: src/main.trn:48:38-48:50 */); let
            __terrane_native_reference_1 = &* __terrane_index_place_21;
            __terrane_raised(join_text(__terrane_native_reference_0,
            __terrane_native_reference_1), 20 /* terrane-site: src/main.trn:48:13-48:50 */) })
        );
        map_grid = terrane_collection_support::Map::<
            String,
            terrane_collection_support::Map<String, String>,
        >::new(
            vec![
                terrane_collection_support::Entry::new(String::from("first"),
                terrane_collection_support::Map::< String, String
                >::new(vec![terrane_collection_support::Entry::new(String::from("left"),
                String::from("red")),
                terrane_collection_support::Entry::new(String::from("right"),
                String::from("blue"))])),
                terrane_collection_support::Entry::new(String::from("second"),
                terrane_collection_support::Map::< String, String
                >::new(vec![terrane_collection_support::Entry::new(String::from("left"),
                String::from("green")),
                terrane_collection_support::Entry::new(String::from("right"),
                String::from("gold"))]))
            ],
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_map_key_22 =
            &String::from("second"); let __terrane_index_place_23 =
            __terrane_raised(map_grid.get(__terrane_map_key_22)
            .ok_or(terrane_collection_support::MissingKey), 21 /* terrane-site: src/main.trn:50:24-50:42 */); let __terrane_map_key_24 =
            &String::from("left"); let __terrane_index_place_25 =
            __terrane_raised(__terrane_index_place_23.get(__terrane_map_key_24)
            .ok_or(terrane_collection_support::MissingKey), 22 /* terrane-site: src/main.trn:50:24-50:50 */); let __terrane_native_reference_0 = &*
            __terrane_index_place_25; let __terrane_map_key_26 = &String::from("first");
            let __terrane_index_place_27 = __terrane_raised(map_grid
            .get(__terrane_map_key_26).ok_or(terrane_collection_support::MissingKey),
            23 /* terrane-site: src/main.trn:50:52-50:69 */); let __terrane_map_key_28
            = &String::from("right"); let __terrane_index_place_29 =
            __terrane_raised(__terrane_index_place_27.get(__terrane_map_key_28)
            .ok_or(terrane_collection_support::MissingKey), 24 /* terrane-site: src/main.trn:50:52-50:78 */); let __terrane_native_reference_1 = &*
            __terrane_index_place_29;
            __terrane_raised(join_text(__terrane_native_reference_0,
            __terrane_native_reference_1), 25 /* terrane-site: src/main.trn:50:13-50:78 */) })
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_sequence((&values)
            .as_vec(), (&values).as_vec()), 26 /* terrane-site: src/main.trn:51:13-51:42 */))
        );
        values_copy = values.clone();
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_sequence((&values)
            .as_vec(), (&values_copy).as_vec()), 27 /* terrane-site: src/main.trn:53:13-53:47 */))
        );
        {
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                ),
                28 /* terrane-site: src/main.trn:54:5-54:31 */,
            );
            let __terrane_value = String::from("changed list");
            let _ = __terrane_raised(
                values.set(__terrane_index, __terrane_value),
                28 /* terrane-site: src/main.trn:54:5-54:31 */,
            );
        }
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_sequence((&values)
            .as_vec(), (&values_copy).as_vec()), 29 /* terrane-site: src/main.trn:55:13-55:47 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            30 /* terrane-site: src/main.trn:56:19-56:20 */); __terrane_raised(values
            .get_or_error(__terrane_index), 31 /* terrane-site: src/main.trn:56:12-56:21 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            32 /* terrane-site: src/main.trn:57:24-57:25 */);
            __terrane_raised(values_copy.get_or_error(__terrane_index),
            33 /* terrane-site: src/main.trn:57:12-57:26 */) })
        );
        names = terrane_collection_support::List::<
            String,
        >::new(vec![String::from("Alice"), String::from("Bob")]);
        updated = with_name(names.clone(), String::from("Charlie"));
        println!(
            "{}{}{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(names
            .length())), String::from(" "), terrane_scalar_support::scalar_text(&{ let
            __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(2_i128)),
            34 /* terrane-site: src/main.trn:60:39-60:40 */); __terrane_raised(updated
            .get_or_error(__terrane_index), 35 /* terrane-site: src/main.trn:60:31-60:41 */) })
        );
        add_name(&mut names, String::from("Dora"));
        println!(
            "{}{}{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(2_i128)),
            36 /* terrane-site: src/main.trn:62:18-62:19 */); __terrane_raised(names
            .get_or_error(__terrane_index), 37 /* terrane-site: src/main.trn:62:12-62:20 */) }), String::from(" "),
            terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(2_i128)),
            38 /* terrane-site: src/main.trn:62:35-62:36 */); __terrane_raised(updated
            .get_or_error(__terrane_index), 39 /* terrane-site: src/main.trn:62:27-62:37 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(witness::same_generic(&text, &text)) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "native-read-witness",
            "witness::same_generic")) }; Ok:: < _, crate ::TerraneForeignError > (value)
            } } (), 40 /* terrane-site: src/main.trn:63:13-63:37 */))
        );
        native = __terrane_raised(
            terrane_static_trn_5265636f7264_new(),
            41 /* terrane-site: src/main.trn:64:14-64:26 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_text(&native
            .text, &native.text), 42 /* terrane-site: src/main.trn:65:13-65:48 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&native).same(&native.text)) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "native-read-witness",
            "witness::Record::same")) }; Ok:: < _, crate ::TerraneForeignError > (value)
            } } (), 43 /* terrane-site: src/main.trn:66:13-66:37 */))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_5265636f7264_inspect(&item
            .text, &item.text), 44 /* terrane-site: src/main.trn:67:13-67:50 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_future = same_after_yield(&item.text, &item.text); async move {
            __terrane_raised_err(__terrane_future. await, 45 /* terrane-site: src/main.trn:68:18-68:56 */) } }). await, 45 /* terrane-site: src/main.trn:68:18-68:56 */))
        );
        copy = native.clone();
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = native.update();
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "native-read-witness",
                                    "witness::Record::update",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            46 /* terrane-site: src/main.trn:70:5-70:19 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&native.text));
        println!("{}", terrane_scalar_support::scalar_text(&copy.text));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = text.clone(); __terrane_raised(owned_text(__terrane_conversion_input_0),
            47 /* terrane-site: src/main.trn:73:13-73:29 */) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&text));
        {
            let __terrane_value: String = String::from("changed");
            item.text = __terrane_value;
        }
        println!("{}", terrane_scalar_support::scalar_text(&item.text));
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_text(&item
            .text, &item.text), 48 /* terrane-site: src/main.trn:77:13-77:44 */))
        );
        __terrane_raised(
            update_record(&mut native),
            49 /* terrane-site: src/main.trn:78:5-78:26 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&native.text));
        println!("{}", terrane_scalar_support::scalar_text(&copy.text));
        reader = std::sync::Arc::new(move |argument_0: String, argument_1: String| __terrane_raised(
            same_text(&argument_0, &argument_1),
            50 /* terrane-site: src/main.trn:81:14-81:23 */,
        ));
        println!(
            "{}", terrane_scalar_support::scalar_text(&reader(text.clone(), text
            .clone()))
        );
        shared = std::sync::Arc::new(
            TerraneSharedCell::new(Holder::terrane_construct()),
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_30 =
            &shared; let __terrane_native_read_guard_0 = &* __terrane_owner_30.lock()
            .expect("shared reference lock poisoned");
            __terrane_raised(same_text(&__terrane_native_read_guard_0.text,
            &__terrane_native_read_guard_0.text), 51 /* terrane-site: src/main.trn:84:13-84:48 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_31 =
            &shared; let __terrane_native_read_guard_0 = &* __terrane_owner_31.lock()
            .expect("shared reference lock poisoned");
            __terrane_raised(same_bytes(&__terrane_native_read_guard_0.data,
            &__terrane_native_read_guard_0.data), 52 /* terrane-site: src/main.trn:85:13-85:49 */) })
        );
        pending = {
            let __terrane_native_value_0 = {
                let __terrane_snapshot = shared
                    .lock()
                    .expect("shared reference lock poisoned")
                    .text
                    .clone();
                __terrane_snapshot
            };
            async move {
                let __terrane_future = echo_after_yield(&__terrane_native_value_0);
                __terrane_raised_err(
                    __terrane_future.await,
                    53 /* terrane-site: src/main.trn:86:15-86:44 */,
                )
            }
        };
        {
            let __terrane_owner_32 = &shared;
            let __terrane_value: String = String::from("replacement before polling");
            __terrane_owner_32.lock().expect("shared reference lock poisoned").text = __terrane_value;
        }
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await(pending)
            . await, 54 /* terrane-site: src/main.trn:88:18-88:25 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_snapshot = shared
            .lock().expect("shared reference lock poisoned").text.clone();
            __terrane_snapshot })
        );
        async_reader = std::sync::Arc::new(move |
            argument_0: String,
        | -> std::pin::Pin<Box<dyn Future<Output = _>>> {
            Box::pin(async move {
                __terrane_raised(
                    echo_after_yield(&argument_0).await,
                    55 /* terrane-site: src/main.trn:90:20-90:36 */,
                )
            })
        });
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_await(async_reader(text
            .clone())). await)
        );
        erased = <Inspect>::from(Inspector::terrane_construct());
        println!(
            "{}", terrane_scalar_support::scalar_text(&(&erased).inspect_text(&text,
            &text))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&(&erased)
            .inspect_strings((&values).as_vec(), (&values).as_vec()))
        );
        observer = &erased;
        println!(
            "{}", terrane_scalar_support::scalar_text(&(&* observer).inspect_text(&text,
            &text))
        );
        inspect_callback = {
            let receiver = erased.clone();
            std::sync::Arc::new(move |argument_0: String, argument_1: String| {
                receiver.inspect_text(&argument_0, &argument_1)
            })
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&inspect_callback(text.clone(),
            text))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_snapshot_0
            = { let __terrane_snapshot_33 = (* &native.text).clone();
            __terrane_snapshot_33 };
            __terrane_raised(join_text(&__terrane_native_snapshot_0,
            &__terrane_raised(take_text(&mut native), 56 /* terrane-site: src/main.trn:99:38-99:55 */)), 57 /* terrane-site: src/main.trn:99:13-99:56 */) })
        );
        {
            let __terrane_value: String = String::from("old receiver");
            native.text = __terrane_value;
        }
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_string_receiver_35
            = { let __terrane_snapshot_34 = (* &native.text).clone();
            __terrane_snapshot_34 }; let __terrane_string_argument_0 =
            &__terrane_raised(take_text(&mut native), 58 /* terrane-site: src/main.trn:101:36-101:53 */); __terrane_string_receiver_35
            .contains(std::convert::AsRef:: < str >
            ::as_ref(&__terrane_string_argument_0)) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&native.text));
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_sequence(&native
            .texts, &native.texts), 59 /* terrane-site: src/main.trn:103:13-103:54 */))
        );
        let __terrane_iterable_0 = &native.texts;
        let mut __terrane_iterator_0 = __terrane_iterable_0.iter();
        loop {
            word = match __terrane_iterator_0.next() {
                Some(item) => item,
                None => break,
            };
            println!("{}", terrane_scalar_support::scalar_text(&* word));
        }
        list_reader = std::sync::Arc::new(move |
            argument_0: terrane_collection_support::List<String>,
            argument_1: terrane_collection_support::List<String>|
        __terrane_raised(
            same_sequence(argument_0.as_vec(), argument_1.as_vec()),
            60 /* terrane-site: src/main.trn:106:19-106:32 */,
        ));
        println!(
            "{}", terrane_scalar_support::scalar_text(&list_reader(values.clone(), values
            .clone()))
        );
        list_inspector = {
            let receiver = erased;
            std::sync::Arc::new(move |
                argument_0: terrane_collection_support::List<String>,
                argument_1: terrane_collection_support::List<String>|
            receiver.inspect_strings(argument_0.as_vec(), argument_1.as_vec()))
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&list_inspector(values.clone(),
            values.clone()))
        );
        before = String::from("before replacement");
        pending_value = {
            let __terrane_native_value_0 = before;
            async move {
                let __terrane_future = echo_after_yield(&__terrane_native_value_0);
                __terrane_raised_err(
                    __terrane_future.await,
                    61 /* terrane-site: src/main.trn:111:21-111:45 */,
                )
            }
        };
        before = String::from("after replacement");
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await(pending_value)
            . await, 62 /* terrane-site: src/main.trn:113:18-113:31 */))
        );
        println!("{}", terrane_scalar_support::scalar_text(&before));
        address = __terrane_raised(
            sequence_address((&values).as_vec()),
            63 /* terrane-site: src/main.trn:115:15-115:39 */,
        );
        pending_list = {
            let __terrane_native_value_0 = values.clone();
            async move {
                let __terrane_future = read_sequence_after_yield(
                    (&__terrane_native_value_0).as_vec(),
                );
                __terrane_raised_err(
                    __terrane_future.await,
                    64 /* terrane-site: src/main.trn:116:20-116:53 */,
                )
            }
        };
        {
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                ),
                65 /* terrane-site: src/main.trn:117:5-117:38 */,
            );
            let __terrane_value = String::from("after retained read");
            let _ = __terrane_raised(
                values.set(__terrane_index, __terrane_value),
                65 /* terrane-site: src/main.trn:117:5-117:38 */,
            );
        }
        observed = __terrane_traced(
            __terrane_await(pending_list).await,
            66 /* terrane-site: src/main.trn:118:22-118:34 */,
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&(terrane_int_support::Int::from(observed
            .address as i128) == address))
        );
        println!("{}", terrane_scalar_support::scalar_text(&observed.first));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            67 /* terrane-site: src/main.trn:121:19-121:20 */);
            __terrane_raised(values.get_or_error(__terrane_index), 68 /* terrane-site: src/main.trn:121:12-121:21 */) })
        );
        method_input = String::from("before method");
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_future = { let __terrane_call = (&native)
            .echo_after_yield(&method_input); Box::pin(async move { { let value = crate
            ::__terrane_dependency_await_unwind(__terrane_call). await .map_err(| payload
            | crate ::__terrane_dependency_panic(payload, "native-read-witness",
            "witness::Record::echo_after_yield")) ?; Ok:: < _, crate
            ::TerraneForeignError > (value) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 69 /* terrane-site: src/main.trn:123:18-123:55 */) } }). await, 69 /* terrane-site: src/main.trn:123:18-123:55 */))
        );
        method_input = String::from("after method");
        println!("{}", terrane_scalar_support::scalar_text(&method_input));
        println!("{}", terrane_scalar_support::scalar_text(&native.text));
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_native_value_0 = { let __terrane_snapshot = shared.lock()
            .expect("shared reference lock poisoned").text.clone(); __terrane_snapshot };
            let __terrane_native_future_receiver = &native; async move { let
            __terrane_future = { let __terrane_call = __terrane_native_future_receiver
            .echo_after_yield(&__terrane_native_value_0); Box::pin(async move { { let
            value = crate ::__terrane_dependency_await_unwind(__terrane_call). await
            .map_err(| payload | crate ::__terrane_dependency_panic(payload,
            "native-read-witness", "witness::Record::echo_after_yield")) ?; Ok:: < _,
            crate ::TerraneForeignError > (value) } }) };
            __terrane_raised_err(__terrane_future. await, 70 /* terrane-site: src/main.trn:127:18-127:54 */) } }). await, 70 /* terrane-site: src/main.trn:127:18-127:54 */))
        );
        println!("{}", terrane_scalar_support::scalar_text(&native.text));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let
            __terrane_index_collection_38 = { let __terrane_owner_36 = &shared; let
            __terrane_snapshot_37 = (* &__terrane_owner_36.lock()
            .expect("shared reference lock poisoned").items).clone();
            __terrane_snapshot_37 }; let __terrane_index_39 =
            __terrane_raised(terrane_collection_support::index_from_int(&{ let
            __terrane_snapshot = shared.lock().expect("shared reference lock poisoned").n
            .clone(); __terrane_snapshot }), 71 /* terrane-site: src/main.trn:129:24-129:46 */); let __terrane_index_place_40 =
            __terrane_raised(__terrane_index_collection_38.get(__terrane_index_39)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_39)),
            71 /* terrane-site: src/main.trn:129:24-129:46 */); let
            __terrane_native_reference_0 = &* __terrane_index_place_40;
            __terrane_raised(join_text(__terrane_native_reference_0, "tail"),
            72 /* terrane-site: src/main.trn:129:13-129:54 */) })
        );
        alias = shared.clone();
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_snapshot_0
            = { let __terrane_index_collection_43 = { let __terrane_owner_41 = &shared;
            let __terrane_snapshot_42 = (* &__terrane_owner_41.lock()
            .expect("shared reference lock poisoned").items).clone();
            __terrane_snapshot_42 }; let __terrane_index_44 =
            __terrane_raised(terrane_collection_support::index_from_int(&{ let
            __terrane_snapshot = alias.lock().expect("shared reference lock poisoned").n
            .clone(); __terrane_snapshot }), 73 /* terrane-site: src/main.trn:131:24-131:45 */); let __terrane_index_place_45 =
            __terrane_raised(__terrane_index_collection_43.get(__terrane_index_44)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_44)),
            73 /* terrane-site: src/main.trn:131:24-131:45 */); let
            __terrane_snapshot_46 = (* &* __terrane_index_place_45).clone();
            __terrane_snapshot_46 }; let __terrane_native_snapshot_1 = { let
            __terrane_owner_47 = &alias; let __terrane_read_guard_48 = __terrane_owner_47
            .lock().expect("shared reference lock poisoned"); let __terrane_index_49 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            74 /* terrane-site: src/main.trn:131:47-131:61 */); let
            __terrane_index_place_50 = __terrane_raised(__terrane_read_guard_48.items
            .get(__terrane_index_49).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_49)),
            74 /* terrane-site: src/main.trn:131:47-131:61 */); let
            __terrane_snapshot_51 = (* &* __terrane_index_place_50).clone();
            __terrane_snapshot_51 };
            __terrane_raised(join_text(&__terrane_native_snapshot_0,
            &__terrane_native_snapshot_1), 75 /* terrane-site: src/main.trn:131:13-131:61 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_snapshot_0
            = { let __terrane_index_collection_54 = { let __terrane_owner_52 = &shared;
            let __terrane_snapshot_53 = (* &__terrane_owner_52.lock()
            .expect("shared reference lock poisoned").entries).clone();
            __terrane_snapshot_53 }; let __terrane_map_key_55 = &{ let __terrane_snapshot
            = alias.lock().expect("shared reference lock poisoned").key.clone();
            __terrane_snapshot }; let __terrane_index_place_56 =
            __terrane_raised(__terrane_index_collection_54.get(__terrane_map_key_55)
            .ok_or(terrane_collection_support::MissingKey), 76 /* terrane-site: src/main.trn:132:24-132:49 */); let __terrane_snapshot_57 = (* &*
            __terrane_index_place_56).clone(); __terrane_snapshot_57 }; let
            __terrane_native_snapshot_1 = { let __terrane_owner_58 = &alias; let
            __terrane_read_guard_59 = __terrane_owner_58.lock()
            .expect("shared reference lock poisoned"); let __terrane_map_key_60 =
            &String::from("first"); let __terrane_index_place_61 =
            __terrane_raised(__terrane_read_guard_59.entries.get(__terrane_map_key_60)
            .ok_or(terrane_collection_support::MissingKey), 77 /* terrane-site: src/main.trn:132:51-132:73 */); let __terrane_snapshot_62 = (* &*
            __terrane_index_place_61).clone(); __terrane_snapshot_62 };
            __terrane_raised(join_text(&__terrane_native_snapshot_0,
            &__terrane_native_snapshot_1), 78 /* terrane-site: src/main.trn:132:13-132:73 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_snapshot_0
            = { let __terrane_owner_63 = &shared; let __terrane_read_guard_64 =
            __terrane_owner_63.lock().expect("shared reference lock poisoned"); let
            __terrane_index_65 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            79 /* terrane-site: src/main.trn:133:24-133:39 */); let
            __terrane_index_place_66 = __terrane_raised(__terrane_read_guard_64.items
            .get(__terrane_index_65).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_65)),
            79 /* terrane-site: src/main.trn:133:24-133:39 */); let
            __terrane_snapshot_67 = (* &* __terrane_index_place_66).clone();
            __terrane_snapshot_67 }; let __terrane_native_snapshot_1 = { let
            __terrane_owner_68 = &shared; let __terrane_read_guard_69 =
            __terrane_owner_68.lock().expect("shared reference lock poisoned"); let
            __terrane_index_70 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            80 /* terrane-site: src/main.trn:133:41-133:56 */); let
            __terrane_index_place_71 = __terrane_raised(__terrane_read_guard_69.items
            .get(__terrane_index_70).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_70)),
            80 /* terrane-site: src/main.trn:133:41-133:56 */); let
            __terrane_snapshot_72 = (* &* __terrane_index_place_71).clone();
            __terrane_snapshot_72 }; let __terrane_native_snapshot_2 = { let
            __terrane_owner_73 = &alias; let __terrane_read_guard_74 = __terrane_owner_73
            .lock().expect("shared reference lock poisoned"); let __terrane_index_75 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            81 /* terrane-site: src/main.trn:133:58-133:72 */); let
            __terrane_index_place_76 = __terrane_raised(__terrane_read_guard_74.items
            .get(__terrane_index_75).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_75)),
            81 /* terrane-site: src/main.trn:133:58-133:72 */); let
            __terrane_snapshot_77 = (* &* __terrane_index_place_76).clone();
            __terrane_snapshot_77 }; let __terrane_native_snapshot_3 = { let
            __terrane_owner_78 = &alias; let __terrane_read_guard_79 = __terrane_owner_78
            .lock().expect("shared reference lock poisoned"); let __terrane_index_80 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            82 /* terrane-site: src/main.trn:133:74-133:88 */); let
            __terrane_index_place_81 = __terrane_raised(__terrane_read_guard_79.items
            .get(__terrane_index_80).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_80)),
            82 /* terrane-site: src/main.trn:133:74-133:88 */); let
            __terrane_snapshot_82 = (* &* __terrane_index_place_81).clone();
            __terrane_snapshot_82 };
            __terrane_raised(join_four(&__terrane_native_snapshot_0,
            &__terrane_native_snapshot_1, &__terrane_native_snapshot_2,
            &__terrane_native_snapshot_3), 83 /* terrane-site: src/main.trn:133:13-133:88 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_snapshot_0
            = { let __terrane_owner_83 = &shared; let __terrane_read_guard_84 =
            __terrane_owner_83.lock().expect("shared reference lock poisoned"); let
            __terrane_index_85 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            84 /* terrane-site: src/main.trn:134:24-134:39 */); let
            __terrane_index_place_86 = __terrane_raised(__terrane_read_guard_84.items
            .get(__terrane_index_85).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_85)),
            84 /* terrane-site: src/main.trn:134:24-134:39 */); let
            __terrane_snapshot_87 = (* &* __terrane_index_place_86).clone();
            __terrane_snapshot_87 }; let __terrane_index_88 =
            __terrane_raised(terrane_collection_support::index_from_int(&{ let
            __terrane_snapshot = shared.lock().expect("shared reference lock poisoned").n
            .clone(); __terrane_snapshot }), 85 /* terrane-site: src/main.trn:134:41-134:57 */); let __terrane_index_place_89 =
            __terrane_raised(values.get(__terrane_index_88).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_88)),
            85 /* terrane-site: src/main.trn:134:41-134:57 */); let
            __terrane_native_reference_1 = &* __terrane_index_place_89;
            __terrane_raised(join_text(&__terrane_native_snapshot_0,
            __terrane_native_reference_1), 86 /* terrane-site: src/main.trn:134:13-134:57 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_await({ let
            __terrane_shared_call_handle = shared.clone();
            Holder::__terrane_shared_async_joined_read(__terrane_shared_call_handle) }).
            await)
        );
    });
}
