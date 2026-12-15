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
                0 /* terrane-site: src/main.trn:19:28-19:46 */,
            );
            let __terrane_index_place_1 = __terrane_raised(
                self
                    .items
                    .get(__terrane_index_0)
                    .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                        __terrane_index_0,
                    )),
                0 /* terrane-site: src/main.trn:19:28-19:46 */,
            );
            let __terrane_native_reference_0 = &*__terrane_index_place_1;
            __terrane_raised(
                join_text(__terrane_native_reference_0, "tail"),
                1 /* terrane-site: src/main.trn:19:17-19:54 */,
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
                0 /* terrane-site: src/main.trn:19:28-19:46 */,
            );
            let __terrane_index_place_5 = __terrane_raised(
                __terrane_index_collection_3
                    .get(__terrane_index_4)
                    .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                        __terrane_index_4,
                    )),
                0 /* terrane-site: src/main.trn:19:28-19:46 */,
            );
            let __terrane_native_reference_0 = &*__terrane_index_place_5;
            __terrane_raised(
                join_text(__terrane_native_reference_0, "tail"),
                1 /* terrane-site: src/main.trn:19:17-19:54 */,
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
    fn replace(&self, items: &mut std::vec::Vec<String>, text: String) {
        || -> Result<(), crate::TerraneForeignError> {
            let __terrane_default = <Inspector as witness::Inspect>::replace(
                &*self,
                items,
                text,
            );
            Ok(__terrane_default)
        }()
            .unwrap_or_else(|error| std::panic::resume_unwind(
                std::boxed::Box::new(error.render()),
            ))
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
        &item.text), 2 /* terrane-site: src/main.trn:26:13-26:44 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_string(&item
        .text, &item.text), 3 /* terrane-site: src/main.trn:27:13-27:46 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_bytes(&item
        .data, &item.data), 4 /* terrane-site: src/main.trn:28:13-28:45 */))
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
fn forward_write(items: &mut terrane_collection_support::List<String>) {
    {
        let __terrane_shared_argument_0 = (&mut *items).make_unique();
        let __terrane_conversion_input_1 = String::from("forwarded");
        __terrane_raised(
            replace_first(__terrane_shared_argument_0, __terrane_conversion_input_1),
            5 /* terrane-site: src/main.trn:38:5-38:38 */,
        )
    };
}
fn traced(label: String) -> terrane_collection_support::List<String> {
    println!("{}", terrane_scalar_support::scalar_text(&label));
    return terrane_collection_support::List::<String>::new(vec![label]);
}
fn main() {
    __terrane_run(async move {
        let text: String;
        let mut data: Vec<u8>;
        let mut item: Holder;
        let mut values: terrane_collection_support::List<String>;
        let mut nested: terrane_collection_support::List<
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
        let original: terrane_collection_support::List<String>;
        let mut updated_list: terrane_collection_support::List<String>;
        let unique_address: terrane_int_support::Int;
        let write_list: std::sync::Arc<
            dyn Fn(
                &mut terrane_collection_support::List<String>,
                String,
            ) -> () + Send + Sync,
        >;
        let write_interface: std::sync::Arc<
            dyn Fn(
                &mut terrane_collection_support::List<String>,
                String,
            ) -> () + Send + Sync,
        >;
        let frozen: terrane_collection_support::List<String>;
        let owned: terrane_collection_support::List<String>;
        let owned_address: terrane_int_support::Int;
        let wide: i64;
        let mut tokens: terrane_collection_support::List<Ticket>;
        let retained_tokens: terrane_collection_support::List<Ticket>;
        let pending_tickets;
        text = String::from("ordinary storage");
        data = Vec::<u8>::from([65, 66, 67]);
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_text(&text,
            &text), 6 /* terrane-site: src/main.trn:47:13-47:34 */))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_string(&text,
            &text), 7 /* terrane-site: src/main.trn:48:13-48:36 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_bytes(&data,
            &data), 8 /* terrane-site: src/main.trn:49:13-49:35 */))
        );
        item = Holder::terrane_construct();
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_text(&item
            .text, &item.text), 9 /* terrane-site: src/main.trn:51:13-51:44 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_bytes(&item
            .data, &item.data), 10 /* terrane-site: src/main.trn:52:13-52:45 */))
        );
        read_holder(&item);
        values = terrane_collection_support::List::<
            String,
        >::new(vec![String::from("indexed storage"), String::from("second")]);
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_6 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            11 /* terrane-site: src/main.trn:55:24-55:33 */); let
            __terrane_index_place_7 = __terrane_raised(values.get(__terrane_index_6)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_6)),
            11 /* terrane-site: src/main.trn:55:24-55:33 */); let
            __terrane_native_reference_0 = &* __terrane_index_place_7; let
            __terrane_index_8 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            12 /* terrane-site: src/main.trn:55:35-55:44 */); let
            __terrane_index_place_9 = __terrane_raised(values.get(__terrane_index_8)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_8)),
            12 /* terrane-site: src/main.trn:55:35-55:44 */); let
            __terrane_native_reference_1 = &* __terrane_index_place_9;
            __terrane_raised(same_text(__terrane_native_reference_0,
            __terrane_native_reference_1), 13 /* terrane-site: src/main.trn:55:13-55:44 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index_10 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            14 /* terrane-site: src/main.trn:56:24-56:33 */); let
            __terrane_index_place_11 = __terrane_raised(values.get(__terrane_index_10)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_10)),
            14 /* terrane-site: src/main.trn:56:24-56:33 */); let
            __terrane_native_reference_0 = &* __terrane_index_place_11; let
            __terrane_index_12 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            15 /* terrane-site: src/main.trn:56:35-56:44 */); let
            __terrane_index_place_13 = __terrane_raised(values.get(__terrane_index_12)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_12)),
            15 /* terrane-site: src/main.trn:56:35-56:44 */); let
            __terrane_native_reference_1 = &* __terrane_index_place_13;
            __terrane_raised(join_text(__terrane_native_reference_0,
            __terrane_native_reference_1), 16 /* terrane-site: src/main.trn:56:13-56:44 */) })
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
            17 /* terrane-site: src/main.trn:58:24-58:33 */); let
            __terrane_index_place_15 = __terrane_raised(nested.get(__terrane_index_14)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_14)),
            17 /* terrane-site: src/main.trn:58:24-58:33 */); let __terrane_index_16 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            18 /* terrane-site: src/main.trn:58:24-58:36 */); let
            __terrane_index_place_17 = __terrane_raised(__terrane_index_place_15
            .get(__terrane_index_16).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_16)),
            18 /* terrane-site: src/main.trn:58:24-58:36 */); let
            __terrane_native_reference_0 = &* __terrane_index_place_17; let
            __terrane_index_18 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            19 /* terrane-site: src/main.trn:58:38-58:47 */); let
            __terrane_index_place_19 = __terrane_raised(nested.get(__terrane_index_18)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_18)),
            19 /* terrane-site: src/main.trn:58:38-58:47 */); let __terrane_index_20 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            20 /* terrane-site: src/main.trn:58:38-58:50 */); let
            __terrane_index_place_21 = __terrane_raised(__terrane_index_place_19
            .get(__terrane_index_20).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_20)),
            20 /* terrane-site: src/main.trn:58:38-58:50 */); let
            __terrane_native_reference_1 = &* __terrane_index_place_21;
            __terrane_raised(join_text(__terrane_native_reference_0,
            __terrane_native_reference_1), 21 /* terrane-site: src/main.trn:58:13-58:50 */) })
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
            .ok_or(terrane_collection_support::MissingKey), 22 /* terrane-site: src/main.trn:60:24-60:42 */); let __terrane_map_key_24 =
            &String::from("left"); let __terrane_index_place_25 =
            __terrane_raised(__terrane_index_place_23.get(__terrane_map_key_24)
            .ok_or(terrane_collection_support::MissingKey), 23 /* terrane-site: src/main.trn:60:24-60:50 */); let __terrane_native_reference_0 = &*
            __terrane_index_place_25; let __terrane_map_key_26 = &String::from("first");
            let __terrane_index_place_27 = __terrane_raised(map_grid
            .get(__terrane_map_key_26).ok_or(terrane_collection_support::MissingKey),
            24 /* terrane-site: src/main.trn:60:52-60:69 */); let __terrane_map_key_28
            = &String::from("right"); let __terrane_index_place_29 =
            __terrane_raised(__terrane_index_place_27.get(__terrane_map_key_28)
            .ok_or(terrane_collection_support::MissingKey), 25 /* terrane-site: src/main.trn:60:52-60:78 */); let __terrane_native_reference_1 = &*
            __terrane_index_place_29;
            __terrane_raised(join_text(__terrane_native_reference_0,
            __terrane_native_reference_1), 26 /* terrane-site: src/main.trn:60:13-60:78 */) })
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_sequence((&values)
            .as_vec(), (&values).as_vec()), 27 /* terrane-site: src/main.trn:61:13-61:42 */))
        );
        values_copy = values.clone();
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_sequence((&values)
            .as_vec(), (&values_copy).as_vec()), 28 /* terrane-site: src/main.trn:63:13-63:47 */))
        );
        {
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                ),
                29 /* terrane-site: src/main.trn:64:5-64:31 */,
            );
            let __terrane_value = String::from("changed list");
            let _ = __terrane_raised(
                values.set(__terrane_index, __terrane_value),
                29 /* terrane-site: src/main.trn:64:5-64:31 */,
            );
        }
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_sequence((&values)
            .as_vec(), (&values_copy).as_vec()), 30 /* terrane-site: src/main.trn:65:13-65:47 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            31 /* terrane-site: src/main.trn:66:19-66:20 */); __terrane_raised(values
            .get_or_error(__terrane_index), 32 /* terrane-site: src/main.trn:66:12-66:21 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            33 /* terrane-site: src/main.trn:67:24-67:25 */);
            __terrane_raised(values_copy.get_or_error(__terrane_index),
            34 /* terrane-site: src/main.trn:67:12-67:26 */) })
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
            35 /* terrane-site: src/main.trn:70:39-70:40 */); __terrane_raised(updated
            .get_or_error(__terrane_index), 36 /* terrane-site: src/main.trn:70:31-70:41 */) })
        );
        add_name(&mut names, String::from("Dora"));
        println!(
            "{}{}{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(2_i128)),
            37 /* terrane-site: src/main.trn:72:18-72:19 */); __terrane_raised(names
            .get_or_error(__terrane_index), 38 /* terrane-site: src/main.trn:72:12-72:20 */) }), String::from(" "),
            terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(2_i128)),
            39 /* terrane-site: src/main.trn:72:35-72:36 */); __terrane_raised(updated
            .get_or_error(__terrane_index), 40 /* terrane-site: src/main.trn:72:27-72:37 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(witness::same_generic(&text, &text)) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "native-read-witness",
            "witness::same_generic")) }; Ok:: < _, crate ::TerraneForeignError > (value)
            } } (), 41 /* terrane-site: src/main.trn:73:13-73:37 */))
        );
        native = __terrane_raised(
            terrane_static_trn_5265636f7264_new(),
            42 /* terrane-site: src/main.trn:74:14-74:26 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_text(&native
            .text, &native.text), 43 /* terrane-site: src/main.trn:75:13-75:48 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&native).same(&native.text)) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "native-read-witness",
            "witness::Record::same")) }; Ok:: < _, crate ::TerraneForeignError > (value)
            } } (), 44 /* terrane-site: src/main.trn:76:13-76:37 */))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_5265636f7264_inspect(&item
            .text, &item.text), 45 /* terrane-site: src/main.trn:77:13-77:50 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_shared_argument_0 = &item.text; let __terrane_shared_argument_1
            = &item.text; { let __terrane_future =
            same_after_yield(__terrane_shared_argument_0, __terrane_shared_argument_1);
            async move { __terrane_raised_err(__terrane_future. await,
            46 /* terrane-site: src/main.trn:78:18-78:56 */) } } }). await,
            46 /* terrane-site: src/main.trn:78:18-78:56 */))
        );
        copy = native.clone();
        {
            match &mut native {
                __terrane_receiver => {
                    __terrane_raised(
                        std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| __terrane_receiver.update()),
                            )
                            .map_err(|payload| crate::__terrane_dependency_panic(
                                payload,
                                "native-read-witness",
                                "witness::Record::update",
                            )),
                        47 /* terrane-site: src/main.trn:80:5-80:19 */,
                    )
                }
            }
        };
        println!("{}", terrane_scalar_support::scalar_text(&native.text));
        println!("{}", terrane_scalar_support::scalar_text(&copy.text));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = text.clone(); __terrane_raised(owned_text(__terrane_conversion_input_0),
            48 /* terrane-site: src/main.trn:83:13-83:29 */) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&text));
        {
            let __terrane_value: String = String::from("changed");
            item.text = __terrane_value;
        }
        println!("{}", terrane_scalar_support::scalar_text(&item.text));
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(same_text(&item
            .text, &item.text), 49 /* terrane-site: src/main.trn:87:13-87:44 */))
        );
        __terrane_raised(
            update_record(&mut native),
            50 /* terrane-site: src/main.trn:88:5-88:26 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&native.text));
        println!("{}", terrane_scalar_support::scalar_text(&copy.text));
        reader = std::sync::Arc::new(move |argument_0: String, argument_1: String| __terrane_raised(
            same_text(&argument_0, &argument_1),
            51 /* terrane-site: src/main.trn:91:14-91:23 */,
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
            &__terrane_native_read_guard_0.text), 52 /* terrane-site: src/main.trn:94:13-94:48 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_owner_31 =
            &shared; let __terrane_native_read_guard_0 = &* __terrane_owner_31.lock()
            .expect("shared reference lock poisoned");
            __terrane_raised(same_bytes(&__terrane_native_read_guard_0.data,
            &__terrane_native_read_guard_0.data), 53 /* terrane-site: src/main.trn:95:13-95:49 */) })
        );
        pending = {
            let __terrane_native_lender_32 = {
                let __terrane_snapshot = shared
                    .lock()
                    .expect("shared reference lock poisoned")
                    .text
                    .clone();
                __terrane_snapshot
            };
            async move {
                let __terrane_future = echo_after_yield(&__terrane_native_lender_32);
                __terrane_raised_err(
                    __terrane_future.await,
                    54 /* terrane-site: src/main.trn:96:15-96:44 */,
                )
            }
        };
        {
            let __terrane_owner_33 = &shared;
            let __terrane_value: String = String::from("replacement before polling");
            __terrane_owner_33.lock().expect("shared reference lock poisoned").text = __terrane_value;
        }
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await(pending)
            . await, 55 /* terrane-site: src/main.trn:98:18-98:25 */))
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
                    56 /* terrane-site: src/main.trn:100:20-100:36 */,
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
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_lender_35 =
            { let __terrane_snapshot_34 = (* &native.text).clone(); __terrane_snapshot_34
            }; let __terrane_native_loan_36 = &__terrane_raised(take_text(&mut native),
            57 /* terrane-site: src/main.trn:109:38-109:55 */);
            __terrane_raised(join_text(&__terrane_native_lender_35,
            __terrane_native_loan_36), 58 /* terrane-site: src/main.trn:109:13-109:56 */) })
        );
        {
            let __terrane_value: String = String::from("old receiver");
            native.text = __terrane_value;
        }
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_string_receiver_38
            = { let __terrane_snapshot_37 = (* &native.text).clone();
            __terrane_snapshot_37 }; let __terrane_string_argument_0 =
            &__terrane_raised(take_text(&mut native), 59 /* terrane-site: src/main.trn:111:36-111:53 */); __terrane_string_receiver_38
            .contains(std::convert::AsRef:: < str >
            ::as_ref(&__terrane_string_argument_0)) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&native.text));
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_sequence(&native
            .texts, &native.texts), 60 /* terrane-site: src/main.trn:113:13-113:54 */))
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
            61 /* terrane-site: src/main.trn:116:19-116:32 */,
        ));
        println!(
            "{}", terrane_scalar_support::scalar_text(&list_reader(values.clone(), values
            .clone()))
        );
        list_inspector = {
            let receiver = erased.clone();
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
            let __terrane_native_lender_39 = before;
            async move {
                let __terrane_future = echo_after_yield(&__terrane_native_lender_39);
                __terrane_raised_err(
                    __terrane_future.await,
                    62 /* terrane-site: src/main.trn:121:21-121:45 */,
                )
            }
        };
        before = String::from("after replacement");
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await(pending_value)
            . await, 63 /* terrane-site: src/main.trn:123:18-123:31 */))
        );
        println!("{}", terrane_scalar_support::scalar_text(&before));
        address = __terrane_raised(
            sequence_address((&values).as_vec()),
            64 /* terrane-site: src/main.trn:125:15-125:39 */,
        );
        pending_list = {
            let __terrane_native_lender_40 = values.clone();
            async move {
                let __terrane_future = read_sequence_after_yield(
                    (&__terrane_native_lender_40).as_vec(),
                );
                __terrane_raised_err(
                    __terrane_future.await,
                    65 /* terrane-site: src/main.trn:126:20-126:53 */,
                )
            }
        };
        {
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                ),
                66 /* terrane-site: src/main.trn:127:5-127:38 */,
            );
            let __terrane_value = String::from("after retained read");
            let _ = __terrane_raised(
                values.set(__terrane_index, __terrane_value),
                66 /* terrane-site: src/main.trn:127:5-127:38 */,
            );
        }
        observed = __terrane_traced(
            __terrane_await(pending_list).await,
            67 /* terrane-site: src/main.trn:128:22-128:34 */,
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
            68 /* terrane-site: src/main.trn:131:19-131:20 */);
            __terrane_raised(values.get_or_error(__terrane_index), 69 /* terrane-site: src/main.trn:131:12-131:21 */) })
        );
        method_input = String::from("before method");
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_native_input_0 = &native; let __terrane_shared_argument_0 =
            &method_input; { let __terrane_future = { let __terrane_call = crate
            ::__terrane_dependency_unwind(| | __terrane_native_input_0
            .echo_after_yield(__terrane_shared_argument_0)); Box::pin(async move { { let
            value = crate ::__terrane_dependency_await_unwind(__terrane_call,
            std::convert::identity). await .map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "native-read-witness",
            "witness::Record::echo_after_yield")) ?; Ok:: < _, crate
            ::TerraneForeignError > (value) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 70 /* terrane-site: src/main.trn:133:18-133:55 */) } } }). await, 70 /* terrane-site: src/main.trn:133:18-133:55 */))
        );
        method_input = String::from("after method");
        println!("{}", terrane_scalar_support::scalar_text(&method_input));
        println!("{}", terrane_scalar_support::scalar_text(&native.text));
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_native_future_receiver = &native; let
            __terrane_native_lender_43 = { let __terrane_owner_41 = &shared; let
            __terrane_snapshot_42 = (* &__terrane_owner_41.lock()
            .expect("shared reference lock poisoned").text).clone();
            __terrane_snapshot_42 }; async move { let __terrane_future = { let
            __terrane_call = crate ::__terrane_dependency_unwind(| |
            __terrane_native_future_receiver
            .echo_after_yield(&__terrane_native_lender_43)); Box::pin(async move { { let
            value = crate ::__terrane_dependency_await_unwind(__terrane_call,
            std::convert::identity). await .map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "native-read-witness",
            "witness::Record::echo_after_yield")) ?; Ok:: < _, crate
            ::TerraneForeignError > (value) } }) }; __terrane_raised_err(__terrane_future
            . await, 71 /* terrane-site: src/main.trn:137:18-137:54 */) } }). await,
            71 /* terrane-site: src/main.trn:137:18-137:54 */))
        );
        println!("{}", terrane_scalar_support::scalar_text(&native.text));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let
            __terrane_index_collection_46 = { let __terrane_owner_44 = &shared; let
            __terrane_snapshot_45 = (* &__terrane_owner_44.lock()
            .expect("shared reference lock poisoned").items).clone();
            __terrane_snapshot_45 }; let __terrane_index_47 =
            __terrane_raised(terrane_collection_support::index_from_int(&{ let
            __terrane_snapshot = shared.lock().expect("shared reference lock poisoned").n
            .clone(); __terrane_snapshot }), 72 /* terrane-site: src/main.trn:139:24-139:46 */); let __terrane_index_place_48 =
            __terrane_raised(__terrane_index_collection_46.get(__terrane_index_47)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_47)),
            72 /* terrane-site: src/main.trn:139:24-139:46 */); let
            __terrane_native_reference_0 = &* __terrane_index_place_48;
            __terrane_raised(join_text(__terrane_native_reference_0, "tail"),
            73 /* terrane-site: src/main.trn:139:13-139:54 */) })
        );
        alias = shared.clone();
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_lender_55 =
            { let __terrane_index_collection_51 = { let __terrane_owner_49 = &shared; let
            __terrane_snapshot_50 = (* &__terrane_owner_49.lock()
            .expect("shared reference lock poisoned").items).clone();
            __terrane_snapshot_50 }; let __terrane_index_52 =
            __terrane_raised(terrane_collection_support::index_from_int(&{ let
            __terrane_snapshot = alias.lock().expect("shared reference lock poisoned").n
            .clone(); __terrane_snapshot }), 74 /* terrane-site: src/main.trn:141:24-141:45 */); let __terrane_index_place_53 =
            __terrane_raised(__terrane_index_collection_51.get(__terrane_index_52)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_52)),
            74 /* terrane-site: src/main.trn:141:24-141:45 */); let
            __terrane_snapshot_54 = (* &* __terrane_index_place_53).clone();
            __terrane_snapshot_54 }; let __terrane_native_lender_61 = { let
            __terrane_owner_56 = &alias; let __terrane_read_guard_57 = __terrane_owner_56
            .lock().expect("shared reference lock poisoned"); let __terrane_index_58 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            75 /* terrane-site: src/main.trn:141:47-141:61 */); let
            __terrane_index_place_59 = __terrane_raised(__terrane_read_guard_57.items
            .get(__terrane_index_58).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_58)),
            75 /* terrane-site: src/main.trn:141:47-141:61 */); let
            __terrane_snapshot_60 = (* &* __terrane_index_place_59).clone();
            __terrane_snapshot_60 };
            __terrane_raised(join_text(&__terrane_native_lender_55,
            &__terrane_native_lender_61), 76 /* terrane-site: src/main.trn:141:13-141:61 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_lender_68 =
            { let __terrane_index_collection_64 = { let __terrane_owner_62 = &shared; let
            __terrane_snapshot_63 = (* &__terrane_owner_62.lock()
            .expect("shared reference lock poisoned").entries).clone();
            __terrane_snapshot_63 }; let __terrane_map_key_65 = &{ let __terrane_snapshot
            = alias.lock().expect("shared reference lock poisoned").key.clone();
            __terrane_snapshot }; let __terrane_index_place_66 =
            __terrane_raised(__terrane_index_collection_64.get(__terrane_map_key_65)
            .ok_or(terrane_collection_support::MissingKey), 77 /* terrane-site: src/main.trn:142:24-142:49 */); let __terrane_snapshot_67 = (* &*
            __terrane_index_place_66).clone(); __terrane_snapshot_67 }; let
            __terrane_native_lender_74 = { let __terrane_owner_69 = &alias; let
            __terrane_read_guard_70 = __terrane_owner_69.lock()
            .expect("shared reference lock poisoned"); let __terrane_map_key_71 =
            &String::from("first"); let __terrane_index_place_72 =
            __terrane_raised(__terrane_read_guard_70.entries.get(__terrane_map_key_71)
            .ok_or(terrane_collection_support::MissingKey), 78 /* terrane-site: src/main.trn:142:51-142:73 */); let __terrane_snapshot_73 = (* &*
            __terrane_index_place_72).clone(); __terrane_snapshot_73 };
            __terrane_raised(join_text(&__terrane_native_lender_68,
            &__terrane_native_lender_74), 79 /* terrane-site: src/main.trn:142:13-142:73 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_lender_80 =
            { let __terrane_owner_75 = &shared; let __terrane_read_guard_76 =
            __terrane_owner_75.lock().expect("shared reference lock poisoned"); let
            __terrane_index_77 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            80 /* terrane-site: src/main.trn:143:24-143:39 */); let
            __terrane_index_place_78 = __terrane_raised(__terrane_read_guard_76.items
            .get(__terrane_index_77).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_77)),
            80 /* terrane-site: src/main.trn:143:24-143:39 */); let
            __terrane_snapshot_79 = (* &* __terrane_index_place_78).clone();
            __terrane_snapshot_79 }; let __terrane_native_lender_86 = { let
            __terrane_owner_81 = &shared; let __terrane_read_guard_82 =
            __terrane_owner_81.lock().expect("shared reference lock poisoned"); let
            __terrane_index_83 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            81 /* terrane-site: src/main.trn:143:41-143:56 */); let
            __terrane_index_place_84 = __terrane_raised(__terrane_read_guard_82.items
            .get(__terrane_index_83).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_83)),
            81 /* terrane-site: src/main.trn:143:41-143:56 */); let
            __terrane_snapshot_85 = (* &* __terrane_index_place_84).clone();
            __terrane_snapshot_85 }; let __terrane_native_lender_92 = { let
            __terrane_owner_87 = &alias; let __terrane_read_guard_88 = __terrane_owner_87
            .lock().expect("shared reference lock poisoned"); let __terrane_index_89 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            82 /* terrane-site: src/main.trn:143:58-143:72 */); let
            __terrane_index_place_90 = __terrane_raised(__terrane_read_guard_88.items
            .get(__terrane_index_89).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_89)),
            82 /* terrane-site: src/main.trn:143:58-143:72 */); let
            __terrane_snapshot_91 = (* &* __terrane_index_place_90).clone();
            __terrane_snapshot_91 }; let __terrane_native_lender_98 = { let
            __terrane_owner_93 = &alias; let __terrane_read_guard_94 = __terrane_owner_93
            .lock().expect("shared reference lock poisoned"); let __terrane_index_95 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            83 /* terrane-site: src/main.trn:143:74-143:88 */); let
            __terrane_index_place_96 = __terrane_raised(__terrane_read_guard_94.items
            .get(__terrane_index_95).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_95)),
            83 /* terrane-site: src/main.trn:143:74-143:88 */); let
            __terrane_snapshot_97 = (* &* __terrane_index_place_96).clone();
            __terrane_snapshot_97 };
            __terrane_raised(join_four(&__terrane_native_lender_80,
            &__terrane_native_lender_86, &__terrane_native_lender_92,
            &__terrane_native_lender_98), 84 /* terrane-site: src/main.trn:143:13-143:88 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_lender_104
            = { let __terrane_owner_99 = &shared; let __terrane_read_guard_100 =
            __terrane_owner_99.lock().expect("shared reference lock poisoned"); let
            __terrane_index_101 =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            85 /* terrane-site: src/main.trn:144:24-144:39 */); let
            __terrane_index_place_102 = __terrane_raised(__terrane_read_guard_100.items
            .get(__terrane_index_101).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_101)),
            85 /* terrane-site: src/main.trn:144:24-144:39 */); let
            __terrane_snapshot_103 = (* &* __terrane_index_place_102).clone();
            __terrane_snapshot_103 }; let __terrane_index_105 =
            __terrane_raised(terrane_collection_support::index_from_int(&{ let
            __terrane_snapshot = shared.lock().expect("shared reference lock poisoned").n
            .clone(); __terrane_snapshot }), 86 /* terrane-site: src/main.trn:144:41-144:57 */); let __terrane_index_place_106 =
            __terrane_raised(values.get(__terrane_index_105).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_index_105)),
            86 /* terrane-site: src/main.trn:144:41-144:57 */); let
            __terrane_native_reference_0 = &* __terrane_index_place_106;
            __terrane_raised(join_text(&__terrane_native_lender_104,
            __terrane_native_reference_0), 87 /* terrane-site: src/main.trn:144:13-144:57 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_await({ let
            __terrane_shared_call_handle = shared.clone();
            Holder::__terrane_shared_async_joined_read(__terrane_shared_call_handle) }).
            await)
        );
        original = terrane_collection_support::List::<
            String,
        >::new(vec![String::from("one"), String::from("two")]);
        updated_list = original.clone();
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_vector((&original)
            .as_vec(), (&updated_list).as_vec()), 88 /* terrane-site: src/main.trn:148:13-148:48 */))
        );
        {
            let __terrane_shared_argument_0 = (&mut updated_list).make_unique();
            __terrane_raised(
                copy_first((&original).as_vec(), __terrane_shared_argument_0),
                89 /* terrane-site: src/main.trn:149:5-149:39 */,
            )
        };
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_vector((&original)
            .as_vec(), (&updated_list).as_vec()), 90 /* terrane-site: src/main.trn:150:13-150:48 */))
        );
        {
            let __terrane_conversion_input_1 = String::from("new");
            let __terrane_shared_argument_0 = (&mut updated_list).make_unique();
            __terrane_raised(
                replace_first(__terrane_shared_argument_0, __terrane_conversion_input_1),
                91 /* terrane-site: src/main.trn:151:5-151:54 */,
            )
        };
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(same_vector((&original)
            .as_vec(), (&updated_list).as_vec()), 92 /* terrane-site: src/main.trn:152:13-152:48 */))
        );
        println!(
            "{}{}{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            93 /* terrane-site: src/main.trn:153:21-153:22 */);
            __terrane_raised(original.get_or_error(__terrane_index),
            94 /* terrane-site: src/main.trn:153:12-153:23 */) }), String::from(" "),
            terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            95 /* terrane-site: src/main.trn:153:43-153:44 */);
            __terrane_raised(updated_list.get_or_error(__terrane_index),
            96 /* terrane-site: src/main.trn:153:30-153:45 */) })
        );
        unique_address = __terrane_raised(
            sequence_address((&updated_list).as_vec()),
            97 /* terrane-site: src/main.trn:154:22-154:52 */,
        );
        {
            let __terrane_shared_argument_0 = (&mut updated_list).make_unique();
            __terrane_raised(
                swap_pair(__terrane_shared_argument_0),
                98 /* terrane-site: src/main.trn:155:5-155:28 */,
            )
        };
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&(__terrane_raised(sequence_address((&updated_list)
            .as_vec()), 99 /* terrane-site: src/main.trn:156:13-156:43 */) ==
            unique_address))
        );
        println!(
            "{}{}{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            100 /* terrane-site: src/main.trn:157:25-157:26 */);
            __terrane_raised(updated_list.get_or_error(__terrane_index),
            101 /* terrane-site: src/main.trn:157:12-157:27 */) }), String::from(" "),
            terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            102 /* terrane-site: src/main.trn:157:47-157:48 */);
            __terrane_raised(updated_list.get_or_error(__terrane_index),
            103 /* terrane-site: src/main.trn:157:34-157:49 */) })
        );
        forward_write(&mut updated_list);
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            104 /* terrane-site: src/main.trn:159:25-159:26 */);
            __terrane_raised(updated_list.get_or_error(__terrane_index),
            105 /* terrane-site: src/main.trn:159:12-159:27 */) })
        );
        {
            let __terrane_shared_argument_0 = (&mut updated_list).make_unique();
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let _ = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok({
                                    let _ = (&native).set_first(__terrane_shared_argument_0);
                                })
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "native-read-witness",
                                        "witness::Record::set_first",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(())
                    }
                }(),
                106 /* terrane-site: src/main.trn:160:5-160:35 */,
            )
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            107 /* terrane-site: src/main.trn:161:25-161:26 */);
            __terrane_raised(updated_list.get_or_error(__terrane_index),
            108 /* terrane-site: src/main.trn:161:12-161:27 */) })
        );
        write_list = std::sync::Arc::new(move |
            argument_0: &mut terrane_collection_support::List<String>,
            argument_1: String|
        __terrane_raised(
            replace_first(argument_0.make_unique(), argument_1),
            109 /* terrane-site: src/main.trn:162:18-162:31 */,
        ));
        write_list(&mut updated_list, String::from("callable"));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            110 /* terrane-site: src/main.trn:164:25-164:26 */);
            __terrane_raised(updated_list.get_or_error(__terrane_index),
            111 /* terrane-site: src/main.trn:164:12-164:27 */) })
        );
        {
            let __terrane_shared_argument_0 = (&mut updated_list).make_unique();
            let __terrane_conversion_input_1 = String::from("interface");
            (&erased).replace(__terrane_shared_argument_0, __terrane_conversion_input_1)
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            112 /* terrane-site: src/main.trn:166:25-166:26 */);
            __terrane_raised(updated_list.get_or_error(__terrane_index),
            113 /* terrane-site: src/main.trn:166:12-166:27 */) })
        );
        write_interface = {
            let receiver = erased;
            std::sync::Arc::new(move |
                argument_0: &mut terrane_collection_support::List<String>,
                argument_1: String|
            receiver.replace(argument_0.make_unique(), argument_1))
        };
        write_interface(&mut updated_list, String::from("bound"));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            114 /* terrane-site: src/main.trn:169:25-169:26 */);
            __terrane_raised(updated_list.get_or_error(__terrane_index),
            115 /* terrane-site: src/main.trn:169:12-169:27 */) })
        );
        __terrane_traced(
            __terrane_await({
                    let __terrane_shared_argument_0 = (&mut updated_list).make_unique();
                    let __terrane_shared_argument_1 = String::from("awaited");
                    {
                        let __terrane_future = replace_after_yield(
                            __terrane_shared_argument_0,
                            __terrane_shared_argument_1,
                        );
                        async move {
                            __terrane_raised_err(
                                __terrane_future.await,
                                116 /* terrane-site: src/main.trn:170:11-170:55 */,
                            )
                        }
                    }
                })
                .await,
            116 /* terrane-site: src/main.trn:170:11-170:55 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            117 /* terrane-site: src/main.trn:171:25-171:26 */);
            __terrane_raised(updated_list.get_or_error(__terrane_index),
            118 /* terrane-site: src/main.trn:171:12-171:27 */) })
        );
        frozen = updated_list.clone();
        let __terrane_completion_0: TerraneCompletion<()> = (|| {
            let __terrane_try_0: TerraneCompletion<()> = (|| {
                {
                    let __terrane_shared_argument_0 = (&mut updated_list).make_unique();
                    __terrane_raised_completion!(
                        append_failure(__terrane_shared_argument_0),
                        119 /* terrane-site: src/main.trn:174:9-174:37 */
                    )
                };
                TerraneCompletion::Normal
            })();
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
                        println!(
                            "{}{}{}",
                            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(frozen
                            .length())), String::from(" "),
                            terrane_scalar_support::scalar_text(&{ let __terrane_index =
                            __terrane_raised_completion!(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(2_i128)),
                            120 /* terrane-site: src/main.trn:176:49-176:50 */);
                            __terrane_raised_completion!(updated_list
                            .get_or_error(__terrane_index), 121 /* terrane-site: src/main.trn:176:36-176:51 */) })
                        );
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
        println!(
            "{}", terrane_scalar_support::scalar_text(&({ let
            __terrane_conversion_input_0 = original.clone();
            __terrane_raised(take_vector(__terrane_conversion_input_0),
            122 /* terrane-site: src/main.trn:177:13-177:34 */) } ==
            __terrane_raised(sequence_address((&original).as_vec()),
            123 /* terrane-site: src/main.trn:177:40-177:66 */)))
        );
        owned = terrane_collection_support::List::<
            String,
        >::new(vec![String::from("last use")]);
        owned_address = __terrane_raised(
            sequence_address((&owned).as_vec()),
            124 /* terrane-site: src/main.trn:179:21-179:44 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&({ let
            __terrane_conversion_input_0 = owned;
            __terrane_raised(take_vector(__terrane_conversion_input_0),
            125 /* terrane-site: src/main.trn:180:13-180:31 */) } == owned_address))
        );
        {
            let __terrane_shared_argument_0 = &mut native.texts;
            let __terrane_conversion_input_1 = String::from("native field");
            __terrane_raised(
                replace_first(__terrane_shared_argument_0, __terrane_conversion_input_1),
                126 /* terrane-site: src/main.trn:181:5-181:48 */,
            )
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_owner_108
            = terrane_collection_support::List::new((&native.texts).iter().map(|
            __terrane_field_item | (* __terrane_field_item).clone()).collect()); { let
            __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            127 /* terrane-site: src/main.trn:182:25-182:26 */);
            __terrane_raised(__terrane_receiver_owner_108.get_or_error(__terrane_index),
            128 /* terrane-site: src/main.trn:182:12-182:27 */) } })
        );
        {
            let __terrane_shared_argument_0 = {
                let __terrane_index = __terrane_raised(
                    terrane_collection_support::index_from_int(
                        &terrane_int_support::Int::from(0_i128),
                    ),
                    129 /* terrane-site: src/main.trn:183:20-183:29 */,
                );
                __terrane_raised(
                    nested
                        .get_mut(__terrane_index)
                        .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                            __terrane_index,
                        )),
                    129 /* terrane-site: src/main.trn:183:20-183:29 */,
                )
            }
                .make_unique();
            let __terrane_conversion_input_1 = String::from("nested write");
            __terrane_raised(
                replace_first(__terrane_shared_argument_0, __terrane_conversion_input_1),
                130 /* terrane-site: src/main.trn:183:5-183:45 */,
            )
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_index_109
            =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            131 /* terrane-site: src/main.trn:184:12-184:21 */);
            __terrane_raised(((__terrane_receiver_index_109 as i128) < nested.length())
            .then_some(()).ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_109)),
            131 /* terrane-site: src/main.trn:184:12-184:21 */); { let __terrane_index
            =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            132 /* terrane-site: src/main.trn:184:22-184:23 */);
            __terrane_raised(__terrane_raised(nested.get(__terrane_receiver_index_109)
            .ok_or_else(| |
            terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_109)),
            131 /* terrane-site: src/main.trn:184:12-184:21 */)
            .get_or_error(__terrane_index), 133 /* terrane-site: src/main.trn:184:12-184:24 */) } })
        );
        {
            let __terrane_shared_argument_0 = &mut data;
            __terrane_raised(
                append_byte(__terrane_shared_argument_0),
                134 /* terrane-site: src/main.trn:185:5-185:22 */,
            )
        };
        println!("{}", terrane_scalar_support::scalar_text(&(data.len() as i128)));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_shared_argument_0
            = &mut data; __terrane_raised(reset_byte(__terrane_shared_argument_0),
            135 /* terrane-site: src/main.trn:187:13-187:29 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_loan_110 =
            &traced(String::from("a")); let __terrane_shared_argument_0 =
            __terrane_native_loan_110.as_vec(); let __terrane_conversion_input_1 =
            traced(String::from("b")); let __terrane_native_loan_111 =
            &traced(String::from("c")); let __terrane_shared_argument_1 =
            __terrane_native_loan_111.as_vec();
            __terrane_raised(join_sequences(__terrane_shared_argument_1,
            __terrane_conversion_input_1, __terrane_shared_argument_0),
            136 /* terrane-site: src/main.trn:188:13-188:97 */) })
        );
        wide = 256;
        let __terrane_completion_1: TerraneCompletion<()> = (|| {
            let __terrane_try_1: TerraneCompletion<()> = (|| {
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_native_loan_112 = &traced(String::from("first")); let
                    __terrane_conversion_input_1 = terrane_int_support::Int::from(wide as
                    i128); let __terrane_checked_native_input_1 =
                    __terrane_raised_completion!(| | -> Result < _, crate
                    ::TerraneForeignError > { Ok(terrane_int_support::coerce:: < u8 >
                    (&__terrane_conversion_input_1).map_err(| error | crate
                    ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
                    ::TERRANE_NO_SITE))) ?) } (), 137 /* terrane-site: src/main.trn:191:57-191:61 */); let __terrane_native_loan_113 =
                    &traced(String::from("last")); __terrane_raised_completion!(| | ->
                    Result < _, crate ::TerraneForeignError > { { let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok((&native)
                    .read_checked(__terrane_native_loan_112.as_vec(),
                    __terrane_checked_native_input_1, __terrane_native_loan_113
                    .as_vec())) })) { Ok(result) => result ?, Err(payload) => return
                    Err(crate ::__terrane_dependency_panic(payload,
                    "native-read-witness", "witness::Record::read_checked")) }; Ok:: < _,
                    crate ::TerraneForeignError > (value) } } (), 138 /* terrane-site: src/main.trn:191:17-191:79 */) })
                );
                TerraneCompletion::Normal
            })();
            match __terrane_try_1 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_1) => {
                    let mut __terrane_handled_1 = false;
                    if !__terrane_handled_1
                        && __terrane_error_1.kind
                            == TerraneErrorKind::IntegerConversionOverflow
                    {
                        __terrane_handled_1 = true;
                        println!("{}", String::from("overflow"));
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
        tokens = __terrane_raised(
            tickets(),
            139 /* terrane-site: src/main.trn:194:14-194:22 */,
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(check_tickets((&tokens)
            .as_vec()), 140 /* terrane-site: src/main.trn:195:13-195:34 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_shared_argument_0 = (&tokens).as_vec(); { let __terrane_future
            = check_after_yield(__terrane_shared_argument_0); async move {
            __terrane_raised_err(__terrane_future. await, 141 /* terrane-site: src/main.trn:196:18-196:43 */) } } }). await, 141 /* terrane-site: src/main.trn:196:18-196:43 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_native_future_argument_0 = (&tokens).as_vec(); let
            __terrane_native_lender_116 = { let __terrane_owner_114 = &shared; let
            __terrane_snapshot_115 = (* &__terrane_owner_114.lock()
            .expect("shared reference lock poisoned").text).clone();
            __terrane_snapshot_115 }; async move { let __terrane_future =
            check_both_after_yield(__terrane_native_future_argument_0,
            &__terrane_native_lender_116); __terrane_raised_err(__terrane_future. await,
            142 /* terrane-site: src/main.trn:197:18-197:61 */) } }). await,
            142 /* terrane-site: src/main.trn:197:18-197:61 */))
        );
        {
            let __terrane_shared_argument_0 = (&mut tokens).make_unique_storage();
            __terrane_raised(
                add_ticket(__terrane_shared_argument_0),
                143 /* terrane-site: src/main.trn:198:5-198:23 */,
            )
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = tokens; __terrane_raised(take_tickets(__terrane_conversion_input_0),
            144 /* terrane-site: src/main.trn:199:13-199:33 */) })
        );
        retained_tokens = __terrane_raised(
            tickets(),
            145 /* terrane-site: src/main.trn:200:23-200:31 */,
        );
        pending_tickets = {
            let __terrane_native_lender_117 = retained_tokens;
            async move {
                let __terrane_future = check_after_yield(
                    (&__terrane_native_lender_117).as_vec(),
                );
                __terrane_raised_err(
                    __terrane_future.await,
                    146 /* terrane-site: src/main.trn:201:23-201:57 */,
                )
            }
        };
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await(pending_tickets)
            . await, 147 /* terrane-site: src/main.trn:202:18-202:33 */))
        );
    });
}
