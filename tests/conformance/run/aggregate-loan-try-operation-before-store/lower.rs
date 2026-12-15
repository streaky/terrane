// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct Holder<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub items: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<TerraneType54>>,
    >,
}
impl<TerraneType54> Holder<TerraneType54> {
    pub fn terrane_construct() -> Self {
        Self {
            __terrane_phantom: std::marker::PhantomData,
            items: terrane_collection_support::List::<
                std::sync::Arc<TerraneSharedCell<TerraneType54>>,
            >::new(Vec::new()),
        }
    }
    pub fn remember(&mut self, value: std::sync::Arc<TerraneSharedCell<TerraneType54>>) {
        {
            let __terrane_collection_argument_0 = value.clone();
            self.items.append(__terrane_collection_argument_0);
        };
    }
}
#[derive(Clone)]
pub struct Broken {}
impl Broken {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn to_string(&self) -> Result<String, TerraneError> {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,
                0 /* terrane-site: case.trn:15:9-15:29 */,
            ),
        );
    }
}
fn fail_string(
    __trn_5f76616c7565: terrane_int_support::Int,
) -> Result<String, TerraneError> {
    let _ = &__trn_5f76616c7565;
    return Err(
        TerraneError::raised(
            TerraneErrorKind::CoercionError,
            1 /* terrane-site: case.trn:18:5-18:25 */,
        ),
    );
}
fn fail_int(
    __trn_5f76616c7565: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    let _ = &__trn_5f76616c7565;
    return Err(
        TerraneError::raised(
            TerraneErrorKind::CoercionError,
            2 /* terrane-site: case.trn:21:5-21:25 */,
        ),
    );
}
fn tiny(__trn_5f76616c7565: i16) -> i8 {
    let _ = &__trn_5f76616c7565;
    return 7;
}
fn increment(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return &value + &terrane_int_support::Int::from(1_i128);
}
fn trial(operation: terrane_int_support::Int) {
    let mut source: Option<String> = None;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let mut numbers: terrane_collection_support::List<terrane_int_support::Int>;
    let mut lookup: terrane_collection_support::Map<String, terrane_int_support::Int>;
    let wide: i16;
    let mut result: Option<terrane_collection_support::List<terrane_int_support::Int>> = None;
    let mut object: Option<Broken> = None;
    let mut narrow: Option<i8> = None;
    let mut widened: Option<i32> = None;
    let mut checked: Option<Option<i8>> = None;
    let mut moved: Option<String> = None;
    let _ = source.insert(String::from("caught"));
    loan = source.as_ref().expect("flow-proven available binding");
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    numbers = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(0_i128)]);
    lookup = terrane_collection_support::Map::<
        String,
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_collection_support::Entry::new(String::from("first"),
            terrane_int_support::Int::from(1_i128))
        ],
    );
    wide = 1024;
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        '__terrane_pending_continue_0: {
            '__terrane_pending_break_0: {
                let __terrane_pending_value: () = '__terrane_pending_return_0: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                        '__terrane_normal_0: {
                            let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                                if operation == terrane_int_support::Int::from(1_i128) {
                                    {
                                        let __terrane_collection_argument_0 = match terrane_collection_support::index_from_int(
                                            &terrane_int_support::Int::from(3_i128),
                                        ) {
                                            Ok(value) => value,
                                            Err(error) => {
                                                break '__terrane_catch_0 __terrane_fresh_error(
                                                    error,
                                                    3 /* terrane-site: case.trn:40:13-40:30 */,
                                                );
                                            }
                                        };
                                        let __terrane_collection_argument_1 = terrane_int_support::Int::from(
                                            1_i128,
                                        );
                                        match numbers
                                            .set(
                                                __terrane_collection_argument_0,
                                                __terrane_collection_argument_1,
                                            )
                                        {
                                            Ok(value) => value,
                                            Err(error) => {
                                                break '__terrane_catch_0 __terrane_fresh_error(
                                                    error,
                                                    3 /* terrane-site: case.trn:40:13-40:30 */,
                                                );
                                            }
                                        };
                                    };
                                }
                                if operation == terrane_int_support::Int::from(2_i128) {
                                    {
                                        let __terrane_index = match terrane_collection_support::index_from_int(
                                            &terrane_int_support::Int::from(3_i128),
                                        ) {
                                            Ok(value) => value,
                                            Err(error) => {
                                                break '__terrane_catch_0 __terrane_fresh_error(
                                                    error,
                                                    4 /* terrane-site: case.trn:42:13-42:29 */,
                                                );
                                            }
                                        };
                                        let __terrane_value = terrane_int_support::Int::from(
                                            1_i128,
                                        );
                                        let _ = match numbers.set(__terrane_index, __terrane_value)
                                        {
                                            Ok(value) => value,
                                            Err(error) => {
                                                break '__terrane_catch_0 __terrane_fresh_error(
                                                    error,
                                                    4 /* terrane-site: case.trn:42:13-42:29 */,
                                                );
                                            }
                                        };
                                    }
                                }
                                if operation == terrane_int_support::Int::from(3_i128) {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&{ let
                                        source_value = wide; match i8::try_from(source_value)
                                        .map_err(| _ |
                                        terrane_int_support::ArithmeticError::conversion_overflow(&source_value,
                                        "int16", "int8",
                                        "the value is outside the destination range")) { Ok(value)
                                        => value, Err(error) => { break '__terrane_catch_0
                                        __terrane_fresh_error(error, 5 /* terrane-site: case.trn:44:21-44:25 */); } } })
                                    );
                                }
                                if operation == terrane_int_support::Int::from(4_i128) {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&match
                                        std::sync::Arc::new(fail_string)
                                        (terrane_int_support::Int::from(7_i128)) { Ok(value) =>
                                        value, Err(error) => { break '__terrane_catch_0
                                        __terrane_trace_error(error, 6 /* terrane-site: case.trn:46:21-46:29 */); } })
                                    );
                                }
                                if operation == terrane_int_support::Int::from(5_i128) {
                                    let _ = result
                                        .insert({
                                            let __terrane_pipeline_source = &numbers;
                                            let __terrane_pipeline_callback_1 = fail_int;
                                            let mut __terrane_pipeline_output: Vec<
                                                terrane_int_support::Int,
                                            > = Vec::with_capacity(
                                                __terrane_pipeline_source.as_slice().len(),
                                            );
                                            for __terrane_pipeline_item in __terrane_pipeline_source
                                                .as_slice()
                                            {
                                                {
                                                    let __terrane_pipeline_mapped_1 = match __terrane_pipeline_callback_1(
                                                        (*__terrane_pipeline_item).clone(),
                                                    ) {
                                                        Ok(value) => value,
                                                        Err(error) => {
                                                            break '__terrane_catch_0 __terrane_trace_error(
                                                                error,
                                                                7 /* terrane-site: case.trn:48:47-50:1 */,
                                                            );
                                                        }
                                                    };
                                                    __terrane_pipeline_output.push(__terrane_pipeline_mapped_1);
                                                }
                                            }
                                            terrane_collection_support::List::new(
                                                __terrane_pipeline_output,
                                            )
                                        });
                                    println!(
                                        "{}",
                                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(result
                                        .as_ref().expect("flow-proven available binding").length()))
                                    );
                                }
                                if operation == terrane_int_support::Int::from(6_i128) {
                                    let _ = object.insert(Broken::terrane_construct());
                                    println!(
                                        "{}", match object.as_ref()
                                        .expect("flow-proven available binding").to_string() {
                                        Ok(value) => value, Err(error) => { break '__terrane_catch_0
                                        __terrane_trace_error(error, 8 /* terrane-site: case.trn:54:20-54:26 */); } }
                                    );
                                }
                                if operation == terrane_int_support::Int::from(7_i128) {
                                    let _ = narrow
                                        .insert({
                                            let source_value = wide;
                                            match i8::try_from(source_value)
                                                .map_err(|_| terrane_int_support::ArithmeticError::conversion_overflow(
                                                    &source_value,
                                                    "int16",
                                                    "int8",
                                                    "the value is outside the destination range",
                                                ))
                                            {
                                                Ok(value) => value,
                                                Err(error) => {
                                                    break '__terrane_catch_0 __terrane_fresh_error(
                                                        error,
                                                        9 /* terrane-site: case.trn:56:27-56:31 */,
                                                    );
                                                }
                                            }
                                        });
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&narrow.as_ref()
                                        .expect("flow-proven available binding"))
                                    );
                                }
                                {
                                    let __terrane_shared_argument_0 = handle.clone();
                                    owned.remember(__terrane_shared_argument_0)
                                };
                                {
                                    let __terrane_key = String::from("second");
                                    let __terrane_value = terrane_int_support::Int::from(
                                        2_i128,
                                    );
                                    lookup.set(__terrane_key, __terrane_value);
                                }
                                let _ = widened.insert(wide as i32);
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&widened.as_ref()
                                    .expect("flow-proven available binding"))
                                );
                                println!(
                                    "{}",
                                    terrane_scalar_support::scalar_text(&std::sync::Arc::new(tiny)
                                    (wide))
                                );
                                let _ = checked
                                    .insert(terrane_int_support::checked_coerce::<i8>(&wide));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&checked.as_ref()
                                    .expect("flow-proven available binding").is_none())
                                );
                                let _ = result
                                    .insert({
                                        let __terrane_pipeline_source = &numbers;
                                        let __terrane_pipeline_callback_1 = increment;
                                        let mut __terrane_pipeline_output: Vec<
                                            terrane_int_support::Int,
                                        > = Vec::with_capacity(
                                            __terrane_pipeline_source.as_slice().len(),
                                        );
                                        for __terrane_pipeline_item in __terrane_pipeline_source
                                            .as_slice()
                                        {
                                            {
                                                let __terrane_pipeline_mapped_1 = __terrane_pipeline_callback_1(
                                                    (*__terrane_pipeline_item).clone(),
                                                );
                                                __terrane_pipeline_output.push(__terrane_pipeline_mapped_1);
                                            }
                                        }
                                        terrane_collection_support::List::new(
                                            __terrane_pipeline_output,
                                        )
                                    });
                                println!(
                                    "{}",
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(result
                                    .as_ref().expect("flow-proven available binding").length()))
                                );
                                break '__terrane_normal_0;
                            };
                            {
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&operation)
                                );
                                let _ = moved
                                    .insert(source.take().expect("flow-proven availability"));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                    .expect("flow-proven available binding"))
                                );
                                break '__terrane_pending_return_0 ();
                            }
                        }
                        break '__terrane_after_0;
                    };
                };
                return __terrane_pending_value;
            };
        };
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_key =
        &String::from("second"); __terrane_raised(lookup.get_or_error(__terrane_key),
        10 /* terrane-site: case.trn:75:12-75:28 */) })
    );
}
fn main() {
    trial(terrane_int_support::Int::from(1_i128));
    trial(terrane_int_support::Int::from(2_i128));
    trial(terrane_int_support::Int::from(3_i128));
    trial(terrane_int_support::Int::from(4_i128));
    trial(terrane_int_support::Int::from(5_i128));
    trial(terrane_int_support::Int::from(6_i128));
    trial(terrane_int_support::Int::from(7_i128));
    trial(terrane_int_support::Int::from(0_i128));
}
