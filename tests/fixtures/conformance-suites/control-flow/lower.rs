// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: tests/integration/adaptive-integer-interrupted-reset/case.trn
// Namespace: adaptive-integer-interrupted-reset
#[derive(Clone)]
pub struct TerraneNsAdaptiveIntegerInterruptedResetHolderIdentity2F61646170746976652D696E74656765722D696E7465727275707465642D726573657400686F6C646572<
    TerraneType54,
> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub items: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<TerraneType54>>,
    >,
}
impl<
    TerraneType54,
> TerraneNsAdaptiveIntegerInterruptedResetHolderIdentity2F61646170746976652D696E74656765722D696E7465727275707465642D726573657400686F6C646572<
    TerraneType54,
> {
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
fn test_scenario_terrane_adaptive_integer_interrupted_reset() {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: TerraneNsAdaptiveIntegerInterruptedResetHolderIdentity2F61646170746976652D696E74656765722D696E7465727275707465642D726573657400686F6C646572<
        terrane_collection_support::List<&String>,
    >;
    let value: i64;
    let mut count: Option<u8> = None;
    let mut far: Option<u128> = None;
    source = String::from("retained");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = TerraneNsAdaptiveIntegerInterruptedResetHolderIdentity2F61646170746976652D696E74656765722D696E7465727275707465642D726573657400686F6C646572::<
        terrane_collection_support::List<&String>,
    >::terrane_construct();
    value = 9;
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        '__terrane_pending_continue_0: {
            '__terrane_pending_break_0: {
                let __terrane_pending_value: () = '__terrane_pending_return_0: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                        '__terrane_normal_0: {
                            let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                                owned = {
                                    let __terrane_empty = owned;
                                    let mut owned = TerraneNsAdaptiveIntegerInterruptedResetHolderIdentity2F61646170746976652D696E74656765722D696E7465727275707465642D726573657400686F6C646572::<
                                        terrane_collection_support::List<&String>,
                                    >::terrane_construct();
                                    {
                                        let __terrane_shared_argument_0 = handle.clone();
                                        owned.remember(__terrane_shared_argument_0)
                                    };
                                    let _ = count.insert(3);
                                    println!(
                                        "{}",
                                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(1_i128)
                                        .shift_left(&terrane_int_support::Int::from(* count.as_ref()
                                        .expect("flow-proven available binding") as i128))
                                        .expect("proved infallible integer arithmetic"))
                                    );
                                    println!(
                                        "{}",
                                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(value
                                        as i128).shift_left(&terrane_int_support::Int::from(* count
                                        .as_ref().expect("flow-proven available binding") as i128))
                                        .expect("proved infallible integer arithmetic"))
                                    );
                                    let _ = far.insert(340282366920938463463374607431768211455);
                                    println!(
                                        "{}",
                                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(value
                                        as i128).shift_right(&terrane_int_support::adaptive(&* far
                                        .as_ref().expect("flow-proven available binding")))
                                        .expect("proved infallible integer arithmetic"))
                                    );
                                    println!(
                                        "{}",
                                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(value
                                        as i128).shift_right(&terrane_int_support::adaptive(&* far
                                        .as_ref().expect("flow-proven available binding")))
                                        .expect("proved infallible integer arithmetic"))
                                    );
                                    println!(
                                        "{}",
                                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(value
                                        as i128).shift_left(&terrane_int_support::Int::from(1_i128))
                                        .expect("proved infallible integer arithmetic"))
                                    );
                                    println!(
                                        "{}",
                                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(value
                                        as i128)
                                        .euclidean_div(&terrane_int_support::Int::from(2_i128))
                                        .expect("proved infallible integer arithmetic"))
                                    );
                                    println!(
                                        "{}",
                                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(value
                                        as i128).modulo(&terrane_int_support::Int::from(- 2_i128))
                                        .expect("proved infallible integer arithmetic"))
                                    );
                                    drop(owned);
                                    __terrane_empty
                                };
                                break '__terrane_normal_0;
                            };
                            {
                                println!(
                                    "{}{}", String::from("before reset "),
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                                    .items.length()))
                                );
                                break '__terrane_normal_0;
                            }
                        }
                        println!(
                            "{}{}", String::from("final "),
                            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                            .items.length()))
                        );
                        break '__terrane_after_0;
                    };
                };
            };
        };
    }
}
// Source: tests/integration/aggregate-loan-try-builtin-interruption/case.trn
// Namespace: aggregate-loan-try-builtin-interruption
#[derive(Clone)]
pub struct TerraneNsAggregateLoanTryBuiltinInterruptionHolderIdentity2F6167677265676174652D6C6F616E2D7472792D6275696C74696E2D696E74657272757074696F6E00686F6C646572<
    TerraneType54,
> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub items: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<TerraneType54>>,
    >,
}
impl<
    TerraneType54,
> TerraneNsAggregateLoanTryBuiltinInterruptionHolderIdentity2F6167677265676174652D6C6F616E2D7472792D6275696C74696E2D696E74657272757074696F6E00686F6C646572<
    TerraneType54,
> {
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
fn parser(value: String) -> Result<terrane_int_support::Int, TerraneError> {
    println!("{}", terrane_scalar_support::scalar_text(&value));
    return Err(
        TerraneError::raised(
            TerraneErrorKind::CoercionError,

                0 /* terrane-site: tests/integration/aggregate-loan-try-builtin-interruption/case.trn:14:5-14:25 */,
        ),
    );
}
fn interrupted_reset(operation: terrane_int_support::Int) {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: TerraneNsAggregateLoanTryBuiltinInterruptionHolderIdentity2F6167677265676174652D6C6F616E2D7472792D6275696C74696E2D696E74657272757074696F6E00686F6C646572<
        terrane_collection_support::List<&String>,
    >;
    let numbers: terrane_collection_support::List<terrane_int_support::Int>;
    let pair: terrane_collection_support::Tuple<terrane_int_support::Int>;
    let counts: terrane_collection_support::Map<String, terrane_int_support::Int>;
    let text: String;
    let number: i64;
    source = String::from("retained");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = TerraneNsAggregateLoanTryBuiltinInterruptionHolderIdentity2F6167677265676174652D6C6F616E2D7472792D6275696C74696E2D696E74657272757074696F6E00686F6C646572::<
        terrane_collection_support::List<&String>,
    >::terrane_construct();
    numbers = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(0_i128)]);
    pair = terrane_collection_support::Tuple::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(1_i128),
            terrane_int_support::Int::from(2_i128)
        ],
    );
    counts = terrane_collection_support::Map::<
        String,
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_collection_support::Entry::new(String::from("present"),
            terrane_int_support::Int::from(1_i128))
        ],
    );
    text = String::from("x");
    number = 3;
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        '__terrane_pending_continue_0: {
            '__terrane_pending_break_0: {
                let __terrane_pending_value: () = '__terrane_pending_return_0: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                        '__terrane_normal_0: {
                            let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                                {
                                    let __terrane_shared_argument_0 = handle.clone();
                                    owned.remember(__terrane_shared_argument_0)
                                };
                                if operation == terrane_int_support::Int::from(0_i128) {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&match
                                        terrane_int_support::parse_radix(&text, &16) { Ok(value) =>
                                        value, Err(error) => { break '__terrane_catch_0
                                        __terrane_fresh_error(error, 1 /* terrane-site: tests/integration/aggregate-loan-try-builtin-interruption/case.trn:30:21-30:35 */);
                                        } })
                                    );
                                }
                                if operation == terrane_int_support::Int::from(1_i128) {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&match
                                        parser(text) { Ok(value) => value, Err(error) => { break
                                        '__terrane_catch_0 __terrane_trace_error(error,
                                        2 /* terrane-site: tests/integration/aggregate-loan-try-builtin-interruption/case.trn:32:21-32:39 */);
                                        } })
                                    );
                                }
                                if operation == terrane_int_support::Int::from(2_i128) {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&{ let
                                        __terrane_result = { let __terrane_index = match
                                        terrane_collection_support::index_from_int(&terrane_int_support::Int::from(9_i128))
                                        { Ok(value) => value, Err(error) => { break
                                        '__terrane_catch_0 __terrane_fresh_error(error,
                                        3 /* terrane-site: tests/integration/aggregate-loan-try-builtin-interruption/case.trn:34:21-34:35 */);
                                        } }; match numbers.get_or_error(__terrane_index) { Ok(value)
                                        => value, Err(error) => { break '__terrane_catch_0
                                        __terrane_fresh_error(error, 3 /* terrane-site: tests/integration/aggregate-loan-try-builtin-interruption/case.trn:34:21-34:35 */);
                                        } } }; __terrane_result })
                                    );
                                }
                                if operation == terrane_int_support::Int::from(3_i128) {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&{ let
                                        __terrane_result = { let __terrane_index = match
                                        terrane_collection_support::index_from_int(&terrane_int_support::Int::from(9_i128))
                                        { Ok(value) => value, Err(error) => { break
                                        '__terrane_catch_0 __terrane_fresh_error(error,
                                        4 /* terrane-site: tests/integration/aggregate-loan-try-builtin-interruption/case.trn:36:21-36:32 */);
                                        } }; match pair.get_or_error(__terrane_index) { Ok(value) =>
                                        value, Err(error) => { break '__terrane_catch_0
                                        __terrane_fresh_error(error, 4 /* terrane-site: tests/integration/aggregate-loan-try-builtin-interruption/case.trn:36:21-36:32 */);
                                        } } }; __terrane_result })
                                    );
                                }
                                if operation == terrane_int_support::Int::from(4_i128) {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&{ let
                                        __terrane_result = { let __terrane_key =
                                        &String::from("absent"); match counts
                                        .get_or_error(__terrane_key) { Ok(value) => value,
                                        Err(error) => { break '__terrane_catch_0
                                        __terrane_fresh_error(error, 5 /* terrane-site: tests/integration/aggregate-loan-try-builtin-interruption/case.trn:38:21-38:41 */);
                                        } } }; __terrane_result })
                                    );
                                }
                                if operation == terrane_int_support::Int::from(5_i128) {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&match
                                        terrane_int_support::format_radix(&number, &1) { Ok(value)
                                        => value, Err(error) => { break '__terrane_catch_0
                                        __terrane_fresh_error(error, 6 /* terrane-site: tests/integration/aggregate-loan-try-builtin-interruption/case.trn:40:21-40:36 */);
                                        } })
                                    );
                                }
                                owned = TerraneNsAggregateLoanTryBuiltinInterruptionHolderIdentity2F6167677265676174652D6C6F616E2D7472792D6275696C74696E2D696E74657272757074696F6E00686F6C646572::<
                                    terrane_collection_support::List<&String>,
                                >::terrane_construct();
                                break '__terrane_normal_0;
                            };
                            {
                                println!(
                                    "{}{}", String::from("before reset "),
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                                    .items.length()))
                                );
                                break '__terrane_normal_0;
                            }
                        }
                        println!(
                            "{}{}", String::from("final "),
                            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                            .items.length()))
                        );
                        break '__terrane_after_0;
                    };
                };
            };
        };
    }
}
fn test_scenario_terrane_aggregate_loan_try_builtin_interruption() {
    let mut operation: terrane_int_support::Int;
    operation = terrane_int_support::Int::from(0_i128);
    '__terrane_break_0: while operation < terrane_int_support::Int::from(7_i128) {
        '__terrane_continue_0: {
            interrupted_reset(operation.clone());
        }
        operation = &operation + &terrane_int_support::Int::from(1_i128);
    }
}
// Source: tests/integration/aggregate-loan-try-conversion-order/case.trn
// Namespace: aggregate-loan-try-conversion-order
#[derive(Clone)]
pub struct TerraneNsAggregateLoanTryConversionOrderBrokenIdentity2F6167677265676174652D6C6F616E2D7472792D636F6E76657273696F6E2D6F726465720062726F6B656E {}
impl TerraneNsAggregateLoanTryConversionOrderBrokenIdentity2F6167677265676174652D6C6F616E2D7472792D636F6E76657273696F6E2D6F726465720062726F6B656E {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn to_string(&self) -> Result<String, TerraneError> {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,

                    7 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:8:9-8:29 */,
            ),
        );
    }
}
#[derive(Clone)]
pub struct TerraneNsAggregateLoanTryConversionOrderSinkIdentity2F6167677265676174652D6C6F616E2D7472792D636F6E76657273696F6E2D6F726465720073696E6B {}
impl TerraneNsAggregateLoanTryConversionOrderSinkIdentity2F6167677265676174652D6C6F616E2D7472792D636F6E76657273696F6E2D6F726465720073696E6B {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn show(&self, first: i8, second: i8, third: i8) {
        println!(
            "{}{}{}", terrane_scalar_support::scalar_text(&first),
            terrane_scalar_support::scalar_text(&second),
            terrane_scalar_support::scalar_text(&third)
        );
    }
}
fn receiver() -> TerraneNsAggregateLoanTryConversionOrderSinkIdentity2F6167677265676174652D6C6F616E2D7472792D636F6E76657273696F6E2D6F726465720073696E6B {
    println!("{}", String::from("receiver"));
    return TerraneNsAggregateLoanTryConversionOrderSinkIdentity2F6167677265676174652D6C6F616E2D7472792D636F6E76657273696F6E2D6F726465720073696E6B::terrane_construct();
}
fn mark(value: i8) -> i8 {
    println!("{}", terrane_scalar_support::scalar_text(&value));
    return value;
}
fn fill_terrane_aggregate_loan_try_conversion_order<'loan_arg0, 'loan_arg1: 'loan_arg0>(
    writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
    item: &'loan_arg1 String,
) -> i8 {
    {
        let __terrane_collection_argument_0 = item;
        writer.append(__terrane_collection_argument_0);
    };
    return 1;
}
fn accept(first: i8, second: i8) {
    println!(
        "{}{}", terrane_scalar_support::scalar_text(&first),
        terrane_scalar_support::scalar_text(&second)
    );
}
fn ordered(mode: terrane_int_support::Int) {
    let mut source: Option<String> = None;
    let mut saved: terrane_collection_support::List<&String>;
    let wide: i16;
    let bad: TerraneNsAggregateLoanTryConversionOrderBrokenIdentity2F6167677265676174652D6C6F616E2D7472792D636F6E76657273696F6E2D6F726465720062726F6B656E;
    let mut values: Option<terrane_collection_support::List<i8>> = None;
    let mut callback: Option<std::sync::Arc<dyn Fn(i8, i8) -> () + Send + Sync>> = None;
    let mut moved: Option<String> = None;
    let _ = source.insert(String::from("retained"));
    saved = terrane_collection_support::List::<&String>::new(Vec::new());
    wide = 300;
    bad = TerraneNsAggregateLoanTryConversionOrderBrokenIdentity2F6167677265676174652D6C6F616E2D7472792D636F6E76657273696F6E2D6F726465720062726F6B656E::terrane_construct();
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        '__terrane_pending_continue_0: {
            '__terrane_pending_break_0: {
                let __terrane_pending_value: () = '__terrane_pending_return_0: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                        '__terrane_normal_0: {
                            let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                                if mode == terrane_int_support::Int::from(0_i128) {
                                    let _ = values
                                        .insert(
                                            terrane_collection_support::List::<
                                                i8,
                                            >::new(
                                                vec![
                                                    { let source_value = wide; match i8::try_from(source_value)
                                                    .map_err(| _ |
                                                    terrane_int_support::ArithmeticError::conversion_overflow(&source_value,
                                                    "int16", "int8",
                                                    "the value is outside the destination range")) { Ok(value)
                                                    => value, Err(error) => { break '__terrane_catch_0
                                                    __terrane_fresh_error(error, 8 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:36:41-36:45 */);
                                                    } } }, fill_terrane_aggregate_loan_try_conversion_order(&mut
                                                    saved, source.as_ref()
                                                    .expect("flow-proven available binding"))
                                                ],
                                            ),
                                        );
                                    println!(
                                        "{}",
                                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
                                        .as_ref().expect("flow-proven available binding").length()))
                                    );
                                    break '__terrane_pending_return_0 ();
                                }
                                if mode == terrane_int_support::Int::from(1_i128) {
                                    accept(
                                        {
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

                                                            9 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:40:21-40:25 */,
                                                    );
                                                }
                                            }
                                        },
                                        fill_terrane_aggregate_loan_try_conversion_order(
                                            &mut saved,
                                            source.as_ref().expect("flow-proven available binding"),
                                        ),
                                    );
                                    break '__terrane_pending_return_0 ();
                                }
                                if mode == terrane_int_support::Int::from(2_i128) {
                                    {
                                        let __terrane_shared_argument_0 = {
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

                                                            10 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:43:28-43:32 */,
                                                    );
                                                }
                                            }
                                        };
                                        let __terrane_shared_argument_1 = fill_terrane_aggregate_loan_try_conversion_order(
                                            &mut saved,
                                            source.as_ref().expect("flow-proven available binding"),
                                        );
                                        accept(
                                            __terrane_shared_argument_1,
                                            __terrane_shared_argument_0,
                                        )
                                    };
                                    break '__terrane_pending_return_0 ();
                                }
                                if mode == terrane_int_support::Int::from(3_i128) {
                                    let _ = callback.insert(std::sync::Arc::new(accept));
                                    callback
                                        .as_ref()
                                        .expect("flow-proven available binding")
                                        .clone()(
                                        {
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

                                                            11 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:47:23-47:27 */,
                                                    );
                                                }
                                            }
                                        },
                                        fill_terrane_aggregate_loan_try_conversion_order(
                                            &mut saved,
                                            source.as_ref().expect("flow-proven available binding"),
                                        ),
                                    );
                                    break '__terrane_pending_return_0 ();
                                }
                                if mode == terrane_int_support::Int::from(4_i128) {
                                    println!(
                                        "{}{}", match bad.to_string() { Ok(value) => value,
                                        Err(error) => { break '__terrane_catch_0
                                        __terrane_trace_error(error, 12 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:50:20-50:23 */);
                                        } },
                                        terrane_scalar_support::scalar_text(&fill_terrane_aggregate_loan_try_conversion_order(&mut
                                        saved, source.as_ref()
                                        .expect("flow-proven available binding")))
                                    );
                                    break '__terrane_pending_return_0 ();
                                }
                                if mode == terrane_int_support::Int::from(5_i128) {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&{ let mut
                                        __terrane_text = String::with_capacity(0); __terrane_text
                                        .push_str(""); __terrane_text.push_str(&match bad
                                        .to_string() { Ok(value) => value, Err(error) => { break
                                        '__terrane_catch_0 __terrane_trace_error(error,
                                        13 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:53:32-53:35 */);
                                        } });
                                        terrane_scalar_support::ScalarDisplay::write_scalar(&fill_terrane_aggregate_loan_try_conversion_order(&mut
                                        saved, source.as_ref()
                                        .expect("flow-proven available binding")), &mut
                                        __terrane_text); __terrane_text })
                                    );
                                    break '__terrane_pending_return_0 ();
                                }
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&{ let
                                    __terrane_separator = &""; let mut __terrane_text =
                                    String::with_capacity(0); __terrane_text.push_str(&match bad
                                    .to_string() { Ok(value) => value, Err(error) => { break
                                    '__terrane_catch_0 __terrane_trace_error(error,
                                    14 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:55:26-55:29 */);
                                    } }); __terrane_text.push_str(__terrane_separator);
                                    terrane_scalar_support::ScalarDisplay::write_scalar(&fill_terrane_aggregate_loan_try_conversion_order(&mut
                                    saved, source.as_ref()
                                    .expect("flow-proven available binding")), &mut
                                    __terrane_text); __terrane_text })
                                );
                                break '__terrane_normal_0;
                            };
                            {
                                let _ = moved
                                    .insert(source.take().expect("flow-proven availability"));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                    .expect("flow-proven available binding"))
                                );
                                println!(
                                    "{}",
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(saved
                                    .length()))
                                );
                                break '__terrane_normal_0;
                            }
                        }
                        break '__terrane_after_0;
                    };
                };
                return __terrane_pending_value;
            };
        };
    }
}
fn test_scenario_terrane_aggregate_loan_try_conversion_order() {
    let receivers: terrane_collection_support::List<
        TerraneNsAggregateLoanTryConversionOrderSinkIdentity2F6167677265676174652D6C6F616E2D7472792D636F6E76657273696F6E2D6F726465720073696E6B,
    >;
    ordered(terrane_int_support::Int::from(0_i128));
    ordered(terrane_int_support::Int::from(1_i128));
    ordered(terrane_int_support::Int::from(2_i128));
    ordered(terrane_int_support::Int::from(3_i128));
    ordered(terrane_int_support::Int::from(4_i128));
    ordered(terrane_int_support::Int::from(5_i128));
    ordered(terrane_int_support::Int::from(6_i128));
    {
        let __terrane_receiver_owner_0 = receiver();
        let __terrane_shared_argument_0 = mark(2);
        let __terrane_shared_argument_1 = mark(1);
        __terrane_receiver_owner_0
            .show(__terrane_shared_argument_1, __terrane_shared_argument_0, 9)
    };
    {
        let __terrane_receiver_owner_1 = receiver();
        let __terrane_shared_argument_0 = mark(4);
        let __terrane_shared_argument_1 = mark(6);
        let __terrane_shared_argument_2 = mark(5);
        __terrane_receiver_owner_1
            .show(
                __terrane_shared_argument_0,
                __terrane_shared_argument_2,
                __terrane_shared_argument_1,
            )
    };
    receivers = terrane_collection_support::List::<
        TerraneNsAggregateLoanTryConversionOrderSinkIdentity2F6167677265676174652D6C6F616E2D7472792D636F6E76657273696F6E2D6F726465720073696E6B,
    >::new(
        vec![
            TerraneNsAggregateLoanTryConversionOrderSinkIdentity2F6167677265676174652D6C6F616E2D7472792D636F6E76657273696F6E2D6F726465720073696E6B::terrane_construct()
        ],
    );
    {
        let __terrane_receiver_index_2 = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),

                16 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:72:5-72:17 */,
        );
        __terrane_raised(
            ((__terrane_receiver_index_2 as i128) < receivers.length())
                .then_some(())
                .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                    __terrane_receiver_index_2,
                )),

                16 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:72:5-72:17 */,
        );
        let __terrane_shared_argument_0 = mark(8);
        let __terrane_shared_argument_1 = mark(7);
        __terrane_raised(
                receivers
                    .get(__terrane_receiver_index_2)
                    .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                        __terrane_receiver_index_2,
                    )),

                    16 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:72:5-72:17 */,
            )
            .show(__terrane_shared_argument_1, __terrane_shared_argument_0, 9)
    };
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            {
                let __terrane_receiver_index_3 = __terrane_raised_completion!(
                    terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
                    18 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:74:9-74:21 */
                );
                __terrane_raised_completion!(
                    ((__terrane_receiver_index_3 as i128) < receivers.length())
                    .then_some(()).ok_or_else(| |
                    terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_3)),
                    18 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:74:9-74:21 */
                );
                let __terrane_shared_argument_0 = mark(2);
                let __terrane_shared_argument_1 = mark(1);
                __terrane_raised_completion!(
                    receivers.get(__terrane_receiver_index_3).ok_or_else(| |
                    terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_3)),
                    18 /* terrane-site: tests/integration/aggregate-loan-try-conversion-order/case.trn:74:9-74:21 */
                )
                    .show(__terrane_shared_argument_1, __terrane_shared_argument_0, 9)
            };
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
                    && __terrane_error_1.kind == TerraneErrorKind::IndexError
                {
                    __terrane_handled_1 = true;
                    println!("{}", String::from("receiver failed"));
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
// Source: tests/integration/async-finalizer-ownership-routes/case.trn
// Namespace: async-finalizer-ownership-routes
async fn pause() {
    println!("{}", String::from("pause"));
}
async fn trial_terrane_async_finalizer_ownership_routes(
    mode: i32,
) -> Result<terrane_int_support::Int, TerraneError> {
    let mut item: Option<String> = None;
    let prev: String;
    let next: String;
    let mut view: &String;
    let mut i: i32;
    let mut other: Option<String> = None;
    let mut inside: Option<String> = None;
    let mut moved: Option<String> = None;
    let _ = item.insert(String::from("outer"));
    prev = String::from("prev");
    next = String::from("next");
    view = &prev;
    println!("{}", terrane_scalar_support::scalar_text(&* view));
    i = 0;
    let _ = &i;
    i = 0;
    '__terrane_break_0: while i < 3 {
        '__terrane_continue_0: {
            let mut __terrane_finally_guard_0 = __terrane_finally_guard();
            let __terrane_maybe_completion_0: Option<
                TerraneCompletion<terrane_int_support::Int>,
            > = __terrane_cancel_operation(
                    &__terrane_finally_guard_0,
                    async {
                        let __terrane_try_0: TerraneCompletion<
                            terrane_int_support::Int,
                        > = async {
                            __terrane_await(pause()).await;
                            println!(
                                "{}{}", String::from("body "),
                                terrane_scalar_support::scalar_text(&i)
                            );
                            if i == 0 {
                                return TerraneCompletion::Continue;
                            }
                            if mode == 1 {
                                return TerraneCompletion::Break;
                            }
                            if mode == 2 {
                                let _ = other
                                    .insert(item.take().expect("flow-proven availability"));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&other.as_ref()
                                    .expect("flow-proven available binding"))
                                );
                                return TerraneCompletion::Return(
                                    terrane_int_support::Int::from(20_i128),
                                );
                            }
                            if mode == 3 {
                                return TerraneCompletion::Error(
                                    TerraneError::raised(
                                        TerraneErrorKind::CoercionError,

                                            19 /* terrane-site: tests/integration/async-finalizer-ownership-routes/case.trn:27:17-27:37 */,
                                    ),
                                );
                            }
                            if mode == 4 {
                                return TerraneCompletion::Return(
                                    terrane_int_support::Int::from(40_i128),
                                );
                            }
                            if mode == 5 {
                                return TerraneCompletion::Error(
                                    TerraneError::raised(
                                        TerraneErrorKind::CoercionError,

                                            20 /* terrane-site: tests/integration/async-finalizer-ownership-routes/case.trn:31:17-31:37 */,
                                    ),
                                );
                            }
                            TerraneCompletion::Normal
                        }
                            .await;
                        match __terrane_try_0 {
                            TerraneCompletion::Return(value) => {
                                return TerraneCompletion::Return(value);
                            }
                            TerraneCompletion::Break => return TerraneCompletion::Break,
                            TerraneCompletion::Continue => {
                                return TerraneCompletion::Continue;
                            }
                            TerraneCompletion::Normal => {}
                            TerraneCompletion::Error(__terrane_error_0) => {
                                let mut __terrane_handled_0 = false;
                                if !__terrane_handled_0 {
                                    return TerraneCompletion::Error(__terrane_error_0);
                                }
                            }
                        }
                        TerraneCompletion::Normal
                    },
                )
                .await;
            let __terrane_cancelled_0 = __terrane_maybe_completion_0.is_none();
            let mut __terrane_completion_0 = __terrane_maybe_completion_0
                .unwrap_or(TerraneCompletion::Normal);
            let __terrane_finally_0: TerraneCompletion<terrane_int_support::Int> = (|| {
                #[allow(unused_labels, unreachable_code)]
                '__terrane_after_1: {
                    let __terrane_completion_1: TerraneCompletion<
                        terrane_int_support::Int,
                    > = '__terrane_completion_1: {
                        let _ = inside.insert(String::from("taken"));
                        let _ = moved
                            .insert(inside.take().expect("flow-proven availability"));
                        println!(
                            "{}{}{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                            .expect("flow-proven available binding")), String::from(" "),
                            terrane_scalar_support::scalar_text(&i)
                        );
                        if i == 1 && mode == 4 {
                            break '__terrane_completion_1 TerraneCompletion::Return(
                                terrane_int_support::Int::from(44_i128),
                            );
                        }
                        if i == 1 && mode == 5 {
                            break '__terrane_completion_1 TerraneCompletion::Break;
                        }
                        TerraneCompletion::Normal
                    };
                    view = &next;
                    println!(
                        "{}{}{}{}", String::from("fin "),
                        terrane_scalar_support::scalar_text(&* view), String::from(" "),
                        terrane_scalar_support::scalar_text(&i)
                    );
                    match __terrane_completion_1 {
                        TerraneCompletion::Normal => {}
                        TerraneCompletion::Return(__terrane_pending_value) => {
                            return TerraneCompletion::Return(__terrane_pending_value);
                        }
                        TerraneCompletion::Break => return TerraneCompletion::Break,
                        _ => {
                            __terrane_generated_defect(
                                "unexpected inline try completion",
                            )
                        }
                    }
                }
                TerraneCompletion::Normal
            })();
            match __terrane_finally_0 {
                TerraneCompletion::Normal => {}
                replacement => __terrane_completion_0 = replacement,
            }
            if __terrane_cancelled_0
                && matches!(&__terrane_completion_0, TerraneCompletion::Normal)
            {
                __terrane_finish_cancelled_finally(__terrane_finally_guard_0).await;
            }
            __terrane_finally_guard_0.finish();
            match __terrane_completion_0 {
                TerraneCompletion::Normal => {}
                TerraneCompletion::Return(value) => return Ok(value),
                TerraneCompletion::Error(error) => return Err(error),
                TerraneCompletion::Break => break '__terrane_break_0,
                TerraneCompletion::Continue => break '__terrane_continue_0,
            }
            println!(
                "{}{}", String::from("normal "), terrane_scalar_support::scalar_text(&i)
            );
        }
        i = __terrane_raised_err(
            terrane_int_support::fixed_addition(i, 1),

                21 /* terrane-site: tests/integration/async-finalizer-ownership-routes/case.trn:14:27-14:32 */,
        )?;
    }
    println!("{}{}", String::from("end "), terrane_scalar_support::scalar_text(&* view));
    return Ok(terrane_int_support::Int::from(99_i128));
}
async fn finalize(item: String, take: bool) -> terrane_int_support::Int {
    let mut item: Option<String> = Some(item);
    let mut i: i32;
    let mut taken: Option<String> = None;
    i = 0;
    while i < 2 {
        let mut __terrane_finally_guard_2 = __terrane_finally_guard();
        let __terrane_maybe_completion_2: Option<
            TerraneCompletion<terrane_int_support::Int>,
        > = __terrane_cancel_operation(
                &__terrane_finally_guard_2,
                async {
                    let __terrane_try_2: TerraneCompletion<terrane_int_support::Int> = async {
                        __terrane_await(pause()).await;
                        i = __terrane_raised_completion!(
                            terrane_int_support::fixed_addition(i, 1),
                            22 /* terrane-site: tests/integration/async-finalizer-ownership-routes/case.trn:53:17-53:22 */
                        );
                        return TerraneCompletion::Continue;
                    }
                        .await;
                    match __terrane_try_2 {
                        TerraneCompletion::Return(value) => {
                            return TerraneCompletion::Return(value);
                        }
                        TerraneCompletion::Break => return TerraneCompletion::Break,
                        TerraneCompletion::Continue => return TerraneCompletion::Continue,
                        TerraneCompletion::Normal => {}
                        TerraneCompletion::Error(__terrane_error_2) => {
                            let mut __terrane_handled_2 = false;
                            if !__terrane_handled_2 {
                                return TerraneCompletion::Error(__terrane_error_2);
                            }
                        }
                    }
                    TerraneCompletion::Normal
                },
            )
            .await;
        let __terrane_cancelled_2 = __terrane_maybe_completion_2.is_none();
        let mut __terrane_completion_2 = __terrane_maybe_completion_2
            .unwrap_or(TerraneCompletion::Normal);
        let __terrane_finally_2: TerraneCompletion<terrane_int_support::Int> = (|| {
            if i == 2 && take {
                let _ = taken.insert(item.take().expect("flow-proven availability"));
                println!(
                    "{}", terrane_scalar_support::scalar_text(&taken.as_ref()
                    .expect("flow-proven available binding"))
                );
                return TerraneCompletion::Return(
                    terrane_int_support::Int::from(66_i128),
                );
            }
            TerraneCompletion::Normal
        })();
        match __terrane_finally_2 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_2 = replacement,
        }
        if __terrane_cancelled_2
            && matches!(&__terrane_completion_2, TerraneCompletion::Normal)
        {
            __terrane_finish_cancelled_finally(__terrane_finally_guard_2).await;
        }
        __terrane_finally_guard_2.finish();
        match __terrane_completion_2 {
            TerraneCompletion::Normal => {
                __terrane_generated_defect("non-fallthrough try completed normally")
            }
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break => break,
            TerraneCompletion::Continue => continue,
        }
    }
    println!(
        "{}{}", String::from("retained "), terrane_scalar_support::scalar_text(&item
        .as_ref().expect("flow-proven available binding"))
    );
    return terrane_int_support::Int::from(0_i128);
}
async fn replace(item: String, fail: bool) -> Result<String, TerraneError> {
    __terrane_await(pause()).await;
    if fail {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,

                    23 /* terrane-site: tests/integration/async-finalizer-ownership-routes/case.trn:66:9-66:29 */,
            ),
        );
    }
    return Ok(item);
}
async fn restore(item: String, fail: bool) -> String {
    let mut item: Option<String> = Some(item);
    let mut __terrane_finally_guard_3 = __terrane_finally_guard();
    let __terrane_maybe_completion_3: Option<TerraneCompletion<String>> = __terrane_cancel_operation(
            &__terrane_finally_guard_3,
            async {
                let __terrane_try_3: TerraneCompletion<String> = async {
                    let __terrane_replacement = __terrane_traced_completion!(
                        __terrane_await(replace(item.take()
                        .expect("flow-proven availability"), fail)). await,
                        25 /* terrane-site: tests/integration/async-finalizer-ownership-routes/case.trn:71:22-71:48 */
                    );
                    let _ = item.insert(__terrane_replacement);
                    TerraneCompletion::Normal
                }
                    .await;
                match __terrane_try_3 {
                    TerraneCompletion::Return(value) => {
                        return TerraneCompletion::Return(value);
                    }
                    TerraneCompletion::Break => return TerraneCompletion::Break,
                    TerraneCompletion::Continue => return TerraneCompletion::Continue,
                    TerraneCompletion::Normal => {}
                    TerraneCompletion::Error(__terrane_error_3) => {
                        let mut __terrane_handled_3 = false;
                        if !__terrane_handled_3
                            && __terrane_error_3.kind == TerraneErrorKind::CoercionError
                        {
                            __terrane_handled_3 = true;
                            let _ = item.insert(String::from("recovered"));
                        }
                        if !__terrane_handled_3 {
                            return TerraneCompletion::Error(__terrane_error_3);
                        }
                    }
                }
                TerraneCompletion::Normal
            },
        )
        .await;
    let __terrane_cancelled_3 = __terrane_maybe_completion_3.is_none();
    let mut __terrane_completion_3 = __terrane_maybe_completion_3
        .unwrap_or(TerraneCompletion::Normal);
    let __terrane_finally_3: TerraneCompletion<String> = (|| {
        println!("{}", String::from("cleanup"));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_3 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_3 = replacement,
    }
    if __terrane_cancelled_3
        && matches!(&__terrane_completion_3, TerraneCompletion::Normal)
    {
        __terrane_finish_cancelled_finally(__terrane_finally_guard_3).await;
    }
    __terrane_finally_guard_3.finish();
    match __terrane_completion_3 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    return item.as_ref().expect("flow-proven available binding").clone();
}
async fn after_pause(item: String) {
    let mut item: Option<String> = Some(item);
    let mut previous: Option<String> = None;
    let mut __terrane_finally_guard_4 = __terrane_finally_guard();
    let __terrane_maybe_completion_4: Option<TerraneCompletion<()>> = __terrane_cancel_operation(
            &__terrane_finally_guard_4,
            async {
                let __terrane_try_4: TerraneCompletion<()> = async {
                    __terrane_await(pause()).await;
                    let _ = previous
                        .insert(item.take().expect("flow-proven availability"));
                    let _ = item.insert(String::from("restored"));
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&previous.as_ref()
                        .expect("flow-proven available binding"))
                    );
                    TerraneCompletion::Normal
                }
                    .await;
                match __terrane_try_4 {
                    TerraneCompletion::Return(value) => {
                        return TerraneCompletion::Return(value);
                    }
                    TerraneCompletion::Break => return TerraneCompletion::Break,
                    TerraneCompletion::Continue => return TerraneCompletion::Continue,
                    TerraneCompletion::Normal => {}
                    TerraneCompletion::Error(__terrane_error_4) => {
                        let mut __terrane_handled_4 = false;
                        if !__terrane_handled_4 {
                            return TerraneCompletion::Error(__terrane_error_4);
                        }
                    }
                }
                TerraneCompletion::Normal
            },
        )
        .await;
    let __terrane_cancelled_4 = __terrane_maybe_completion_4.is_none();
    let mut __terrane_completion_4 = __terrane_maybe_completion_4
        .unwrap_or(TerraneCompletion::Normal);
    let __terrane_finally_4: TerraneCompletion<()> = (|| {
        println!(
            "{}", terrane_scalar_support::scalar_text(&item.as_ref()
            .expect("flow-proven available binding"))
        );
        TerraneCompletion::Normal
    })();
    match __terrane_finally_4 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_4 = replacement,
    }
    if __terrane_cancelled_4
        && matches!(&__terrane_completion_4, TerraneCompletion::Normal)
    {
        __terrane_finish_cancelled_finally(__terrane_finally_guard_4).await;
    }
    __terrane_finally_guard_4.finish();
    match __terrane_completion_4 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
async fn test_scenario_terrane_async_finalizer_ownership_routes() {
    let mut mode: i32;
    let mut value: Option<String> = None;
    mode = 0;
    let _ = &mode;
    mode = 0;
    '__terrane_break_1: while mode < 6 {
        '__terrane_continue_1: {
            let __terrane_completion_5: TerraneCompletion<()> = async {
                let __terrane_try_5: TerraneCompletion<()> = async {
                    println!(
                        "{}{}", String::from("mode "),
                        terrane_scalar_support::scalar_text(&mode)
                    );
                    println!(
                        "{}",
                        terrane_scalar_support::scalar_text(&__terrane_traced_completion!(__terrane_await(trial_terrane_async_finalizer_ownership_routes(mode))
                        . await, 27 /* terrane-site: tests/integration/async-finalizer-ownership-routes/case.trn:92:26-92:39 */))
                    );
                    TerraneCompletion::Normal
                }
                    .await;
                match __terrane_try_5 {
                    TerraneCompletion::Return(value) => {
                        return TerraneCompletion::Return(value);
                    }
                    TerraneCompletion::Break => return TerraneCompletion::Break,
                    TerraneCompletion::Continue => return TerraneCompletion::Continue,
                    TerraneCompletion::Normal => {}
                    TerraneCompletion::Error(__terrane_error_5) => {
                        let mut __terrane_handled_5 = false;
                        if !__terrane_handled_5
                            && __terrane_error_5.kind == TerraneErrorKind::CoercionError
                        {
                            __terrane_handled_5 = true;
                            println!(
                                "{}{}", String::from("caught "),
                                terrane_scalar_support::scalar_text(&mode)
                            );
                        }
                        if !__terrane_handled_5 {
                            return TerraneCompletion::Error(__terrane_error_5);
                        }
                    }
                }
                TerraneCompletion::Normal
            }
                .await;
            match __terrane_completion_5 {
                TerraneCompletion::Normal => {}
                TerraneCompletion::Return(value) => return value,
                TerraneCompletion::Error(error) => __terrane_uncaught(error),
                TerraneCompletion::Break => break '__terrane_break_1,
                TerraneCompletion::Continue => {
                    __terrane_generated_defect("non-continuing try produced continue")
                }
            }
        }
        mode = __terrane_raised(
            terrane_int_support::fixed_addition(mode, 1),

                28 /* terrane-site: tests/integration/async-finalizer-ownership-routes/case.trn:89:36-89:44 */,
        );
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_await(finalize(String::from("parameter"),
        true)). await)
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_await(finalize(String::from("parameter"),
        false)). await)
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_await(restore(String::from("success"),
        false)). await)
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_await(restore(String::from("failure"),
        true)). await)
    );
    __terrane_await(after_pause(String::from("original"))).await;
    let _ = value.insert(String::from("local"));
    let __terrane_completion_6: TerraneCompletion<()> = async {
        let __terrane_try_6: TerraneCompletion<()> = async {
            let __terrane_replacement = __terrane_traced_completion!(
                __terrane_await(replace(value.take().expect("flow-proven availability"),
                false)). await, 30 /* terrane-site: tests/integration/async-finalizer-ownership-routes/case.trn:102:30-102:58 */
            );
            let _ = value.insert(__terrane_replacement);
            TerraneCompletion::Normal
        }
            .await;
        match __terrane_try_6 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_6) => {
                let mut __terrane_handled_6 = false;
                if !__terrane_handled_6
                    && __terrane_error_6.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_6 = true;
                    let _ = value.insert(String::from("unexpected"));
                }
                if !__terrane_handled_6 {
                    return TerraneCompletion::Error(__terrane_error_6);
                }
            }
        }
        TerraneCompletion::Normal
    }
        .await;
    match __terrane_completion_6 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&value.as_ref()
        .expect("flow-proven available binding"))
    );
}
// Source: tests/integration/catch-binding-function-scope/case.trn
// Namespace: catch-binding-function-scope
fn test_scenario_terrane_catch_binding_function_scope() {
    let mut failure: Option<TerraneError> = None;
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            return TerraneCompletion::Error(
                TerraneError::raised(
                    TerraneErrorKind::ArithmeticOverflow,

                        31 /* terrane-site: tests/integration/catch-binding-function-scope/case.trn:6:5-6:30 */,
                ),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0
                    && __terrane_error_0.kind == TerraneErrorKind::ArithmeticOverflow
                {
                    __terrane_handled_0 = true;
                    let _ = failure.insert(__terrane_error_0.clone());
                    {
                        let __terrane_error_text_0 = failure
                            .as_ref()
                            .expect("flow-proven available binding")
                            .message();
                        println!("{}", __terrane_error_text_0);
                    };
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
    {
        let __terrane_error_text_1 = failure
            .as_ref()
            .expect("flow-proven available binding")
            .message();
        println!("{}", __terrane_error_text_1);
    };
}
// Source: tests/integration/catch-finally-lexical-scopes/case.trn
// Namespace: catch-finally-lexical-scopes
fn typed_catch() {
    let mut caught: Option<i64> = None;
    let mut completed: Option<i64> = None;
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            return TerraneCompletion::Error(
                TerraneError::raised(
                    TerraneErrorKind::ArithmeticOverflow,

                        32 /* terrane-site: tests/integration/catch-finally-lexical-scopes/case.trn:6:5-6:30 */,
                ),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0
                    && __terrane_error_0.kind == TerraneErrorKind::ArithmeticOverflow
                {
                    __terrane_handled_0 = true;
                    let _ = caught.insert(1);
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&caught.as_ref()
                        .expect("flow-proven available binding"))
                    );
                }
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        let _ = completed.insert(2);
        println!(
            "{}", terrane_scalar_support::scalar_text(&completed.as_ref()
            .expect("flow-proven available binding"))
        );
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn catch_all() {
    let mut caught: Option<i64> = None;
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            return TerraneCompletion::Error(
                TerraneError::raised(
                    TerraneErrorKind::CoercionError,

                        33 /* terrane-site: tests/integration/catch-finally-lexical-scopes/case.trn:16:5-16:25 */,
                ),
            );
        })();
        match __terrane_try_1 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_1) => {
                let mut __terrane_handled_1 = false;
                if !__terrane_handled_1 {
                    __terrane_handled_1 = true;
                    let _ = caught.insert(3);
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&caught.as_ref()
                        .expect("flow-proven available binding"))
                    );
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
fn test_scenario_terrane_catch_finally_lexical_scopes() {
    typed_catch();
    catch_all();
}
// Source: tests/integration/effect-await-joined-and-operands/case.trn
// Namespace: effect-await-joined-and-operands
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF7S375<A0, A1> {
    Arm0(A0),
    Arm1(A1),
}
async fn left<'loan_arg0: 'loan_result, 'loan_result>(
    a: &'loan_arg0 String,
    b: &String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = &b;
    return terrane_collection_support::List::<&String>::new(vec![a]);
}
async fn right<'loan_arg1: 'loan_result, 'loan_result>(
    a: &String,
    b: &'loan_arg1 String,
) -> Result<terrane_collection_support::List<&'loan_result String>, TerraneError> {
    let _ = &a;
    if b.clone() == String::from("b") {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,

                    34 /* terrane-site: tests/integration/effect-await-joined-and-operands/case.trn:10:9-10:29 */,
            ),
        );
    }
    return Ok(terrane_collection_support::List::<&String>::new(vec![b]));
}
async fn trial_terrane_effect_await_joined_and_operands(
    flag: bool,
) -> Result<(), TerraneError> {
    let mut __trn_666e: TerraneUnionF7S375<
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = Result<
                                terrane_collection_support::List<&'loan String>,
                                TerraneError,
                            >,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
        std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'run String,
                &'loan String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = Result<
                                terrane_collection_support::List<&'loan String>,
                                TerraneError,
                            >,
                        > + 'run,
                    >,
                > + Send + Sync,
        >,
    >;
    let a: String;
    let b: String;
    let mut found: Option<terrane_collection_support::List<&String>> = None;
    __trn_666e = TerraneUnionF7S375::Arm0({
        let __terrane_callable: std::sync::Arc<
            dyn for<'run, 'loan> Fn(
                &'loan String,
                &'run String,
                std::marker::PhantomData<(&'run &'loan (),)>,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = Result<
                                terrane_collection_support::List<&'loan String>,
                                TerraneError,
                            >,
                        > + 'run,
                    >,
                > + Send + Sync,
        > = std::sync::Arc::new(move |argument_0, argument_1, _| {
            Box::pin(async move { Ok(left(argument_0, argument_1).await) }) as _
        });
        __terrane_callable
    });
    if flag {
        __trn_666e = TerraneUnionF7S375::Arm1({
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan> Fn(
                    &'run String,
                    &'loan String,
                    std::marker::PhantomData<(&'run &'loan (),)>,
                ) -> std::pin::Pin<
                        Box<
                            dyn Future<
                                Output = Result<
                                    terrane_collection_support::List<&'loan String>,
                                    TerraneError,
                                >,
                            > + 'run,
                        >,
                    > + Send + Sync,
            > = std::sync::Arc::new(move |argument_0, argument_1, _| {
                Box::pin(right(argument_0, argument_1)) as _
            });
            __terrane_callable
        });
    }
    a = String::from("a");
    b = String::from("b");
    let __terrane_completion_0: TerraneCompletion<()> = async {
        let __terrane_try_0: TerraneCompletion<()> = async {
            let _ = found
                .insert(
                    __terrane_traced_completion!(
                        __terrane_await(match (&__trn_666e, (&a, &b,)) {
                        (TerraneUnionF7S375::Arm0(callable), (__terrane_argument_0,
                        __terrane_argument_1,)) => callable(__terrane_argument_0,
                        __terrane_argument_1, std::marker::PhantomData),
                        (TerraneUnionF7S375::Arm1(callable), (__terrane_argument_0,
                        __terrane_argument_1,)) => callable(__terrane_argument_0,
                        __terrane_argument_1, std::marker::PhantomData), }). await,
                        35 /* terrane-site: tests/integration/effect-await-joined-and-operands/case.trn:20:23-20:33 */
                    ),
                );
            println!(
                "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
                __terrane_raised_completion!(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                36 /* terrane-site: tests/integration/effect-await-joined-and-operands/case.trn:21:22-21:23 */);
                __terrane_raised_completion!(found.as_ref()
                .expect("flow-proven available binding").get_or_error(__terrane_index),
                37 /* terrane-site: tests/integration/effect-await-joined-and-operands/case.trn:21:16-21:24 */)
                })
            );
            TerraneCompletion::Normal
        }
            .await;
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0
                    && __terrane_error_0.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("joined handler"));
                    return TerraneCompletion::Error(
                        __terrane_error_0
                            .clone()
                            .at(

                                    38 /* terrane-site: tests/integration/effect-await-joined-and-operands/case.trn:24:9-24:14 */,
                            ),
                    );
                }
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    }
        .await;
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    Ok(())
}
async fn worker(count: terrane_int_support::Int) -> terrane_int_support::Int {
    return count.clone();
}
async fn run_operand(text: String) -> Result<terrane_int_support::Int, TerraneError> {
    let __terrane_completion_1: TerraneCompletion<terrane_int_support::Int> = async {
        let __terrane_try_1: TerraneCompletion<terrane_int_support::Int> = async {
            return TerraneCompletion::Return(
                __terrane_await(
                        worker(
                            __terrane_raised_completion!(
                                terrane_int_support::parse_radix(&text, &16),
                                39 /* terrane-site: tests/integration/effect-await-joined-and-operands/case.trn:31:32-31:46 */
                            ),
                        ),
                    )
                    .await,
            );
        }
            .await;
        match __terrane_try_1 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_1) => {
                let mut __terrane_handled_1 = false;
                if !__terrane_handled_1
                    && __terrane_error_1.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_1 = true;
                    println!("{}", String::from("operand handler"));
                    return TerraneCompletion::Error(
                        __terrane_error_1
                            .clone()
                            .at(

                                    40 /* terrane-site: tests/integration/effect-await-joined-and-operands/case.trn:34:9-34:14 */,
                            ),
                    );
                }
                if !__terrane_handled_1 {
                    return TerraneCompletion::Error(__terrane_error_1);
                }
            }
        }
        TerraneCompletion::Normal
    }
        .await;
    match __terrane_completion_1 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
async fn test_scenario_terrane_effect_await_joined_and_operands() -> Result<
    (),
    TerraneError,
> {
    let __terrane_completion_2: TerraneCompletion<()> = async {
        let __terrane_try_2: TerraneCompletion<()> = async {
            __terrane_traced_completion!(
                __terrane_await(trial_terrane_effect_await_joined_and_operands(false)).
                await, 41 /* terrane-site: tests/integration/effect-await-joined-and-operands/case.trn:39:15-39:27 */
            );
            __terrane_traced_completion!(
                __terrane_await(trial_terrane_effect_await_joined_and_operands(true)).
                await, 42 /* terrane-site: tests/integration/effect-await-joined-and-operands/case.trn:40:15-40:26 */
            );
            TerraneCompletion::Normal
        }
            .await;
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2
                    && __terrane_error_2.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_2 = true;
                    println!("{}", String::from("joined caller"));
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    }
        .await;
    match __terrane_completion_2 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(__terrane_await(run_operand(String::from("a")))
        . await, 44 /* terrane-site: tests/integration/effect-await-joined-and-operands/case.trn:43:19-43:37 */) ?)
    );
    let __terrane_completion_3: TerraneCompletion<()> = async {
        let __terrane_try_3: TerraneCompletion<()> = async {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(__terrane_await(run_operand(String::from("x")))
                . await, 46 /* terrane-site: tests/integration/effect-await-joined-and-operands/case.trn:45:23-45:41 */))
            );
            TerraneCompletion::Normal
        }
            .await;
        match __terrane_try_3 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_3) => {
                let mut __terrane_handled_3 = false;
                if !__terrane_handled_3
                    && __terrane_error_3.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_3 = true;
                    println!("{}", String::from("operand caller"));
                }
                if !__terrane_handled_3 {
                    return TerraneCompletion::Error(__terrane_error_3);
                }
            }
        }
        TerraneCompletion::Normal
    }
        .await;
    match __terrane_completion_3 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    Ok(())
}
// Source: tests/integration/effect-callee-grouped-and-rebound/case.trn
// Namespace: effect-callee-grouped-and-rebound
fn convert(text: String) -> Result<terrane_int_support::Int, TerraneError> {
    return Ok(
        __terrane_raised_err(
            terrane_int_support::parse_radix(&text, &16),

                47 /* terrane-site: tests/integration/effect-callee-grouped-and-rebound/case.trn:5:13-5:27 */,
        )?,
    );
}
fn safe(__trn_5f74657874: String) -> terrane_int_support::Int {
    let _ = &__trn_5f74657874;
    return terrane_int_support::Int::from(42_i128);
}
pub trait TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol: Send + Sync {
    fn clone_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol,
    >;
    fn separate_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol,
    >;
    fn parse_int(&self, text: String) -> Result<terrane_int_support::Int, TerraneError>;
}
impl Clone
for Box<
    dyn TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol,
> {
    fn clone(&self) -> Self {
        TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol::clone_box(
            &**self,
        )
    }
}
pub struct TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572(
    Box<
        dyn TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol,
    >,
);
impl Clone
for TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572 {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572 {
    pub fn parse_int(
        &self,
        text: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        self.0.parse_int(text)
    }
}
#[derive(Clone)]
pub struct Grouped {}
impl Grouped {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn parse_int(
        &self,
        text: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        let callback: std::sync::Arc<
            dyn Fn(
                String,
            ) -> Result<terrane_int_support::Int, TerraneError> + Send + Sync,
        >;
        callback = std::sync::Arc::new(convert);
        return Ok(
            __terrane_traced_err(
                callback(text),

                    48 /* terrane-site: tests/integration/effect-callee-grouped-and-rebound/case.trn:16:17-16:33 */,
            )?,
        );
    }
}
impl TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol
for Grouped {
    fn clone_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol,
    > {
        Box::new(self.clone())
    }
    fn separate_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol,
    > {
        Box::new(self.clone())
    }
    fn parse_int(&self, text: String) -> Result<terrane_int_support::Int, TerraneError> {
        Grouped::parse_int(&*self, text)
    }
}
impl From<Grouped>
for TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572 {
    fn from(value: Grouped) -> Self {
        Self(Box::new(value))
    }
}
#[derive(Clone)]
pub struct TerraneNsEffectCalleeGroupedAndReboundHolderIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400686F6C646572 {
    pub callback: std::sync::Arc<
        dyn Fn(String) -> Result<terrane_int_support::Int, TerraneError> + Send + Sync,
    >,
}
impl TerraneNsEffectCalleeGroupedAndReboundHolderIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400686F6C646572 {
    pub fn terrane_construct() -> Self {
        Self {
            callback: std::sync::Arc::new(convert),
        }
    }
    pub fn parse_int(
        &self,
        text: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        return Ok(
            __terrane_traced_err(
                (self.callback)(text),

                    49 /* terrane-site: tests/integration/effect-callee-grouped-and-rebound/case.trn:21:17-21:38 */,
            )?,
        );
    }
}
impl TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol
for TerraneNsEffectCalleeGroupedAndReboundHolderIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400686F6C646572 {
    fn clone_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol,
    > {
        Box::new(self.clone())
    }
    fn separate_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol,
    > {
        Box::new(self.clone())
    }
    fn parse_int(&self, text: String) -> Result<terrane_int_support::Int, TerraneError> {
        TerraneNsEffectCalleeGroupedAndReboundHolderIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400686F6C646572::parse_int(
            &*self,
            text,
        )
    }
}
impl From<
    TerraneNsEffectCalleeGroupedAndReboundHolderIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400686F6C646572,
>
for TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572 {
    fn from(
        value: TerraneNsEffectCalleeGroupedAndReboundHolderIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400686F6C646572,
    ) -> Self {
        Self(Box::new(value))
    }
}
fn convert_generic<TerraneType54>(
    __trn_5f64617461: TerraneType54,
    text: String,
) -> Result<terrane_int_support::Int, TerraneError> {
    let _ = &__trn_5f64617461;
    return Ok(
        __terrane_raised_err(
            terrane_int_support::parse_radix(&text, &16),

                50 /* terrane-site: tests/integration/effect-callee-grouped-and-rebound/case.trn:24:13-24:27 */,
        )?,
    );
}
#[derive(Clone)]
pub struct Applied {}
impl Applied {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn parse_int(
        &self,
        text: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        return Ok(
            __terrane_traced_err(
                convert_generic::<
                    terrane_int_support::Int,
                >(terrane_int_support::Int::from(1_i128), text),

                    51 /* terrane-site: tests/integration/effect-callee-grouped-and-rebound/case.trn:28:17-28:50 */,
            )?,
        );
    }
}
impl TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol
for Applied {
    fn clone_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol,
    > {
        Box::new(self.clone())
    }
    fn separate_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572Protocol,
    > {
        Box::new(self.clone())
    }
    fn parse_int(&self, text: String) -> Result<terrane_int_support::Int, TerraneError> {
        Applied::parse_int(&*self, text)
    }
}
impl From<Applied>
for TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572 {
    fn from(value: Applied) -> Self {
        Self(Box::new(value))
    }
}
pub trait InfallibleParserProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn InfallibleParserProtocol>;
    fn separate_box(&self) -> Box<dyn InfallibleParserProtocol>;
    fn parse_int(&self, text: String) -> terrane_int_support::Int;
}
impl Clone for Box<dyn InfallibleParserProtocol> {
    fn clone(&self) -> Self {
        InfallibleParserProtocol::clone_box(&**self)
    }
}
pub struct InfallibleParser(Box<dyn InfallibleParserProtocol>);
impl Clone for InfallibleParser {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl InfallibleParser {
    pub fn parse_int(&self, text: String) -> terrane_int_support::Int {
        self.0.parse_int(text)
    }
}
#[derive(Clone)]
pub struct Overwritten {}
impl Overwritten {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn parse_int(&self, text: String) -> terrane_int_support::Int {
        let mut callback: std::sync::Arc<
            dyn Fn(
                String,
            ) -> Result<terrane_int_support::Int, TerraneError> + Send + Sync,
        >;
        callback = std::sync::Arc::new(convert);
        let __terrane_completion_0: TerraneCompletion<terrane_int_support::Int> = (|| {
            let __terrane_try_0: TerraneCompletion<terrane_int_support::Int> = (|| {
                if __terrane_traced_completion!(
                    callback(String::from("a")), 52 /* terrane-site: tests/integration/effect-callee-grouped-and-rebound/case.trn:37:17-37:30 */
                ) != terrane_int_support::Int::from(10_i128)
                {
                    return TerraneCompletion::Return(
                        terrane_int_support::Int::from(-1_i128),
                    );
                }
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
                    if !__terrane_handled_0
                        && __terrane_error_0.kind == TerraneErrorKind::CoercionError
                    {
                        __terrane_handled_0 = true;
                        return TerraneCompletion::Return(
                            terrane_int_support::Int::from(-2_i128),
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
        if text.as_str() == "x" {
            callback = std::sync::Arc::new(move |argument_0: String| Ok(
                safe(argument_0),
            ));
        } else {
            callback = std::sync::Arc::new(move |argument_0: String| Ok(
                safe(argument_0),
            ));
        }
        return __terrane_traced(
            callback(text),

                53 /* terrane-site: tests/integration/effect-callee-grouped-and-rebound/case.trn:45:17-45:33 */,
        );
    }
}
impl InfallibleParserProtocol for Overwritten {
    fn clone_box(&self) -> Box<dyn InfallibleParserProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InfallibleParserProtocol> {
        Box::new(self.clone())
    }
    fn parse_int(&self, text: String) -> terrane_int_support::Int {
        Overwritten::parse_int(&*self, text)
    }
}
impl From<Overwritten> for InfallibleParser {
    fn from(value: Overwritten) -> Self {
        Self(Box::new(value))
    }
}
fn test_scenario_terrane_effect_callee_grouped_and_rebound() -> Result<
    (),
    TerraneError,
> {
    let first: TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572;
    let second: TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572;
    let third: InfallibleParser;
    let fourth: TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572;
    first = <TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572>::from(
        Grouped::terrane_construct(),
    );
    second = <TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572>::from(
        TerraneNsEffectCalleeGroupedAndReboundHolderIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400686F6C646572::terrane_construct(),
    );
    third = <InfallibleParser>::from(Overwritten::terrane_construct());
    fourth = <TerraneNsEffectCalleeGroupedAndReboundParserIdentity2F6566666563742D63616C6C65652D67726F757065642D616E642D7265626F756E6400706172736572>::from(
        Applied::terrane_construct(),
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_shared_argument_0 =
        String::from("a"); __terrane_traced_err(first
        .parse_int(__terrane_shared_argument_0), 54 /* terrane-site: tests/integration/effect-callee-grouped-and-rebound/case.trn:52:13-52:33 */) ? })
    );
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{ let
                __terrane_shared_argument_0 = String::from("x");
                __terrane_traced_completion!(first
                .parse_int(__terrane_shared_argument_0), 55 /* terrane-site: tests/integration/effect-callee-grouped-and-rebound/case.trn:54:17-54:37 */)
                })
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
                    && __terrane_error_1.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_1 = true;
                    println!("{}", String::from("grouped caught"));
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
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_2: TerraneCompletion<()> = (|| {
        let __terrane_try_2: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{ let
                __terrane_shared_argument_0 = String::from("x");
                __terrane_traced_completion!(second
                .parse_int(__terrane_shared_argument_0), 56 /* terrane-site: tests/integration/effect-callee-grouped-and-rebound/case.trn:58:17-58:38 */)
                })
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2
                    && __terrane_error_2.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_2 = true;
                    println!("{}", String::from("field caught"));
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_2 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_3: TerraneCompletion<()> = (|| {
        let __terrane_try_3: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{ let
                __terrane_shared_argument_0 = String::from("x");
                __terrane_traced_completion!(fourth
                .parse_int(__terrane_shared_argument_0), 57 /* terrane-site: tests/integration/effect-callee-grouped-and-rebound/case.trn:62:17-62:38 */)
                })
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_3 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_3) => {
                let mut __terrane_handled_3 = false;
                if !__terrane_handled_3
                    && __terrane_error_3.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_3 = true;
                    println!("{}", String::from("applied caught"));
                }
                if !__terrane_handled_3 {
                    return TerraneCompletion::Error(__terrane_error_3);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_3 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_shared_argument_0 =
        String::from("x"); third.parse_int(__terrane_shared_argument_0) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_shared_argument_0 =
        String::from("y"); third.parse_int(__terrane_shared_argument_0) })
    );
    Ok(())
}
// Source: tests/integration/effect-grouped-print/case.trn
// Namespace: effect-grouped-print
#[derive(Clone)]
pub struct TerraneNsEffectGroupedPrintBrokenIdentity2F6566666563742D67726F757065642D7072696E740062726F6B656E {
    pub caption: String,
}
impl TerraneNsEffectGroupedPrintBrokenIdentity2F6566666563742D67726F757065642D7072696E740062726F6B656E {
    pub fn terrane_construct() -> Self {
        Self {
            caption: String::from("shadow callable"),
        }
    }
    pub fn to_string(&self) -> Result<String, TerraneError> {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,

                    58 /* terrane-site: tests/integration/effect-grouped-print/case.trn:10:9-10:29 */,
            ),
        );
    }
}
#[derive(Clone)]
pub struct Printable {}
impl Printable {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn to_string(&self) -> String {
        return String::from("displayed");
    }
}
fn local_print(
    item: TerraneNsEffectGroupedPrintBrokenIdentity2F6566666563742D67726F757065642D7072696E740062726F6B656E,
) {
    println!("{}", terrane_scalar_support::scalar_text(&item.caption));
}
fn forward_shadow() {
    let print_2: std::sync::Arc<
        dyn Fn(
            TerraneNsEffectGroupedPrintBrokenIdentity2F6566666563742D67726F757065642D7072696E740062726F6B656E,
        ) -> () + Send + Sync,
    >;
    print_2 = std::sync::Arc::new(local_print);
    print_2(
        TerraneNsEffectGroupedPrintBrokenIdentity2F6566666563742D67726F757065642D7072696E740062726F6B656E::terrane_construct(),
    );
}
fn forward_terrane_effect_grouped_print() -> Result<(), TerraneError> {
    let bad: TerraneNsEffectGroupedPrintBrokenIdentity2F6566666563742D67726F757065642D7072696E740062726F6B656E;
    bad = TerraneNsEffectGroupedPrintBrokenIdentity2F6566666563742D67726F757065642D7072696E740062726F6B656E::terrane_construct();
    println!(
        "{}", __terrane_traced_err(bad.to_string(), 59 /* terrane-site: tests/integration/effect-grouped-print/case.trn:25:14-25:17 */) ?
    );
    Ok(())
}
fn fill_terrane_effect_grouped_print<'loan_arg0, 'loan_arg1: 'loan_arg0>(
    writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
    item: &'loan_arg1 String,
) -> i8 {
    println!("{}", String::from("fill"));
    {
        let __terrane_collection_argument_0 = item;
        writer.append(__terrane_collection_argument_0);
    };
    return 1;
}
fn test_scenario_terrane_effect_grouped_print() {
    let ok: Printable;
    let mut source: Option<String> = None;
    let mut saved: terrane_collection_support::List<&String>;
    let bad: TerraneNsEffectGroupedPrintBrokenIdentity2F6566666563742D67726F757065642D7072696E740062726F6B656E;
    let mut moved: Option<String> = None;
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                forward_terrane_effect_grouped_print(), 60 /* terrane-site: tests/integration/effect-grouped-print/case.trn:34:9-34:17 */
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
                    && __terrane_error_0.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("caught caller"));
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
    ok = Printable::terrane_construct();
    println!("{}", ok.to_string());
    forward_shadow();
    let _ = source.insert(String::from("retained"));
    saved = terrane_collection_support::List::<&String>::new(Vec::new());
    bad = TerraneNsEffectGroupedPrintBrokenIdentity2F6566666563742D67726F757065642D7072696E740062726F6B656E::terrane_construct();
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_1: {
        '__terrane_pending_continue_1: {
            '__terrane_pending_break_1: {
                let __terrane_pending_value: () = '__terrane_pending_return_1: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_1: {
                        '__terrane_normal_1: {
                            let __terrane_error_1: TerraneError = '__terrane_catch_1: {
                                println!(
                                    "{}{}", match bad.to_string() { Ok(value) => value,
                                    Err(error) => { break '__terrane_catch_1
                                    __terrane_trace_error(error, 61 /* terrane-site: tests/integration/effect-grouped-print/case.trn:44:20-44:23 */);
                                    } },
                                    terrane_scalar_support::scalar_text(&fill_terrane_effect_grouped_print(&mut
                                    saved, source.as_ref()
                                    .expect("flow-proven available binding")))
                                );
                                break '__terrane_normal_1;
                            };
                            if __terrane_error_1.kind == TerraneErrorKind::CoercionError
                            {
                                let _ = moved
                                    .insert(source.take().expect("flow-proven availability"));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                    .expect("flow-proven available binding"))
                                );
                                println!(
                                    "{}",
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(saved
                                    .length()))
                                );
                                break '__terrane_normal_1;
                            }
                            break '__terrane_pending_error_1 __terrane_error_1;
                        }
                        break '__terrane_after_1;
                    };
                    __terrane_uncaught(__terrane_pending_error);
                };
            };
        };
    }
}
// Source: tests/integration/effect-owner-conversion/case.trn
// Namespace: effect-owner-conversion
#[derive(Clone)]
pub struct TerraneNsEffectOwnerConversionSinkIdentity2F6566666563742D6F776E65722D636F6E76657273696F6E0073696E6B<
    TerraneType54,
> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
}
impl<
    TerraneType54,
> TerraneNsEffectOwnerConversionSinkIdentity2F6566666563742D6F776E65722D636F6E76657273696F6E0073696E6B<
    TerraneType54,
> {
    pub fn terrane_construct() -> Self {
        Self {
            __terrane_phantom: std::marker::PhantomData,
        }
    }
    pub fn accept(&self, first: TerraneType54, second: TerraneType54) {
        let _ = (&first, &second);
        println!("{}", String::from("accepted"));
    }
}
fn forward_terrane_effect_owner_conversion(value: i16) -> Result<(), TerraneError> {
    let receiver: TerraneNsEffectOwnerConversionSinkIdentity2F6566666563742D6F776E65722D636F6E76657273696F6E0073696E6B<
        i8,
    >;
    receiver = TerraneNsEffectOwnerConversionSinkIdentity2F6566666563742D6F776E65722D636F6E76657273696F6E0073696E6B::<
        i8,
    >::terrane_construct();
    {
        let __terrane_shared_argument_0 = 1;
        let __terrane_shared_argument_1 = {
            let source_value = value;
            __terrane_raised_err(
                i8::try_from(source_value)
                    .map_err(|_| terrane_int_support::ArithmeticError::conversion_overflow(
                        &source_value,
                        "int16",
                        "int8",
                        "the value is outside the destination range",
                    )),

                    62 /* terrane-site: tests/integration/effect-owner-conversion/case.trn:11:25-11:30 */,
            )?
        };
        receiver.accept(__terrane_shared_argument_0, __terrane_shared_argument_1)
    };
    Ok(())
}
fn forward_alias(value: i16) -> Result<(), TerraneError> {
    let receiver: TerraneNsEffectOwnerConversionSinkIdentity2F6566666563742D6F776E65722D636F6E76657273696F6E0073696E6B<
        i8,
    >;
    let callback: std::sync::Arc<dyn Fn(i8, i8) -> () + Send + Sync>;
    receiver = TerraneNsEffectOwnerConversionSinkIdentity2F6566666563742D6F776E65722D636F6E76657273696F6E0073696E6B::<
        i8,
    >::terrane_construct();
    callback = {
        let receiver = receiver;
        std::sync::Arc::new(move |argument_0: i8, argument_1: i8| {
            receiver.accept(argument_0, argument_1)
        })
    };
    callback(
        1,
        {
            let source_value = value;
            __terrane_raised_err(
                i8::try_from(source_value)
                    .map_err(|_| terrane_int_support::ArithmeticError::conversion_overflow(
                        &source_value,
                        "int16",
                        "int8",
                        "the value is outside the destination range",
                    )),

                    63 /* terrane-site: tests/integration/effect-owner-conversion/case.trn:16:20-16:25 */,
            )?
        },
    );
    Ok(())
}
fn fill_terrane_effect_owner_conversion<'loan_arg0, 'loan_arg1: 'loan_arg0>(
    writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
    item: &'loan_arg1 String,
) -> i8 {
    println!("{}", String::from("fill"));
    {
        let __terrane_collection_argument_0 = item;
        writer.append(__terrane_collection_argument_0);
    };
    return 1;
}
fn fail_first(wide: i16) {
    let mut source: Option<String> = None;
    let mut saved: terrane_collection_support::List<&String>;
    let receiver: TerraneNsEffectOwnerConversionSinkIdentity2F6566666563742D6F776E65722D636F6E76657273696F6E0073696E6B<
        i8,
    >;
    let mut moved: Option<String> = None;
    let _ = source.insert(String::from("retained"));
    saved = terrane_collection_support::List::<&String>::new(Vec::new());
    receiver = TerraneNsEffectOwnerConversionSinkIdentity2F6566666563742D6F776E65722D636F6E76657273696F6E0073696E6B::<
        i8,
    >::terrane_construct();
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        '__terrane_pending_continue_0: {
            '__terrane_pending_break_0: {
                let __terrane_pending_value: () = '__terrane_pending_return_0: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                        '__terrane_normal_0: {
                            let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                                {
                                    let __terrane_shared_argument_0 = {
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

                                                        64 /* terrane-site: tests/integration/effect-owner-conversion/case.trn:28:33-28:37 */,
                                                );
                                            }
                                        }
                                    };
                                    let __terrane_shared_argument_1 = fill_terrane_effect_owner_conversion(
                                        &mut saved,
                                        source.as_ref().expect("flow-proven available binding"),
                                    );
                                    receiver
                                        .accept(
                                            __terrane_shared_argument_1,
                                            __terrane_shared_argument_0,
                                        )
                                };
                                break '__terrane_normal_0;
                            };
                            if __terrane_error_0.kind
                                == TerraneErrorKind::IntegerConversionOverflow
                            {
                                let _ = moved
                                    .insert(source.take().expect("flow-proven availability"));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                    .expect("flow-proven available binding"))
                                );
                                println!(
                                    "{}",
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(saved
                                    .length()))
                                );
                                break '__terrane_normal_0;
                            }
                            break '__terrane_pending_error_0 __terrane_error_0;
                        }
                        break '__terrane_after_0;
                    };
                    __terrane_uncaught(__terrane_pending_error);
                };
            };
        };
    }
}
fn test_scenario_terrane_effect_owner_conversion() -> Result<(), TerraneError> {
    __terrane_traced_err(
        forward_terrane_effect_owner_conversion(2),

            65 /* terrane-site: tests/integration/effect-owner-conversion/case.trn:35:5-35:15 */,
    )?;
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                forward_terrane_effect_owner_conversion(300), 66 /* terrane-site: tests/integration/effect-owner-conversion/case.trn:37:9-37:21 */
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
                    && __terrane_error_1.kind
                        == TerraneErrorKind::IntegerConversionOverflow
                {
                    __terrane_handled_1 = true;
                    println!("{}", String::from("caught method"));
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
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    __terrane_traced_err(
        forward_alias(2),

            67 /* terrane-site: tests/integration/effect-owner-conversion/case.trn:40:5-40:21 */,
    )?;
    let __terrane_completion_2: TerraneCompletion<()> = (|| {
        let __terrane_try_2: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                forward_alias(300), 68 /* terrane-site: tests/integration/effect-owner-conversion/case.trn:42:9-42:27 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2
                    && __terrane_error_2.kind
                        == TerraneErrorKind::IntegerConversionOverflow
                {
                    __terrane_handled_2 = true;
                    println!("{}", String::from("caught alias"));
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_2 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    fail_first(300);
    Ok(())
}
// Source: tests/integration/effect-rethrow-broad-and-lookup/case.trn
// Namespace: effect-rethrow-broad-and-lookup
fn fail(text: String) -> Result<terrane_int_support::Int, TerraneError> {
    if text.as_str() == "x" {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,

                    69 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:7:9-7:29 */,
            ),
        );
    }
    return Err(
        TerraneError::raised(
            TerraneErrorKind::DivisionByZero,

                70 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:8:5-8:27 */,
        ),
    );
}
pub trait TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572Protocol: Send + Sync {
    fn clone_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572Protocol,
    >;
    fn separate_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572Protocol,
    >;
    fn parse_int(&self, text: String) -> Result<terrane_int_support::Int, TerraneError>;
}
impl Clone
for Box<
    dyn TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572Protocol,
> {
    fn clone(&self) -> Self {
        TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572Protocol::clone_box(
            &**self,
        )
    }
}
pub struct TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572(
    Box<
        dyn TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572Protocol,
    >,
);
impl Clone
for TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572 {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572 {
    pub fn parse_int(
        &self,
        text: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        self.0.parse_int(text)
    }
}
#[derive(Clone)]
pub struct TerraneNsEffectRethrowBroadAndLookupImplementationIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000696D706C656D656E746174696F6E {}
impl TerraneNsEffectRethrowBroadAndLookupImplementationIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000696D706C656D656E746174696F6E {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn parse_int(
        &self,
        text: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        return Ok(
            __terrane_traced_err(
                fail(text),

                    71 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:15:17-15:27 */,
            )?,
        );
    }
}
impl TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572Protocol
for TerraneNsEffectRethrowBroadAndLookupImplementationIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000696D706C656D656E746174696F6E {
    fn clone_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572Protocol,
    > {
        Box::new(self.clone())
    }
    fn separate_box(
        &self,
    ) -> Box<
        dyn TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572Protocol,
    > {
        Box::new(self.clone())
    }
    fn parse_int(&self, text: String) -> Result<terrane_int_support::Int, TerraneError> {
        TerraneNsEffectRethrowBroadAndLookupImplementationIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000696D706C656D656E746174696F6E::parse_int(
            &*self,
            text,
        )
    }
}
impl From<
    TerraneNsEffectRethrowBroadAndLookupImplementationIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000696D706C656D656E746174696F6E,
>
for TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572 {
    fn from(
        value: TerraneNsEffectRethrowBroadAndLookupImplementationIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000696D706C656D656E746174696F6E,
    ) -> Self {
        Self(Box::new(value))
    }
}
fn forward_method(
    decoder: TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572,
    text: String,
) -> Result<terrane_int_support::Int, TerraneError> {
    let __terrane_completion_0: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_0: TerraneCompletion<terrane_int_support::Int> = (|| {
            return TerraneCompletion::Return({
                let __terrane_shared_argument_0 = text;
                __terrane_traced_completion!(
                    decoder.parse_int(__terrane_shared_argument_0),
                    72 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:19:17-19:40 */
                )
            });
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0
                    && __terrane_error_0.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_0 = true;
                    let __terrane_completion_1: TerraneCompletion<
                        terrane_int_support::Int,
                    > = (|| {
                        let __terrane_try_1: TerraneCompletion<
                            terrane_int_support::Int,
                        > = (|| {
                            return TerraneCompletion::Error(
                                __terrane_error_0
                                    .clone()
                                    .at(

                                            73 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:22:13-22:18 */,
                                    ),
                            );
                        })();
                        match __terrane_try_1 {
                            TerraneCompletion::Return(value) => {
                                return TerraneCompletion::Return(value);
                            }
                            TerraneCompletion::Break => return TerraneCompletion::Break,
                            TerraneCompletion::Continue => {
                                return TerraneCompletion::Continue;
                            }
                            TerraneCompletion::Normal => {}
                            TerraneCompletion::Error(__terrane_error_1) => {
                                let mut __terrane_handled_1 = false;
                                if !__terrane_handled_1 {
                                    __terrane_handled_1 = true;
                                    return TerraneCompletion::Error(
                                        __terrane_error_1
                                            .clone()
                                            .at(

                                                    74 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:24:13-24:18 */,
                                            ),
                                    );
                                }
                                if !__terrane_handled_1 {
                                    return TerraneCompletion::Error(__terrane_error_1);
                                }
                            }
                        }
                        TerraneCompletion::Normal
                    })();
                    match __terrane_completion_1 {
                        TerraneCompletion::Normal => {
                            __terrane_generated_defect(
                                "non-fallthrough try completed normally",
                            )
                        }
                        TerraneCompletion::Return(value) => {
                            return TerraneCompletion::Return(value);
                        }
                        TerraneCompletion::Error(error) => {
                            return TerraneCompletion::Error(error);
                        }
                        TerraneCompletion::Break => return TerraneCompletion::Break,
                        TerraneCompletion::Continue => {
                            __terrane_generated_defect(
                                "non-continuing try produced continue",
                            )
                        }
                    }
                }
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    return TerraneCompletion::Return(
                        terrane_int_support::Int::from(12_i128),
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
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn forward_value(
    callback: std::sync::Arc<
        dyn Fn(String) -> Result<terrane_int_support::Int, TerraneError> + Send + Sync,
    >,
    text: String,
) -> Result<terrane_int_support::Int, TerraneError> {
    let __terrane_completion_2: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_2: TerraneCompletion<terrane_int_support::Int> = (|| {
            return TerraneCompletion::Return(
                __terrane_traced_completion!(
                    callback(text), 75 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:30:17-30:33 */
                ),
            );
        })();
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2
                    && __terrane_error_2.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_2 = true;
                    return TerraneCompletion::Error(
                        __terrane_error_2
                            .clone()
                            .at(

                                    76 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:32:9-32:14 */,
                            ),
                    );
                }
                if !__terrane_handled_2 {
                    __terrane_handled_2 = true;
                    return TerraneCompletion::Return(
                        terrane_int_support::Int::from(23_i128),
                    );
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_2 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn map_lookup(key: String) -> Result<terrane_int_support::Int, TerraneError> {
    let mut counts: Option<
        terrane_collection_support::Map<String, terrane_int_support::Int>,
    > = None;
    let __terrane_completion_3: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_3: TerraneCompletion<terrane_int_support::Int> = (|| {
            let _ = counts
                .insert(
                    terrane_collection_support::Map::<
                        String,
                        terrane_int_support::Int,
                    >::new(
                        vec![
                            terrane_collection_support::Entry::new(String::from("item"),
                            terrane_int_support::Int::from(5_i128))
                        ],
                    ),
                );
            return TerraneCompletion::Return({
                let __terrane_result = {
                    let __terrane_key = &key;
                    __terrane_raised_completion!(
                        counts.as_ref().expect("flow-proven available binding")
                        .get_or_error(__terrane_key), 77 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:39:17-39:32 */
                    )
                };
                __terrane_result
            });
        })();
        match __terrane_try_3 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_3) => {
                let mut __terrane_handled_3 = false;
                if !__terrane_handled_3
                    && __terrane_error_3.kind == TerraneErrorKind::MissingKey
                {
                    __terrane_handled_3 = true;
                    let __terrane_completion_4: TerraneCompletion<
                        terrane_int_support::Int,
                    > = (|| {
                        let __terrane_try_4: TerraneCompletion<
                            terrane_int_support::Int,
                        > = (|| {
                            return TerraneCompletion::Error(
                                __terrane_error_3
                                    .clone()
                                    .at(

                                            78 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:42:13-42:18 */,
                                    ),
                            );
                        })();
                        match __terrane_try_4 {
                            TerraneCompletion::Return(value) => {
                                return TerraneCompletion::Return(value);
                            }
                            TerraneCompletion::Break => return TerraneCompletion::Break,
                            TerraneCompletion::Continue => {
                                return TerraneCompletion::Continue;
                            }
                            TerraneCompletion::Normal => {}
                            TerraneCompletion::Error(__terrane_error_4) => {
                                let mut __terrane_handled_4 = false;
                                if !__terrane_handled_4 {
                                    __terrane_handled_4 = true;
                                    return TerraneCompletion::Error(
                                        __terrane_error_4
                                            .clone()
                                            .at(

                                                    79 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:44:13-44:18 */,
                                            ),
                                    );
                                }
                                if !__terrane_handled_4 {
                                    return TerraneCompletion::Error(__terrane_error_4);
                                }
                            }
                        }
                        TerraneCompletion::Normal
                    })();
                    match __terrane_completion_4 {
                        TerraneCompletion::Normal => {
                            __terrane_generated_defect(
                                "non-fallthrough try completed normally",
                            )
                        }
                        TerraneCompletion::Return(value) => {
                            return TerraneCompletion::Return(value);
                        }
                        TerraneCompletion::Error(error) => {
                            return TerraneCompletion::Error(error);
                        }
                        TerraneCompletion::Break => return TerraneCompletion::Break,
                        TerraneCompletion::Continue => {
                            __terrane_generated_defect(
                                "non-continuing try produced continue",
                            )
                        }
                    }
                }
                if !__terrane_handled_3 {
                    return TerraneCompletion::Error(__terrane_error_3);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_3 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn list_lookup(
    index: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    let mut values: Option<terrane_collection_support::List<terrane_int_support::Int>> = None;
    let __terrane_completion_5: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_5: TerraneCompletion<terrane_int_support::Int> = (|| {
            let _ = values
                .insert(
                    terrane_collection_support::List::<
                        terrane_int_support::Int,
                    >::new(
                        vec![
                            terrane_int_support::Int::from(2_i128),
                            terrane_int_support::Int::from(3_i128)
                        ],
                    ),
                );
            return TerraneCompletion::Return({
                let __terrane_result = {
                    let __terrane_index = __terrane_raised_completion!(
                        terrane_collection_support::index_from_int(&index.clone()),
                        80 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:50:17-50:34 */
                    );
                    __terrane_raised_completion!(
                        values.as_ref().expect("flow-proven available binding")
                        .get_or_error(__terrane_index), 80 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:50:17-50:34 */
                    )
                };
                __terrane_result
            });
        })();
        match __terrane_try_5 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_5) => {
                let mut __terrane_handled_5 = false;
                if !__terrane_handled_5
                    && __terrane_error_5.kind == TerraneErrorKind::IndexError
                {
                    __terrane_handled_5 = true;
                    let __terrane_completion_6: TerraneCompletion<
                        terrane_int_support::Int,
                    > = (|| {
                        let __terrane_try_6: TerraneCompletion<
                            terrane_int_support::Int,
                        > = (|| {
                            return TerraneCompletion::Error(
                                __terrane_error_5
                                    .clone()
                                    .at(

                                            81 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:53:13-53:18 */,
                                    ),
                            );
                        })();
                        match __terrane_try_6 {
                            TerraneCompletion::Return(value) => {
                                return TerraneCompletion::Return(value);
                            }
                            TerraneCompletion::Break => return TerraneCompletion::Break,
                            TerraneCompletion::Continue => {
                                return TerraneCompletion::Continue;
                            }
                            TerraneCompletion::Normal => {}
                            TerraneCompletion::Error(__terrane_error_6) => {
                                let mut __terrane_handled_6 = false;
                                if !__terrane_handled_6 {
                                    __terrane_handled_6 = true;
                                    return TerraneCompletion::Error(
                                        __terrane_error_6
                                            .clone()
                                            .at(

                                                    82 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:55:13-55:18 */,
                                            ),
                                    );
                                }
                                if !__terrane_handled_6 {
                                    return TerraneCompletion::Error(__terrane_error_6);
                                }
                            }
                        }
                        TerraneCompletion::Normal
                    })();
                    match __terrane_completion_6 {
                        TerraneCompletion::Normal => {
                            __terrane_generated_defect(
                                "non-fallthrough try completed normally",
                            )
                        }
                        TerraneCompletion::Return(value) => {
                            return TerraneCompletion::Return(value);
                        }
                        TerraneCompletion::Error(error) => {
                            return TerraneCompletion::Error(error);
                        }
                        TerraneCompletion::Break => return TerraneCompletion::Break,
                        TerraneCompletion::Continue => {
                            __terrane_generated_defect(
                                "non-continuing try produced continue",
                            )
                        }
                    }
                }
                if !__terrane_handled_5 {
                    return TerraneCompletion::Error(__terrane_error_5);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_5 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn checked_lookup(index: terrane_int_support::Int) -> Option<terrane_int_support::Int> {
    let mut values: Option<terrane_collection_support::List<terrane_int_support::Int>> = None;
    let __terrane_completion_7: TerraneCompletion<Option<terrane_int_support::Int>> = (||
    {
        let __terrane_try_7: TerraneCompletion<Option<terrane_int_support::Int>> = (|| {
            let _ = values
                .insert(
                    terrane_collection_support::List::<
                        terrane_int_support::Int,
                    >::new(
                        vec![
                            terrane_int_support::Int::from(1_i128),
                            terrane_int_support::Int::from(2_i128)
                        ],
                    ),
                );
            return TerraneCompletion::Return({
                let __terrane_result = match terrane_collection_support::index_from_int(
                        &index.clone(),
                    )
                    .ok()
                {
                    Some(index) => {
                        values
                            .as_ref()
                            .expect("flow-proven available binding")
                            .get(index)
                            .cloned()
                    }
                    None => None,
                };
                __terrane_result
            });
        })();
        match __terrane_try_7 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_7) => {
                let mut __terrane_handled_7 = false;
                if !__terrane_handled_7
                    && __terrane_error_7.kind == TerraneErrorKind::IndexError
                {
                    __terrane_handled_7 = true;
                    return TerraneCompletion::Error(
                        __terrane_error_7
                            .clone()
                            .at(

                                    83 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:63:9-63:14 */,
                            ),
                    );
                }
                if !__terrane_handled_7 {
                    return TerraneCompletion::Error(__terrane_error_7);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_7 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn test_scenario_terrane_effect_rethrow_broad_and_lookup() -> Result<(), TerraneError> {
    let decoder: TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572;
    let checked: std::sync::Arc<
        dyn Fn(
            terrane_int_support::Int,
        ) -> Option<terrane_int_support::Int> + Send + Sync,
    >;
    decoder = <TerraneNsEffectRethrowBroadAndLookupParserIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000706172736572>::from(
        TerraneNsEffectRethrowBroadAndLookupImplementationIdentity2F6566666563742D72657468726F772D62726F61642D616E642D6C6F6F6B757000696D706C656D656E746174696F6E::terrane_construct(),
    );
    let __terrane_completion_8: TerraneCompletion<()> = (|| {
        let __terrane_try_8: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(forward_method(decoder
                .clone(), String::from("x")), 84 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:69:17-69:45 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_8 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_8) => {
                let mut __terrane_handled_8 = false;
                if !__terrane_handled_8
                    && __terrane_error_8.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_8 = true;
                    println!("{}", String::from("interface rethrow"));
                }
                if !__terrane_handled_8 {
                    return TerraneCompletion::Error(__terrane_error_8);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_8 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(forward_method(decoder,
        String::from("y")), 85 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:72:13-72:41 */) ?)
    );
    let __terrane_completion_9: TerraneCompletion<()> = (|| {
        let __terrane_try_9: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(forward_value(std::sync::Arc::new(fail),
                String::from("x")), 86 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:74:17-74:41 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_9 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_9) => {
                let mut __terrane_handled_9 = false;
                if !__terrane_handled_9
                    && __terrane_error_9.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_9 = true;
                    println!("{}", String::from("parameter rethrow"));
                }
                if !__terrane_handled_9 {
                    return TerraneCompletion::Error(__terrane_error_9);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_9 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(forward_value(std::sync::Arc::new(fail),
        String::from("y")), 87 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:77:13-77:37 */) ?)
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(map_lookup(String::from("item")),
        88 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:78:13-78:31 */) ?)
    );
    let __terrane_completion_10: TerraneCompletion<()> = (|| {
        let __terrane_try_10: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(map_lookup(String::from("absent")),
                89 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:80:17-80:37 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_10 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_10) => {
                let mut __terrane_handled_10 = false;
                if !__terrane_handled_10
                    && __terrane_error_10.kind == TerraneErrorKind::MissingKey
                {
                    __terrane_handled_10 = true;
                    println!("{}", String::from("map rethrow"));
                }
                if !__terrane_handled_10 {
                    return TerraneCompletion::Error(__terrane_error_10);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_10 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(list_lookup(terrane_int_support::Int::from(0_i128)),
        90 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:83:13-83:27 */) ?)
    );
    let __terrane_completion_11: TerraneCompletion<()> = (|| {
        let __terrane_try_11: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(list_lookup(terrane_int_support::Int::from(7_i128)),
                91 /* terrane-site: tests/integration/effect-rethrow-broad-and-lookup/case.trn:85:17-85:31 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_11 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_11) => {
                let mut __terrane_handled_11 = false;
                if !__terrane_handled_11
                    && __terrane_error_11.kind == TerraneErrorKind::IndexError
                {
                    __terrane_handled_11 = true;
                    println!("{}", String::from("list rethrow"));
                }
                if !__terrane_handled_11 {
                    return TerraneCompletion::Error(__terrane_error_11);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_11 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    checked = std::sync::Arc::new(checked_lookup);
    if checked(terrane_int_support::Int::from(7_i128)).is_none() {
        println!("{}", String::from("checked miss"));
    }
    Ok(())
}
// Source: tests/integration/effect-rethrow-fixed/case.trn
// Namespace: effect-rethrow-fixed
fn binary_overflow(value: i8) -> Result<(), TerraneError> {
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            let mut __terrane_completion_1: TerraneCompletion<()> = (|| {
                let __terrane_try_1: TerraneCompletion<()> = (|| {
                    println!(
                        "{}",
                        terrane_scalar_support::scalar_text(&__terrane_raised_completion!(terrane_int_support::fixed_addition(value,
                        1), 92 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:7:20-7:29 */))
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
                                == TerraneErrorKind::ArithmeticOverflow
                        {
                            __terrane_handled_1 = true;
                            println!("{}", String::from("binary inner"));
                            return TerraneCompletion::Error(
                                __terrane_error_1
                                    .clone()
                                    .at(

                                            93 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:10:13-10:18 */,
                                    ),
                            );
                        }
                        if !__terrane_handled_1 {
                            return TerraneCompletion::Error(__terrane_error_1);
                        }
                    }
                }
                TerraneCompletion::Normal
            })();
            let __terrane_finally_1: TerraneCompletion<()> = (|| {
                println!("{}", String::from("binary cleanup"));
                TerraneCompletion::Normal
            })();
            match __terrane_finally_1 {
                TerraneCompletion::Normal => {}
                replacement => __terrane_completion_1 = replacement,
            }
            match __terrane_completion_1 {
                TerraneCompletion::Normal => {}
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Error(error) => return TerraneCompletion::Error(error),
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => {
                    __terrane_generated_defect("non-continuing try produced continue")
                }
            }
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
                    && __terrane_error_0.kind == TerraneErrorKind::ArithmeticOverflow
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("binary outer"));
                    return TerraneCompletion::Error(
                        __terrane_error_0
                            .clone()
                            .at(

                                    94 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:15:9-15:14 */,
                            ),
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
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    Ok(())
}
fn binary_division(value: u8) -> Result<(), TerraneError> {
    let __terrane_completion_2: TerraneCompletion<()> = (|| {
        let __terrane_try_2: TerraneCompletion<()> = (|| {
            let __terrane_completion_3: TerraneCompletion<()> = (|| {
                let __terrane_try_3: TerraneCompletion<()> = (|| {
                    println!(
                        "{}",
                        terrane_scalar_support::scalar_text(&__terrane_raised_completion!(terrane_int_support::fixed_division(1,
                        value), 95 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:20:20-20:29 */))
                    );
                    TerraneCompletion::Normal
                })();
                match __terrane_try_3 {
                    TerraneCompletion::Return(value) => {
                        return TerraneCompletion::Return(value);
                    }
                    TerraneCompletion::Break => return TerraneCompletion::Break,
                    TerraneCompletion::Continue => return TerraneCompletion::Continue,
                    TerraneCompletion::Normal => {}
                    TerraneCompletion::Error(__terrane_error_3) => {
                        let mut __terrane_handled_3 = false;
                        if !__terrane_handled_3 {
                            __terrane_handled_3 = true;
                            println!("{}", String::from("divide inner"));
                            return TerraneCompletion::Error(
                                __terrane_error_3
                                    .clone()
                                    .at(

                                            96 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:23:13-23:18 */,
                                    ),
                            );
                        }
                        if !__terrane_handled_3 {
                            return TerraneCompletion::Error(__terrane_error_3);
                        }
                    }
                }
                TerraneCompletion::Normal
            })();
            match __terrane_completion_3 {
                TerraneCompletion::Normal => {}
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Error(error) => return TerraneCompletion::Error(error),
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => {
                    __terrane_generated_defect("non-continuing try produced continue")
                }
            }
            TerraneCompletion::Normal
        })();
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2
                    && __terrane_error_2.kind == TerraneErrorKind::DivisionByZero
                {
                    __terrane_handled_2 = true;
                    println!("{}", String::from("divide outer"));
                    return TerraneCompletion::Error(
                        __terrane_error_2
                            .clone()
                            .at(

                                    97 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:26:9-26:14 */,
                            ),
                    );
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_2 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    Ok(())
}
fn method_overflow(value: i8) -> Result<(), TerraneError> {
    let __terrane_completion_4: TerraneCompletion<()> = (|| {
        let __terrane_try_4: TerraneCompletion<()> = (|| {
            let __terrane_completion_5: TerraneCompletion<()> = (|| {
                let __terrane_try_5: TerraneCompletion<()> = (|| {
                    println!(
                        "{}",
                        terrane_scalar_support::scalar_text(&__terrane_raised_completion!(terrane_int_support::fixed_addition(value,
                        1), 98 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:31:21-31:35 */))
                    );
                    TerraneCompletion::Normal
                })();
                match __terrane_try_5 {
                    TerraneCompletion::Return(value) => {
                        return TerraneCompletion::Return(value);
                    }
                    TerraneCompletion::Break => return TerraneCompletion::Break,
                    TerraneCompletion::Continue => return TerraneCompletion::Continue,
                    TerraneCompletion::Normal => {}
                    TerraneCompletion::Error(__terrane_error_5) => {
                        let mut __terrane_handled_5 = false;
                        if !__terrane_handled_5
                            && (__terrane_error_5.kind
                                == TerraneErrorKind::DivisionByZero
                                || __terrane_error_5.kind
                                    == TerraneErrorKind::ArithmeticOverflow)
                        {
                            __terrane_handled_5 = true;
                            println!("{}", String::from("method inner"));
                            return TerraneCompletion::Error(
                                __terrane_error_5
                                    .clone()
                                    .at(

                                            99 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:34:13-34:18 */,
                                    ),
                            );
                        }
                        if !__terrane_handled_5 {
                            return TerraneCompletion::Error(__terrane_error_5);
                        }
                    }
                }
                TerraneCompletion::Normal
            })();
            match __terrane_completion_5 {
                TerraneCompletion::Normal => {}
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Error(error) => return TerraneCompletion::Error(error),
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => {
                    __terrane_generated_defect("non-continuing try produced continue")
                }
            }
            TerraneCompletion::Normal
        })();
        match __terrane_try_4 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_4) => {
                let mut __terrane_handled_4 = false;
                if !__terrane_handled_4 {
                    __terrane_handled_4 = true;
                    println!("{}", String::from("method outer"));
                    return TerraneCompletion::Error(
                        __terrane_error_4
                            .clone()
                            .at(

                                    100 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:37:9-37:14 */,
                            ),
                    );
                }
                if !__terrane_handled_4 {
                    return TerraneCompletion::Error(__terrane_error_4);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_4 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    Ok(())
}
fn checked_division(value: i8, divisor: i8) -> Result<(), TerraneError> {
    let __terrane_completion_6: TerraneCompletion<()> = (|| {
        let __terrane_try_6: TerraneCompletion<()> = (|| {
            if __terrane_raised_completion!(
                terrane_int_support::fixed_division_checked(value, divisor),
                101 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:41:13-41:42 */
            )
                .is_none()
            {
                println!("{}", String::from("checked overflow"));
            }
            TerraneCompletion::Normal
        })();
        match __terrane_try_6 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_6) => {
                let mut __terrane_handled_6 = false;
                if !__terrane_handled_6 {
                    __terrane_handled_6 = true;
                    return TerraneCompletion::Error(
                        __terrane_error_6
                            .clone()
                            .at(

                                    102 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:44:9-44:14 */,
                            ),
                    );
                }
                if !__terrane_handled_6 {
                    return TerraneCompletion::Error(__terrane_error_6);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_6 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    Ok(())
}
fn checked_shift(value: i8, count: i8) -> Result<(), TerraneError> {
    let __terrane_completion_7: TerraneCompletion<()> = (|| {
        let __terrane_try_7: TerraneCompletion<()> = (|| {
            if __terrane_raised_completion!(
                terrane_int_support::fixed_shift_right_checked(value, &count),
                103 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:48:13-48:45 */
            )
                .is_none()
            {
                println!("{}", String::from("checked width"));
            }
            TerraneCompletion::Normal
        })();
        match __terrane_try_7 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_7) => {
                let mut __terrane_handled_7 = false;
                if !__terrane_handled_7 {
                    __terrane_handled_7 = true;
                    return TerraneCompletion::Error(
                        __terrane_error_7
                            .clone()
                            .at(

                                    104 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:51:9-51:14 */,
                            ),
                    );
                }
                if !__terrane_handled_7 {
                    return TerraneCompletion::Error(__terrane_error_7);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_7 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    Ok(())
}
fn handled(value: i8) -> i8 {
    let __terrane_completion_8: TerraneCompletion<i8> = (|| {
        let __terrane_try_8: TerraneCompletion<i8> = (|| {
            return TerraneCompletion::Return(
                __terrane_raised_completion!(
                    terrane_int_support::fixed_addition(value, 1),
                    105 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:55:16-55:25 */
                ),
            );
        })();
        match __terrane_try_8 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_8) => {
                let mut __terrane_handled_8 = false;
                if !__terrane_handled_8
                    && __terrane_error_8.kind == TerraneErrorKind::ArithmeticOverflow
                {
                    __terrane_handled_8 = true;
                    return TerraneCompletion::Return(0);
                }
                if !__terrane_handled_8 {
                    return TerraneCompletion::Error(__terrane_error_8);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_8 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn plain(value: i8) -> i8 {
    return __terrane_raised(
        terrane_int_support::fixed_addition(value, 1),

            106 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:60:12-60:21 */,
    );
}
fn test_scenario_terrane_effect_rethrow_fixed() -> Result<(), TerraneError> {
    let local_handler: std::sync::Arc<dyn Fn(i8) -> i8 + Send + Sync>;
    let ordinary: std::sync::Arc<dyn Fn(i8) -> i8 + Send + Sync>;
    let __terrane_completion_9: TerraneCompletion<()> = (|| {
        let __terrane_try_9: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                binary_overflow(127), 107 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:64:9-64:29 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_9 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_9) => {
                let mut __terrane_handled_9 = false;
                if !__terrane_handled_9
                    && __terrane_error_9.kind == TerraneErrorKind::ArithmeticOverflow
                {
                    __terrane_handled_9 = true;
                    println!("{}", String::from("binary caller"));
                }
                if !__terrane_handled_9 {
                    return TerraneCompletion::Error(__terrane_error_9);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_9 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_10: TerraneCompletion<()> = (|| {
        let __terrane_try_10: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                binary_division(0), 108 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:68:9-68:27 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_10 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_10) => {
                let mut __terrane_handled_10 = false;
                if !__terrane_handled_10
                    && __terrane_error_10.kind == TerraneErrorKind::DivisionByZero
                {
                    __terrane_handled_10 = true;
                    println!("{}", String::from("divide caller"));
                }
                if !__terrane_handled_10 {
                    return TerraneCompletion::Error(__terrane_error_10);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_10 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_11: TerraneCompletion<()> = (|| {
        let __terrane_try_11: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                method_overflow(127), 109 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:72:9-72:29 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_11 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_11) => {
                let mut __terrane_handled_11 = false;
                if !__terrane_handled_11
                    && __terrane_error_11.kind == TerraneErrorKind::ArithmeticOverflow
                {
                    __terrane_handled_11 = true;
                    println!("{}", String::from("method caller"));
                }
                if !__terrane_handled_11 {
                    return TerraneCompletion::Error(__terrane_error_11);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_11 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    __terrane_traced_err(
        checked_division(-128, -1),

            110 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:75:5-75:31 */,
    )?;
    let __terrane_completion_12: TerraneCompletion<()> = (|| {
        let __terrane_try_12: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                checked_division(1, 0), 111 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:77:9-77:31 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_12 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_12) => {
                let mut __terrane_handled_12 = false;
                if !__terrane_handled_12
                    && __terrane_error_12.kind == TerraneErrorKind::DivisionByZero
                {
                    __terrane_handled_12 = true;
                    println!("{}", String::from("checked divide caller"));
                }
                if !__terrane_handled_12 {
                    return TerraneCompletion::Error(__terrane_error_12);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_12 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    __terrane_traced_err(
        checked_shift(1, 8),

            112 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:80:5-80:24 */,
    )?;
    let __terrane_completion_13: TerraneCompletion<()> = (|| {
        let __terrane_try_13: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                checked_shift(1, - 1), 113 /* terrane-site: tests/integration/effect-rethrow-fixed/case.trn:82:9-82:29 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_13 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_13) => {
                let mut __terrane_handled_13 = false;
                if !__terrane_handled_13
                    && __terrane_error_13.kind == TerraneErrorKind::NegativeShiftCount
                {
                    __terrane_handled_13 = true;
                    println!("{}", String::from("checked shift caller"));
                }
                if !__terrane_handled_13 {
                    return TerraneCompletion::Error(__terrane_error_13);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_13 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    local_handler = std::sync::Arc::new(handled);
    ordinary = std::sync::Arc::new(plain);
    println!("{}", terrane_scalar_support::scalar_text(&local_handler(127)));
    println!("{}", terrane_scalar_support::scalar_text(&ordinary(5)));
    Ok(())
}
// Source: tests/integration/effect-throw-payload-handled/case.trn
// Namespace: effect-throw-payload-handled
#[derive(Clone)]
pub struct Problem {
    pub message: String,
}
impl Problem {
    pub fn terrane_construct(n: i8) -> Self {
        let mut __terrane_constructed_value = Self {
            message: String::from("oops"),
        };
        __terrane_constructed_value.construct(n);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, n: i8) {
        println!("{}", terrane_scalar_support::scalar_text(&n));
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
pub trait ProtocolProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn ProtocolProtocol>;
    fn separate_box(&self) -> Box<dyn ProtocolProtocol>;
    fn run(&self, text: String);
}
impl Clone for Box<dyn ProtocolProtocol> {
    fn clone(&self) -> Self {
        ProtocolProtocol::clone_box(&**self)
    }
}
pub struct Protocol(Box<dyn ProtocolProtocol>);
impl Clone for Protocol {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl Protocol {
    pub fn run(&self, text: String) {
        self.0.run(text)
    }
}
#[derive(Clone)]
pub struct TerraneNsEffectThrowPayloadHandledImplementationIdentity2F6566666563742D7468726F772D7061796C6F61642D68616E646C656400696D706C656D656E746174696F6E {}
impl TerraneNsEffectThrowPayloadHandledImplementationIdentity2F6566666563742D7468726F772D7061796C6F61642D68616E646C656400696D706C656D656E746174696F6E {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn run(&self, text: String) {
        let __terrane_completion_0: TerraneCompletion<()> = (|| {
            let __terrane_try_0: TerraneCompletion<()> = (|| {
                return TerraneCompletion::Error({
                    let value = Problem::terrane_construct(
                        __terrane_raised_completion!(
                            terrane_int_support::coerce:: < i8 >
                            (&__terrane_raised_completion!(terrane_int_support::parse_radix(&text,
                            &16), 115 /* terrane-site: tests/integration/effect-throw-payload-handled/case.trn:17:29-17:43 */)),
                            115 /* terrane-site: tests/integration/effect-throw-payload-handled/case.trn:17:29-17:43 */
                        ),
                    );
                    let rendered = value.render();
                    let original = &value.message;
                    let (message, rendered) = if &rendered == original {
                        (rendered, None)
                    } else {
                        (original.clone(), Some(rendered))
                    };
                    TerraneError::raised_with_rendered_message(
                        TerraneErrorKind::Custom(DescriptorId(0)),
                        message,
                        rendered,

                            114 /* terrane-site: tests/integration/effect-throw-payload-handled/case.trn:17:13-17:44 */,
                    )
                });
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
                    if !__terrane_handled_0
                        && __terrane_error_0.kind
                            == TerraneErrorKind::Custom(DescriptorId(0))
                    {
                        __terrane_handled_0 = true;
                        println!("{}", String::from("problem handler"));
                    }
                    if !__terrane_handled_0
                        && __terrane_error_0.kind == TerraneErrorKind::CoercionError
                    {
                        __terrane_handled_0 = true;
                        println!("{}", String::from("radix handler"));
                    }
                    if !__terrane_handled_0
                        && __terrane_error_0.kind
                            == TerraneErrorKind::IntegerConversionOverflow
                    {
                        __terrane_handled_0 = true;
                        println!("{}", String::from("conversion handler"));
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
    }
}
impl ProtocolProtocol
for TerraneNsEffectThrowPayloadHandledImplementationIdentity2F6566666563742D7468726F772D7061796C6F61642D68616E646C656400696D706C656D656E746174696F6E {
    fn clone_box(&self) -> Box<dyn ProtocolProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn ProtocolProtocol> {
        Box::new(self.clone())
    }
    fn run(&self, text: String) {
        TerraneNsEffectThrowPayloadHandledImplementationIdentity2F6566666563742D7468726F772D7061796C6F61642D68616E646C656400696D706C656D656E746174696F6E::run(
            &*self,
            text,
        )
    }
}
impl From<
    TerraneNsEffectThrowPayloadHandledImplementationIdentity2F6566666563742D7468726F772D7061796C6F61642D68616E646C656400696D706C656D656E746174696F6E,
> for Protocol {
    fn from(
        value: TerraneNsEffectThrowPayloadHandledImplementationIdentity2F6566666563742D7468726F772D7061796C6F61642D68616E646C656400696D706C656D656E746174696F6E,
    ) -> Self {
        Self(Box::new(value))
    }
}
fn test_scenario_terrane_effect_throw_payload_handled() {
    let test: Protocol;
    test = <Protocol>::from(
        TerraneNsEffectThrowPayloadHandledImplementationIdentity2F6566666563742D7468726F772D7061796C6F61642D68616E646C656400696D706C656D656E746174696F6E::terrane_construct(),
    );
    {
        let __terrane_shared_argument_0 = String::from("2");
        test.run(__terrane_shared_argument_0)
    };
    {
        let __terrane_shared_argument_0 = String::from("x");
        test.run(__terrane_shared_argument_0)
    };
    {
        let __terrane_shared_argument_0 = String::from("12c");
        test.run(__terrane_shared_argument_0)
    };
}
// Source: tests/integration/finalizer-ownership-routes/case.trn
// Namespace: finalizer-ownership-routes
fn trial_terrane_finalizer_ownership_routes(
    leave: bool,
    replace: bool,
) -> terrane_int_support::Int {
    let mut retained: Option<String> = None;
    let first: String;
    let next: String;
    let mut view: &String;
    let mut moved: Option<String> = None;
    let _ = retained.insert(String::from("retained"));
    first = String::from("first");
    next = String::from("next");
    view = &first;
    println!("{}", terrane_scalar_support::scalar_text(&* view));
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        '__terrane_pending_continue_0: {
            '__terrane_pending_break_0: {
                let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_0: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                        if leave {
                            let _ = moved
                                .insert(retained.take().expect("flow-proven availability"));
                            println!(
                                "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                .expect("flow-proven available binding"))
                            );
                            break '__terrane_pending_return_0 terrane_int_support::Int::from(
                                11_i128,
                            );
                        }
                        println!("{}", String::from("work"));
                        #[allow(unused_labels, unreachable_code)]
                        '__terrane_after_1: {
                            let __terrane_completion_1: TerraneCompletion<
                                terrane_int_support::Int,
                            > = '__terrane_completion_1: {
                                if replace {
                                    break '__terrane_completion_1 TerraneCompletion::Return(
                                        terrane_int_support::Int::from(22_i128),
                                    );
                                }
                                TerraneCompletion::Normal
                            };
                            view = &next;
                            let _ = &view;
                            println!("{}", terrane_scalar_support::scalar_text(&* view));
                            match __terrane_completion_1 {
                                TerraneCompletion::Normal => {}
                                TerraneCompletion::Return(__terrane_pending_value) => {
                                    return __terrane_pending_value;
                                }
                                _ => {
                                    __terrane_generated_defect(
                                        "unexpected inline try completion",
                                    )
                                }
                            }
                        }
                        break '__terrane_after_0;
                    };
                };
                #[allow(unused_labels, unreachable_code)]
                '__terrane_after_2: {
                    let __terrane_completion_2: TerraneCompletion<
                        terrane_int_support::Int,
                    > = '__terrane_completion_2: {
                        if replace {
                            break '__terrane_completion_2 TerraneCompletion::Return(
                                terrane_int_support::Int::from(22_i128),
                            );
                        }
                        TerraneCompletion::Normal
                    };
                    view = &next;
                    let _ = &view;
                    println!("{}", terrane_scalar_support::scalar_text(&* view));
                    match __terrane_completion_2 {
                        TerraneCompletion::Normal => {}
                        TerraneCompletion::Return(__terrane_pending_value) => {
                            return __terrane_pending_value;
                        }
                        _ => {
                            __terrane_generated_defect(
                                "unexpected inline try completion",
                            )
                        }
                    }
                }
                return __terrane_pending_value;
            };
        };
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&retained.as_ref()
        .expect("flow-proven available binding"))
    );
    return terrane_int_support::Int::from(33_i128);
}
#[derive(Clone)]
pub struct TerraneNsFinalizerOwnershipRoutesRecordIdentity2F66696E616C697A65722D6F776E6572736869702D726F75746573007265636F7264 {
    pub value: String,
}
impl TerraneNsFinalizerOwnershipRoutesRecordIdentity2F66696E616C697A65722D6F776E6572736869702D726F75746573007265636F7264 {
    pub fn terrane_construct() -> Self {
        Self {
            value: String::from("field"),
        }
    }
}
fn moved_field(leave: bool) -> terrane_int_support::Int {
    let owned: TerraneNsFinalizerOwnershipRoutesRecordIdentity2F66696E616C697A65722D6F776E6572736869702D726F75746573007265636F7264;
    let taken: String;
    owned = TerraneNsFinalizerOwnershipRoutesRecordIdentity2F66696E616C697A65722D6F776E6572736869702D726F75746573007265636F7264::terrane_construct();
    taken = owned.value;
    println!("{}", terrane_scalar_support::scalar_text(&taken));
    let mut __terrane_completion_3: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_3: TerraneCompletion<terrane_int_support::Int> = (|| {
            if leave {
                return TerraneCompletion::Return(
                    terrane_int_support::Int::from(44_i128),
                );
            }
            println!("{}", String::from("field work"));
            TerraneCompletion::Normal
        })();
        match __terrane_try_3 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_3) => {
                let mut __terrane_handled_3 = false;
                if !__terrane_handled_3 {
                    return TerraneCompletion::Error(__terrane_error_3);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_3: TerraneCompletion<terrane_int_support::Int> = (|| {
        let mut __terrane_completion_4: TerraneCompletion<terrane_int_support::Int> = (||
        {
            let __terrane_try_4: TerraneCompletion<terrane_int_support::Int> = (|| {
                println!("{}", String::from("field cleanup"));
                TerraneCompletion::Normal
            })();
            match __terrane_try_4 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_4) => {
                    let mut __terrane_handled_4 = false;
                    if !__terrane_handled_4 {
                        return TerraneCompletion::Error(__terrane_error_4);
                    }
                }
            }
            TerraneCompletion::Normal
        })();
        let __terrane_finally_4: TerraneCompletion<terrane_int_support::Int> = (|| {
            println!("{}", String::from("field cleanup inner"));
            TerraneCompletion::Normal
        })();
        match __terrane_finally_4 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_4 = replacement,
        }
        match __terrane_completion_4 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Error(error) => return TerraneCompletion::Error(error),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => {
                __terrane_generated_defect("non-continuing try produced continue")
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_finally_3 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_3 = replacement,
    }
    match __terrane_completion_3 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    return terrane_int_support::Int::from(55_i128);
}
#[derive(Clone)]
pub struct Wrapper {
    pub item: Option<
        TerraneNsFinalizerOwnershipRoutesRecordIdentity2F66696E616C697A65722D6F776E6572736869702D726F75746573007265636F7264,
    >,
}
impl Wrapper {
    pub fn terrane_construct(stop: bool) -> Self {
        let mut __terrane_constructed_value = Self { item: None };
        __terrane_constructed_value.construct(stop);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, stop: bool) {
        let mut __terrane_completion_5: TerraneCompletion<()> = (|| {
            let __terrane_try_5: TerraneCompletion<()> = (|| {
                if stop {
                    return TerraneCompletion::Return(());
                }
                TerraneCompletion::Normal
            })();
            match __terrane_try_5 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_5) => {
                    let mut __terrane_handled_5 = false;
                    if !__terrane_handled_5 {
                        return TerraneCompletion::Error(__terrane_error_5);
                    }
                }
            }
            TerraneCompletion::Normal
        })();
        let __terrane_finally_5: TerraneCompletion<()> = (|| {
            let mut __terrane_completion_6: TerraneCompletion<()> = (|| {
                let __terrane_try_6: TerraneCompletion<()> = (|| {
                    println!("{}", String::from("construct"));
                    TerraneCompletion::Normal
                })();
                match __terrane_try_6 {
                    TerraneCompletion::Return(value) => {
                        return TerraneCompletion::Return(value);
                    }
                    TerraneCompletion::Break => return TerraneCompletion::Break,
                    TerraneCompletion::Continue => return TerraneCompletion::Continue,
                    TerraneCompletion::Normal => {}
                    TerraneCompletion::Error(__terrane_error_6) => {
                        let mut __terrane_handled_6 = false;
                        if !__terrane_handled_6 {
                            return TerraneCompletion::Error(__terrane_error_6);
                        }
                    }
                }
                TerraneCompletion::Normal
            })();
            let __terrane_finally_6: TerraneCompletion<()> = (|| {
                {
                    let __terrane_value: TerraneNsFinalizerOwnershipRoutesRecordIdentity2F66696E616C697A65722D6F776E6572736869702D726F75746573007265636F7264 = TerraneNsFinalizerOwnershipRoutesRecordIdentity2F66696E616C697A65722D6F776E6572736869702D726F75746573007265636F7264::terrane_construct();
                    self.item = Some(__terrane_value);
                }
                TerraneCompletion::Normal
            })();
            match __terrane_finally_6 {
                TerraneCompletion::Normal => {}
                replacement => __terrane_completion_6 = replacement,
            }
            match __terrane_completion_6 {
                TerraneCompletion::Normal => {}
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Error(error) => return TerraneCompletion::Error(error),
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => {
                    __terrane_generated_defect("non-continuing try produced continue")
                }
            }
            TerraneCompletion::Normal
        })();
        match __terrane_finally_5 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_5 = replacement,
        }
        match __terrane_completion_5 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break | TerraneCompletion::Continue => {
                __terrane_generated_defect("loop control escaped a non-loop try")
            }
        }
    }
    pub fn observe(&self) -> String {
        return self.item.as_ref().expect("required field initialized").value.clone();
    }
}
fn test_scenario_terrane_finalizer_ownership_routes() {
    let first_wrapper: Wrapper;
    let second_wrapper: Wrapper;
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&trial_terrane_finalizer_ownership_routes(true,
        false))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&trial_terrane_finalizer_ownership_routes(false,
        false))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&trial_terrane_finalizer_ownership_routes(true,
        true))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&trial_terrane_finalizer_ownership_routes(false,
        true))
    );
    println!("{}", terrane_scalar_support::scalar_text(&moved_field(true)));
    println!("{}", terrane_scalar_support::scalar_text(&moved_field(false)));
    first_wrapper = Wrapper::terrane_construct(true);
    println!("{}", terrane_scalar_support::scalar_text(&first_wrapper.observe()));
    second_wrapper = Wrapper::terrane_construct(false);
    println!("{}", terrane_scalar_support::scalar_text(&second_wrapper.observe()));
}
// Source: tests/integration/finalizer-reaching-versions/case.trn
// Namespace: finalizer-reaching-versions
fn transferred(leave: bool, replace: bool) -> terrane_int_support::Int {
    let markers: terrane_collection_support::List<terrane_int_support::Int>;
    let owner: String;
    let view: &String;
    let mut taken: Option<String> = None;
    markers = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(1_i128),
            terrane_int_support::Int::from(2_i128)
        ],
    );
    owner = String::from("owned");
    view = &owner;
    println!("{}", terrane_scalar_support::scalar_text(&* view));
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        let __terrane_completion_0: TerraneCompletion<terrane_int_support::Int> = '__terrane_completion_0: {
            if leave {
                break '__terrane_completion_0 TerraneCompletion::Return(
                    terrane_int_support::Int::from(11_i128),
                );
            }
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(markers
                .length()))
            );
            TerraneCompletion::Normal
        };
        #[allow(unused_labels, unreachable_code)]
        '__terrane_after_1: {
            let __terrane_completion_1: TerraneCompletion<terrane_int_support::Int> = '__terrane_completion_1: {
                if replace {
                    break '__terrane_completion_1 TerraneCompletion::Return(
                        terrane_int_support::Int::from(22_i128),
                    );
                }
                println!(
                    "{}",
                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(markers
                    .length()))
                );
                TerraneCompletion::Normal
            };
            let _ = taken.insert(owner);
            println!(
                "{}", terrane_scalar_support::scalar_text(&taken.as_ref()
                .expect("flow-proven available binding"))
            );
            match __terrane_completion_1 {
                TerraneCompletion::Normal => {}
                TerraneCompletion::Return(__terrane_pending_value) => {
                    return __terrane_pending_value;
                }
                _ => __terrane_generated_defect("unexpected inline try completion"),
            }
        }
        match __terrane_completion_0 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(__terrane_pending_value) => {
                return __terrane_pending_value;
            }
            _ => __terrane_generated_defect("unexpected inline try completion"),
        }
    }
    return terrane_int_support::Int::from(33_i128);
}
fn retargeted(leave: bool, rewrite: bool) -> terrane_int_support::Int {
    let first: String;
    let next: String;
    let spare: String;
    let mut view: &String;
    let taken: String;
    first = String::from("first");
    next = String::from("next");
    spare = String::from("spare");
    view = &first;
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_2: {
        '__terrane_pending_continue_2: {
            '__terrane_pending_break_2: {
                let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_2: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_2: {
                        if leave {
                            view = &next;
                            break '__terrane_pending_return_2 terrane_int_support::Int::from(
                                44_i128,
                            );
                        }
                        #[allow(unused_labels, unreachable_code)]
                        '__terrane_after_3: {
                            '__terrane_pending_continue_3: {
                                '__terrane_pending_break_3: {
                                    let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_3: {
                                        let __terrane_pending_error: TerraneError = '__terrane_pending_error_3: {
                                            println!(
                                                "{}", terrane_scalar_support::scalar_text(&* view)
                                            );
                                            if rewrite {
                                                view = &spare;
                                                let _ = &view;
                                            }
                                            println!("{}", String::from("cleanup"));
                                            break '__terrane_after_3;
                                        };
                                    };
                                };
                            };
                        }
                        break '__terrane_after_2;
                    };
                };
                #[allow(unused_labels, unreachable_code)]
                '__terrane_after_4: {
                    '__terrane_pending_continue_4: {
                        '__terrane_pending_break_4: {
                            let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_4: {
                                let __terrane_pending_error: TerraneError = '__terrane_pending_error_4: {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&* view)
                                    );
                                    if rewrite {
                                        view = &spare;
                                        let _ = &view;
                                    }
                                    println!("{}", String::from("cleanup"));
                                    break '__terrane_after_4;
                                };
                            };
                        };
                    };
                }
                return __terrane_pending_value;
            };
        };
    }
    taken = next;
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&* view), String::from(" "),
        terrane_scalar_support::scalar_text(&taken)
    );
    return terrane_int_support::Int::from(55_i128);
}
fn updated(leave: bool) -> terrane_int_support::Int {
    let first: String;
    let next: String;
    let mut view: &String;
    let mut seen: bool;
    first = String::from("initial");
    next = String::from("changed");
    view = &first;
    seen = false;
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_5: {
        let __terrane_completion_5: TerraneCompletion<terrane_int_support::Int> = '__terrane_completion_5: {
            if leave {
                seen = true;
                view = &next;
                break '__terrane_completion_5 TerraneCompletion::Return(
                    terrane_int_support::Int::from(66_i128),
                );
            }
            TerraneCompletion::Normal
        };
        #[allow(unused_labels, unreachable_code)]
        '__terrane_after_6: {
            '__terrane_pending_continue_6: {
                '__terrane_pending_break_6: {
                    let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_6: {
                        let __terrane_pending_error: TerraneError = '__terrane_pending_error_6: {
                            println!(
                                "{}{}{}", terrane_scalar_support::scalar_text(&* view),
                                String::from(" "),
                                terrane_scalar_support::scalar_text(&seen)
                            );
                            println!("{}", String::from("updated"));
                            break '__terrane_after_6;
                        };
                    };
                };
            };
        }
        match __terrane_completion_5 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(__terrane_pending_value) => {
                return __terrane_pending_value;
            }
            _ => __terrane_generated_defect("unexpected inline try completion"),
        }
    }
    println!("{}", terrane_scalar_support::scalar_text(&* view));
    return terrane_int_support::Int::from(77_i128);
}
fn test_scenario_terrane_finalizer_reaching_versions() {
    println!("{}", terrane_scalar_support::scalar_text(&transferred(false, false)));
    println!("{}", terrane_scalar_support::scalar_text(&transferred(true, false)));
    println!("{}", terrane_scalar_support::scalar_text(&transferred(true, true)));
    println!("{}", terrane_scalar_support::scalar_text(&retargeted(true, false)));
    println!("{}", terrane_scalar_support::scalar_text(&retargeted(false, false)));
    println!("{}", terrane_scalar_support::scalar_text(&retargeted(false, true)));
    println!("{}", terrane_scalar_support::scalar_text(&updated(true)));
    println!("{}", terrane_scalar_support::scalar_text(&updated(false)));
}
// Source: tests/integration/finally-control-flow/case.trn
// Namespace: finally-control-flow
fn early() -> terrane_int_support::Int {
    let mut __terrane_completion_0: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_0: TerraneCompletion<terrane_int_support::Int> = (|| {
            return TerraneCompletion::Return(terrane_int_support::Int::from(7_i128));
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<terrane_int_support::Int> = (|| {
        println!("{}", String::from("return finally"));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn caught() -> terrane_int_support::Int {
    let mut __terrane_completion_1: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_1: TerraneCompletion<terrane_int_support::Int> = (|| {
            return TerraneCompletion::Error(
                TerraneError::raised(
                    TerraneErrorKind::ArithmeticOverflow,

                        116 /* terrane-site: tests/integration/finally-control-flow/case.trn:10:5-10:30 */,
                ),
            );
        })();
        match __terrane_try_1 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_1) => {
                let mut __terrane_handled_1 = false;
                if !__terrane_handled_1
                    && __terrane_error_1.kind == TerraneErrorKind::ArithmeticOverflow
                {
                    __terrane_handled_1 = true;
                    return TerraneCompletion::Return(
                        terrane_int_support::Int::from(9_i128),
                    );
                }
                if !__terrane_handled_1 {
                    return TerraneCompletion::Error(__terrane_error_1);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_1: TerraneCompletion<terrane_int_support::Int> = (|| {
        println!("{}", String::from("catch finally"));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_1 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_1 = replacement,
    }
    match __terrane_completion_1 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn test_scenario_terrane_finally_control_flow() {
    let value: terrane_int_support::Int;
    let caught_value: terrane_int_support::Int;
    let mut counter: terrane_int_support::Int;
    value = early();
    println!("{}", terrane_scalar_support::scalar_text(&value));
    caught_value = caught();
    println!("{}", terrane_scalar_support::scalar_text(&caught_value));
    counter = terrane_int_support::Int::from(0_i128);
    while counter < terrane_int_support::Int::from(3_i128) {
        counter = counter.clone() + terrane_int_support::Int::from(1_i128);
        let mut __terrane_completion_2: TerraneCompletion<()> = (|| {
            let __terrane_try_2: TerraneCompletion<()> = (|| {
                if counter == terrane_int_support::Int::from(1_i128) {
                    return TerraneCompletion::Continue;
                }
                if counter == terrane_int_support::Int::from(2_i128) {
                    return TerraneCompletion::Break;
                }
                TerraneCompletion::Normal
            })();
            match __terrane_try_2 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_2) => {
                    let mut __terrane_handled_2 = false;
                    if !__terrane_handled_2 {
                        return TerraneCompletion::Error(__terrane_error_2);
                    }
                }
            }
            TerraneCompletion::Normal
        })();
        let __terrane_finally_2: TerraneCompletion<()> = (|| {
            println!("{}", String::from("loop finally"));
            TerraneCompletion::Normal
        })();
        match __terrane_finally_2 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_2 = replacement,
        }
        match __terrane_completion_2 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break => break,
            TerraneCompletion::Continue => continue,
        }
    }
    println!("{}", String::from("done"));
}
// Source: tests/integration/finally-error-replacement/case.trn
// Namespace: finally-error-replacement
fn error_then_return() -> terrane_int_support::Int {
    let mut __terrane_completion_0: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_0: TerraneCompletion<terrane_int_support::Int> = (|| {
            return TerraneCompletion::Error(
                TerraneError::raised(
                    TerraneErrorKind::ArithmeticOverflow,

                        117 /* terrane-site: tests/integration/finally-error-replacement/case.trn:5:5-5:30 */,
                ),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<terrane_int_support::Int> = (|| {
        return TerraneCompletion::Return(terrane_int_support::Int::from(7_i128));
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn return_then_error() -> Result<terrane_int_support::Int, TerraneError> {
    let mut __terrane_completion_1: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_1: TerraneCompletion<terrane_int_support::Int> = (|| {
            return TerraneCompletion::Return(terrane_int_support::Int::from(8_i128));
        })();
        match __terrane_try_1 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_1) => {
                let mut __terrane_handled_1 = false;
                if !__terrane_handled_1 {
                    return TerraneCompletion::Error(__terrane_error_1);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_1: TerraneCompletion<terrane_int_support::Int> = (|| {
        return TerraneCompletion::Error(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,

                    118 /* terrane-site: tests/integration/finally-error-replacement/case.trn:12:5-12:25 */,
            ),
        );
    })();
    match __terrane_finally_1 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_1 = replacement,
    }
    match __terrane_completion_1 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn test_scenario_terrane_finally_error_replacement() {
    let first: terrane_int_support::Int;
    let mut second: Option<terrane_int_support::Int> = None;
    first = error_then_return();
    println!("{}", terrane_scalar_support::scalar_text(&first));
    let __terrane_completion_2: TerraneCompletion<()> = (|| {
        let __terrane_try_2: TerraneCompletion<()> = (|| {
            let _ = second
                .insert(
                    __terrane_traced_completion!(
                        return_then_error(), 119 /* terrane-site: tests/integration/finally-error-replacement/case.trn:17:18-17:36 */
                    ),
                );
            println!(
                "{}", terrane_scalar_support::scalar_text(&second.as_ref()
                .expect("flow-proven available binding"))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2
                    && __terrane_error_2.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_2 = true;
                    println!("{}", String::from("replaced"));
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_2 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
// Source: tests/integration/finally-throwable-replacement/case.trn
// Namespace: finally-throwable-replacement
fn recovered() -> String {
    let mut __terrane_completion_0: TerraneCompletion<String> = (|| {
        let __terrane_try_0: TerraneCompletion<String> = (|| {
            return TerraneCompletion::Error(
                TerraneError::raised(
                    TerraneErrorKind::CoercionError,

                        120 /* terrane-site: tests/integration/finally-throwable-replacement/case.trn:6:5-6:25 */,
                ),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<String> = (|| {
        return TerraneCompletion::Return(String::from("recovered"));
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn replaced() -> Result<String, TerraneError> {
    let mut __terrane_completion_1: TerraneCompletion<String> = (|| {
        let __terrane_try_1: TerraneCompletion<String> = (|| {
            return TerraneCompletion::Error(
                TerraneError::raised(
                    TerraneErrorKind::CoercionError,

                        121 /* terrane-site: tests/integration/finally-throwable-replacement/case.trn:12:5-12:25 */,
                ),
            );
        })();
        match __terrane_try_1 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_1) => {
                let mut __terrane_handled_1 = false;
                if !__terrane_handled_1 {
                    return TerraneCompletion::Error(__terrane_error_1);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_1: TerraneCompletion<String> = (|| {
        return TerraneCompletion::Error(
            TerraneError::raised(
                TerraneErrorKind::ArithmeticOverflow,

                    122 /* terrane-site: tests/integration/finally-throwable-replacement/case.trn:14:5-14:30 */,
            ),
        );
    })();
    match __terrane_finally_1 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_1 = replacement,
    }
    match __terrane_completion_1 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn test_scenario_terrane_finally_throwable_replacement() {
    let recovered_operation: std::sync::Arc<
        dyn Fn() -> Result<String, TerraneError> + Send + Sync,
    >;
    let replacement_operation: std::sync::Arc<
        dyn Fn() -> Result<String, TerraneError> + Send + Sync,
    >;
    recovered_operation = std::sync::Arc::new(move || Ok(recovered()));
    replacement_operation = std::sync::Arc::new(replaced);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let _ = recovered_operation;
        "arithmetic-overflow".to_owned() })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let _ = recovered_operation; ""
        .to_owned() })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let _ = replacement_operation;
        "arithmetic-overflow".to_owned() })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let _ = replacement_operation;
        "arithmetic-overflow".to_owned() })
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced(recovered_operation(),
        123 /* terrane-site: tests/integration/finally-throwable-replacement/case.trn:23:11-23:31 */))
    );
    let __terrane_completion_2: TerraneCompletion<()> = (|| {
        let __terrane_try_2: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                replacement_operation(), 124 /* terrane-site: tests/integration/finally-throwable-replacement/case.trn:25:5-25:27 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2
                    && __terrane_error_2.kind == TerraneErrorKind::ArithmeticOverflow
                {
                    __terrane_handled_2 = true;
                    println!("{}", String::from("replaced"));
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_2 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
// Source: tests/integration/fizz-buzz/case.trn
// Namespace: fizz-buzz
fn test_scenario_terrane_fizz_buzz() {
    let mut number: terrane_int_support::Int;
    number = terrane_int_support::Int::from(1_i128);
    while number <= terrane_int_support::Int::from(15_i128) {
        if number
            .modulo(&terrane_int_support::Int::from(15_i128))
            .expect("proved infallible integer arithmetic")
            == terrane_int_support::Int::from(0_i128)
        {
            println!("{}", String::from("FizzBuzz"));
        } else if number
            .modulo(&terrane_int_support::Int::from(3_i128))
            .expect("proved infallible integer arithmetic")
            == terrane_int_support::Int::from(0_i128)
        {
            println!("{}", String::from("Fizz"));
        } else if number
            .modulo(&terrane_int_support::Int::from(5_i128))
            .expect("proved infallible integer arithmetic")
            == terrane_int_support::Int::from(0_i128)
        {
            println!("{}", String::from("Buzz"));
        } else {
            println!("{}", terrane_scalar_support::scalar_text(&number));
        }
        number = number.clone() + terrane_int_support::Int::from(1_i128);
    }
}
// Source: tests/integration/for-loops/case.trn
// Namespace: for-loops
fn show(mut value: String) {
    println!("{}", terrane_scalar_support::scalar_text(&value));
    value = String::from("parameter");
    println!("{}", terrane_scalar_support::scalar_text(&value));
}
fn test_scenario_terrane_for_loops() {
    let text: String;
    let mut character: String;
    let mut index: terrane_int_support::Int;
    let mut skipped: terrane_int_support::Int;
    show(String::from("original"));
    text = String::from("e\u{301}x");
    {
        let __terrane_iterable_0 = &text;
        let mut __terrane_iterator_0 = terrane_string_support::graphemes(
            &__terrane_iterable_0,
        );
        loop {
            character = match __terrane_iterator_0.next() {
                Some(item) => item,
                None => break,
            };
            println!("{}", terrane_scalar_support::scalar_text(&character));
            character = String::from("loop");
            println!("{}", terrane_scalar_support::scalar_text(&character));
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&(terrane_string_support::length(&text)
        as i128))
    );
    index = terrane_int_support::Int::from(0_i128);
    '__terrane_break_1: while index < terrane_int_support::Int::from(3_i128) {
        '__terrane_continue_1: {
            if index == terrane_int_support::Int::from(1_i128) {
                break '__terrane_continue_1;
            }
            println!("{}", terrane_scalar_support::scalar_text(&index));
        }
        index = index.clone() + terrane_int_support::Int::from(1_i128);
    }
    println!("{}", terrane_scalar_support::scalar_text(&index));
    skipped = terrane_int_support::Int::from(7_i128);
    '__terrane_break_2: while skipped < terrane_int_support::Int::from(7_i128) {
        '__terrane_continue_2: {
            println!("{}", String::from("unreachable"));
        }
        skipped = skipped.clone() + terrane_int_support::Int::from(1_i128);
    }
    println!("{}", terrane_scalar_support::scalar_text(&skipped));
}
// Source: tests/integration/function-scope-assignment-destination/case.trn
// Namespace: function-scope-assignment-destination
fn optional_result(choose: bool) -> Option<String> {
    let mut result: Option<String>;
    let mut count: terrane_int_support::Int;
    result = None;
    count = terrane_int_support::Int::from(0_i128);
    while count < terrane_int_support::Int::from(2_i128) {
        if choose {
            result = Some(String::from("found"));
        }
        count = count.clone() + terrane_int_support::Int::from(1_i128);
    }
    return result;
}
fn fixed_width_result(choose: bool) -> u8 {
    let mut result: u8;
    result = 1;
    if choose {
        result = 2;
    }
    return result;
}
fn create_value(fail: bool) -> Result<String, TerraneError> {
    if fail {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,

                    125 /* terrane-site: tests/integration/function-scope-assignment-destination/case.trn:18:9-18:39 */,
            ),
        );
    }
    return Ok(String::from("created"));
}
fn fallible_initialization(fail: bool) {
    let mut value: Option<String> = None;
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            let _ = value
                .insert(
                    __terrane_traced_completion!(
                        create_value(fail), 126 /* terrane-site: tests/integration/function-scope-assignment-destination/case.trn:22:17-22:35 */
                    ),
                );
            println!(
                "{}", terrane_scalar_support::scalar_text(&value.as_ref()
                .expect("flow-proven available binding"))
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
                    && __terrane_error_0.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("failed"));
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
    return ();
}
fn test_scenario_terrane_function_scope_assignment_destination() {
    let absent: Option<String>;
    let present: Option<String>;
    absent = optional_result(false);
    if (&absent).is_none() {
        println!("{}", String::from("absent"));
    }
    present = optional_result(true);
    if (&present).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &present { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    println!("{}", terrane_scalar_support::scalar_text(&fixed_width_result(true)));
    fallible_initialization(false);
    fallible_initialization(true);
}
// Source: tests/integration/function-scope-boundaries/case.trn
// Namespace: function-scope-boundaries
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF22S183<'a> {
    Arm0(&'a terrane_int_support::Int),
    Arm1(&'a String),
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF22S424 {
    Arm0(terrane_int_support::Int),
    Arm1(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF22S424 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF22S442 {
    Arm0(terrane_int_support::Int),
    Arm1(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF22S442 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF22S897 {
    Arm0(bool),
    Arm1(terrane_int_support::Int),
    Arm2(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF22S897 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm2(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF22S1273 {
    Arm0(bool),
    Arm1(terrane_int_support::Int),
    Arm2(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF22S1273 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm2(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
#[derive(Clone)]
pub enum Choice {
    Number(terrane_int_support::Int),
    Label(String),
}
fn borrow_match(item: Choice) -> terrane_int_support::Int {
    let value: TerraneUnionF22S183;
    let value_2: &String;
    let result: terrane_int_support::Int;
    match &item {
        Choice::Number(__terrane_pattern_162_value) => {
            value = TerraneUnionF22S183::Arm0(__terrane_pattern_162_value);
            result = (*match &value {
                TerraneUnionF22S183::Arm0(value) => value,
                _ => unreachable!("flow-proven storage refinement"),
            })
                .clone();
        }
        Choice::Label(__terrane_pattern_238_value) => {
            value_2 = __terrane_pattern_238_value;
            println!("{}", terrane_scalar_support::scalar_text(&* value_2));
            result = terrane_int_support::Int::from(
                terrane_string_support::length(&*value_2) as i128,
            );
        }
    }
    return result.clone();
}
fn move_match(item: Choice) {
    let value: TerraneUnionF22S424;
    let value_2: String;
    let result: TerraneUnionF22S442;
    let __terrane_match_value_379 = item;
    match __terrane_match_value_379 {
        Choice::Number(__terrane_pattern_403_value) => {
            value = TerraneUnionF22S424::Arm0(__terrane_pattern_403_value);
            result = TerraneUnionF22S442::Arm0(
                match value {
                    TerraneUnionF22S424::Arm0(value) => value,
                    _ => unreachable!("flow-proven storage refinement"),
                },
            );
        }
        Choice::Label(__terrane_pattern_469_value) => {
            value_2 = __terrane_pattern_469_value;
            result = TerraneUnionF22S442::Arm1(value_2);
        }
    }
    println!(
        "{}", { let mut __terrane_text = String::new(); match &result {
        TerraneUnionF22S442::Arm0(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); }, TerraneUnionF22S442::Arm1(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); } } __terrane_text }
    );
}
fn closure_boundary() -> terrane_int_support::Int {
    let outer: i64;
    let hidden: i64;
    let read_outer: std::sync::Arc<dyn Fn() -> terrane_int_support::Int + Send + Sync>;
    let nested: std::sync::Arc<dyn Fn() -> terrane_int_support::Int + Send + Sync>;
    outer = 40;
    hidden = 9;
    read_outer = {
        let outer = outer.clone();
        std::sync::Arc::new(move || -> terrane_int_support::Int {
            return terrane_int_support::Int::from(outer as i128);
        })
    };
    nested = {
        std::sync::Arc::new(move || -> terrane_int_support::Int {
            let hidden_2: i64;
            hidden_2 = 7;
            return terrane_int_support::Int::from(hidden_2 as i128);
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&read_outer()));
    nested();
    println!("{}", terrane_scalar_support::scalar_text(&hidden));
    return terrane_int_support::Int::from(hidden as i128);
}
fn finite_unions(choose_first: bool, choose_second: bool) {
    let mut value: TerraneUnionF22S897;
    if choose_first {
        value = TerraneUnionF22S897::Arm1(terrane_int_support::Int::from(1_i128));
    } else {
        value = TerraneUnionF22S897::Arm2(String::from("two"));
    }
    if choose_second {
        if matches!(&&value, TerraneUnionF22S897::Arm1(_)) {
            value = TerraneUnionF22S897::Arm0(true);
        } else {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&(terrane_string_support::length(&match
                &value { TerraneUnionF22S897::Arm2(value) => value, _ =>
                unreachable!("flow-proven storage refinement") }) as i128))
            );
        }
    } else {
        value = TerraneUnionF22S897::Arm1(terrane_int_support::Int::from(3_i128));
    }
    if matches!(&&value, TerraneUnionF22S897::Arm1(_)) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&(&* match &value {
            TerraneUnionF22S897::Arm1(value) => value, _ =>
            unreachable!("flow-proven storage refinement") } +
            &terrane_int_support::Int::from(4_i128)))
        );
    } else if matches!(&&value, TerraneUnionF22S897::Arm2(_)) {
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&(terrane_string_support::length(&match
            &value { TerraneUnionF22S897::Arm2(value) => value, _ =>
            unreachable!("flow-proven storage refinement") }) as i128))
        );
    } else {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &value {
            TerraneUnionF22S897::Arm0(value) => value, _ =>
            unreachable!("flow-proven storage refinement") })
        );
    }
}
fn loop_union(mut count: terrane_int_support::Int) {
    let mut value: TerraneUnionF22S1273;
    value = TerraneUnionF22S1273::Arm1(terrane_int_support::Int::from(10_i128));
    while count < terrane_int_support::Int::from(3_i128) {
        if count == terrane_int_support::Int::from(0_i128) {
            value = TerraneUnionF22S1273::Arm2(String::from("loop"));
        } else {
            value = TerraneUnionF22S1273::Arm0(true);
        }
        count = count.clone() + terrane_int_support::Int::from(1_i128);
        if count == terrane_int_support::Int::from(2_i128) {
            break;
        }
    }
    if matches!(&&value, TerraneUnionF22S1273::Arm1(_)) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&(&* match &value {
            TerraneUnionF22S1273::Arm1(value) => value, _ =>
            unreachable!("flow-proven storage refinement") } +
            &terrane_int_support::Int::from(1_i128)))
        );
    } else if matches!(&&value, TerraneUnionF22S1273::Arm2(_)) {
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&(terrane_string_support::length(&match
            &value { TerraneUnionF22S1273::Arm2(value) => value, _ =>
            unreachable!("flow-proven storage refinement") }) as i128))
        );
    } else {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &value {
            TerraneUnionF22S1273::Arm0(value) => value, _ =>
            unreachable!("flow-proven storage refinement") })
        );
    }
}
fn test_scenario_terrane_function_scope_boundaries() {
    let number: Choice;
    let other_number: Choice;
    let other_label: Choice;
    let movable_label: Choice;
    number = {
        let __terrane_enum_payload_0 = terrane_int_support::Int::from(5_i128);
        Choice::Number(__terrane_enum_payload_0)
    };
    println!("{}", terrane_scalar_support::scalar_text(&borrow_match(number.clone())));
    other_number = {
        let __terrane_enum_payload_0 = terrane_int_support::Int::from(6_i128);
        Choice::Number(__terrane_enum_payload_0)
    };
    move_match(other_number);
    other_label = {
        let __terrane_enum_payload_0 = String::from("borrowed");
        Choice::Label(__terrane_enum_payload_0)
    };
    println!("{}", terrane_scalar_support::scalar_text(&borrow_match(other_label)));
    movable_label = {
        let __terrane_enum_payload_0 = String::from("moved");
        Choice::Label(__terrane_enum_payload_0)
    };
    move_match(movable_label);
    println!("{}", terrane_scalar_support::scalar_text(&closure_boundary()));
    finite_unions(true, true);
    finite_unions(true, false);
    finite_unions(false, true);
    finite_unions(false, false);
    loop_union(terrane_int_support::Int::from(0_i128));
    loop_union(terrane_int_support::Int::from(1_i128));
}
// Source: tests/integration/function-scope-catch-value/case.trn
// Namespace: function-scope-catch-value
fn caught_value(choose: bool) -> String {
    let mut caught: Option<TerraneError> = None;
    let __terrane_completion_0: TerraneCompletion<String> = (|| {
        let __terrane_try_0: TerraneCompletion<String> = (|| {
            if choose {
                return TerraneCompletion::Error(
                    TerraneError::raised(
                        TerraneErrorKind::CoercionError,

                            127 /* terrane-site: tests/integration/function-scope-catch-value/case.trn:6:13-6:33 */,
                    ),
                );
            }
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
                    && __terrane_error_0.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_0 = true;
                    let _ = caught.insert(__terrane_error_0.clone());
                    println!("{}", String::from("caught"));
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
    return caught
        .as_ref()
        .unwrap_or_else(|| __terrane_uninitialized_binding("caught", "case.trn", 9, 12))
        .message()
        .to_owned();
}
fn test_scenario_terrane_function_scope_catch_value() {
    println!("{}", terrane_scalar_support::scalar_text(&caught_value(true)));
}
// Source: tests/integration/function-scope-control-equivalence/case.trn
// Namespace: function-scope-control-equivalence
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF24S441 {
    Arm0(terrane_int_support::Int),
    Arm1(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF24S441 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF24S539 {
    Arm0(terrane_int_support::Int),
    Arm1(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF24S539 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF24S1017 {
    Arm0(terrane_int_support::Int),
    Arm1(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF24S1017 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF24S1289 {
    Arm0(terrane_int_support::Int),
    Arm1(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF24S1289 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF24S1487 {
    Arm0(bool),
    Arm1(terrane_int_support::Int),
    Arm2(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF24S1487 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm2(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF24S1725 {
    Arm0(terrane_int_support::Int),
    Arm1(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF24S1725 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
fn straight_replacement() {
    let x: i64;
    let x_2: String;
    x = 3;
    let _ = &x;
    x_2 = String::from("cat");
    println!("{}", terrane_scalar_support::scalar_text(&x_2));
}
fn straight_int() {
    let x: i64;
    x = 3;
    println!("{}", terrane_scalar_support::scalar_text(&x));
}
fn straight_string() {
    let x: String;
    x = String::from("cat");
    println!("{}", terrane_scalar_support::scalar_text(&x));
}
fn branched_replacement(choose: bool) {
    let x: i64;
    let x_2: String;
    if choose {
        x = 3;
        let _ = &x;
        x_2 = String::from("cat");
    } else {
        x_2 = String::from("cat");
    }
    println!("{}", terrane_scalar_support::scalar_text(&x_2));
}
fn branched_single(choose: bool) {
    let x: TerraneUnionF24S441;
    if choose {
        x = TerraneUnionF24S441::Arm0(terrane_int_support::Int::from(3_i128));
    } else {
        x = TerraneUnionF24S441::Arm1(String::from("cat"));
    }
    println!(
        "{}", { let mut __terrane_text = String::new(); match &x {
        TerraneUnionF24S441::Arm0(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); }, TerraneUnionF24S441::Arm1(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); } } __terrane_text }
    );
}
fn loop_replacement(mut count: terrane_int_support::Int) {
    let mut x: TerraneUnionF24S539;
    x = TerraneUnionF24S539::Arm0(terrane_int_support::Int::from(3_i128));
    while count < terrane_int_support::Int::from(1_i128) {
        x = TerraneUnionF24S539::Arm1(String::from("cat"));
        count = count.clone() + terrane_int_support::Int::from(1_i128);
    }
    println!(
        "{}", { let mut __terrane_text = String::new(); match &x {
        TerraneUnionF24S539::Arm0(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); }, TerraneUnionF24S539::Arm1(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); } } __terrane_text }
    );
}
fn loop_int(mut count: terrane_int_support::Int) {
    let mut x: i64;
    x = 3;
    while count < terrane_int_support::Int::from(1_i128) {
        x = 3;
        count = count.clone() + terrane_int_support::Int::from(1_i128);
    }
    println!("{}", terrane_scalar_support::scalar_text(&x));
}
fn loop_string(mut count: terrane_int_support::Int) {
    let mut x: String;
    x = String::from("cat");
    while count < terrane_int_support::Int::from(1_i128) {
        x = String::from("cat");
        count = count.clone() + terrane_int_support::Int::from(1_i128);
    }
    println!("{}", terrane_scalar_support::scalar_text(&x));
}
fn both_branches(choose: bool) -> terrane_int_support::Int {
    let x: terrane_int_support::Int;
    if choose {
        x = terrane_int_support::Int::from(3_i128);
    } else {
        x = terrane_int_support::Int::from(4_i128);
    }
    return x.clone();
}
fn for_join(text: String) {
    let mut last: TerraneUnionF24S1017;
    last = TerraneUnionF24S1017::Arm0(terrane_int_support::Int::from(10_i128));
    {
        let __terrane_iterable_0 = &text;
        let mut __terrane_iterator_0 = terrane_string_support::graphemes(
            &__terrane_iterable_0,
        );
        loop {
            last = TerraneUnionF24S1017::Arm1(
                match __terrane_iterator_0.next() {
                    Some(item) => item,
                    None => break,
                },
            );
            println!(
                "{}", terrane_scalar_support::scalar_text(&match &last {
                TerraneUnionF24S1017::Arm1(value) => value, _ =>
                unreachable!("flow-proven storage refinement") })
            );
        }
    }
    println!(
        "{}", { let mut __terrane_text = String::new(); match &last {
        TerraneUnionF24S1017::Arm0(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); }, TerraneUnionF24S1017::Arm1(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); } } __terrane_text }
    );
}
fn control_declared_function(choose: bool) -> terrane_int_support::Int {
    fn helper_terrane_function_scope_control_equivalence() -> terrane_int_support::Int {
        return terrane_int_support::Int::from(7_i128);
    }
    if choose {}
    return helper_terrane_function_scope_control_equivalence();
}
fn branch_type_use(choose: bool) -> terrane_int_support::Int {
    let x: TerraneUnionF24S1289;
    let result: terrane_int_support::Int;
    if choose {
        x = TerraneUnionF24S1289::Arm0(terrane_int_support::Int::from(3_i128));
        result = &*match &x {
            TerraneUnionF24S1289::Arm0(value) => value,
            _ => unreachable!("flow-proven storage refinement"),
        } + &terrane_int_support::Int::from(1_i128);
    } else {
        x = TerraneUnionF24S1289::Arm1(String::from("cat"));
        result = terrane_int_support::Int::from(
            terrane_string_support::length(
                &match &x {
                    TerraneUnionF24S1289::Arm1(value) => value,
                    _ => unreachable!("flow-proven storage refinement"),
                },
            ) as i128,
        );
    }
    return result.clone();
}
fn nested_join(outer: bool, inner: bool) {
    let x: TerraneUnionF24S1487;
    if outer {
        if inner {
            x = TerraneUnionF24S1487::Arm1(terrane_int_support::Int::from(1_i128));
        } else {
            x = TerraneUnionF24S1487::Arm2(String::from("two"));
        }
    } else {
        x = TerraneUnionF24S1487::Arm0(false);
    }
    println!(
        "{}", { let mut __terrane_text = String::new(); match &x {
        TerraneUnionF24S1487::Arm0(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); }, TerraneUnionF24S1487::Arm1(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); }, TerraneUnionF24S1487::Arm2(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); } } __terrane_text }
    );
}
fn returned_branch(choose: bool) -> terrane_int_support::Int {
    let x: i64;
    if choose {
        return terrane_int_support::Int::from(9_i128);
    } else {
        x = 3;
    }
    return terrane_int_support::Int::from(x as i128);
}
fn loop_backedge() {
    let mut x: TerraneUnionF24S1725;
    let mut count: terrane_int_support::Int;
    x = TerraneUnionF24S1725::Arm0(terrane_int_support::Int::from(3_i128));
    count = terrane_int_support::Int::from(0_i128);
    while count < terrane_int_support::Int::from(2_i128) {
        println!(
            "{}", { let mut __terrane_text = String::new(); match &x {
            TerraneUnionF24S1725::Arm0(__terrane_arm) => {
            terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
            __terrane_text); }, TerraneUnionF24S1725::Arm1(__terrane_arm) => {
            terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
            __terrane_text); } } __terrane_text }
        );
        x = TerraneUnionF24S1725::Arm1(String::from("cat"));
        count = count.clone() + terrane_int_support::Int::from(1_i128);
    }
    println!(
        "{}", { let mut __terrane_text = String::new(); match &x {
        TerraneUnionF24S1725::Arm0(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); }, TerraneUnionF24S1725::Arm1(__terrane_arm) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
        __terrane_text); } } __terrane_text }
    );
}
fn test_scenario_terrane_function_scope_control_equivalence() {
    let mut last: String;
    straight_replacement();
    straight_int();
    straight_string();
    branched_replacement(true);
    branched_replacement(false);
    branched_single(true);
    branched_single(false);
    loop_replacement(terrane_int_support::Int::from(0_i128));
    loop_replacement(terrane_int_support::Int::from(1_i128));
    loop_int(terrane_int_support::Int::from(0_i128));
    loop_int(terrane_int_support::Int::from(1_i128));
    loop_string(terrane_int_support::Int::from(0_i128));
    loop_string(terrane_int_support::Int::from(1_i128));
    println!("{}", terrane_scalar_support::scalar_text(&both_branches(true)));
    println!("{}", terrane_scalar_support::scalar_text(&both_branches(false)));
    last = String::from("before");
    {
        let __terrane_iterable_1 = &String::from("ab");
        let mut __terrane_iterator_1 = terrane_string_support::graphemes(
            &__terrane_iterable_1,
        );
        loop {
            last = match __terrane_iterator_1.next() {
                Some(item) => item,
                None => break,
            };
            println!("{}", terrane_scalar_support::scalar_text(&last));
        }
    }
    println!("{}", terrane_scalar_support::scalar_text(&last));
    for_join(String::from(""));
    for_join(String::from("ab"));
    println!(
        "{}", terrane_scalar_support::scalar_text(&control_declared_function(false))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&control_declared_function(true))
    );
    println!("{}", terrane_scalar_support::scalar_text(&branch_type_use(true)));
    println!("{}", terrane_scalar_support::scalar_text(&branch_type_use(false)));
    nested_join(true, true);
    nested_join(true, false);
    nested_join(false, false);
    println!("{}", terrane_scalar_support::scalar_text(&returned_branch(true)));
    println!("{}", terrane_scalar_support::scalar_text(&returned_branch(false)));
    loop_backedge();
}
// Source: tests/integration/function-scope-partial-inferred/case.trn
// Namespace: function-scope-partial-inferred
fn value_terrane_function_scope_partial_inferred(
    choose: bool,
) -> terrane_int_support::Int {
    let mut x: Option<i64> = None;
    if choose {
        let _ = x.insert(3);
    }
    return terrane_int_support::Int::from(
        x
            .as_ref()
            .unwrap_or_else(|| __terrane_uninitialized_binding("x", "case.trn", 5, 12))
            .clone() as i128,
    );
}
fn test_scenario_terrane_function_scope_partial_inferred() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&value_terrane_function_scope_partial_inferred(true))
    );
}
// Source: tests/integration/function-scope-partial-typed/case.trn
// Namespace: function-scope-partial-typed
fn value_terrane_function_scope_partial_typed(choose: bool) -> terrane_int_support::Int {
    let mut x: Option<i64> = None;
    if choose {
        let _ = x.insert(3);
    }
    return terrane_int_support::Int::from(
        x
            .as_ref()
            .unwrap_or_else(|| __terrane_uninitialized_binding("x", "case.trn", 5, 12))
            .clone() as i128,
    );
}
fn test_scenario_terrane_function_scope_partial_typed() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&value_terrane_function_scope_partial_typed(true))
    );
}
// Source: tests/integration/function-scope-release/case.trn
// Namespace: function-scope-release
#[derive(Clone)]
pub struct TerraneNsFunctionScopeReleaseMarkerIdentity2F66756E6374696F6E2D73636F70652D72656C65617365006D61726B6572 {
    __terrane_constructed: bool,
    __terrane_lifetime: std::sync::Arc<()>,
    pub name: String,
}
impl TerraneNsFunctionScopeReleaseMarkerIdentity2F66756E6374696F6E2D73636F70652D72656C65617365006D61726B6572 {
    pub fn terrane_construct(name: String) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_constructed: false,
            name: String::new(),
            __terrane_lifetime: std::sync::Arc::new(()),
        };
        __terrane_constructed_value.construct(name);
        __terrane_constructed_value.__terrane_constructed = true;
        __terrane_constructed_value
    }
    pub fn terrane_separate(&self) -> Self {
        let mut value = self.clone();
        value.__terrane_lifetime = std::sync::Arc::new(());
        value
    }
    pub fn construct(&mut self, name: String) {
        {
            let __terrane_value: String = name;
            self.name = __terrane_value;
        }
    }
    pub fn destruct(&mut self) {
        println!(
            "{}{}", String::from("released "), terrane_scalar_support::scalar_text(&self
            .name)
        );
    }
}
impl Drop
for TerraneNsFunctionScopeReleaseMarkerIdentity2F66756E6374696F6E2D73636F70652D72656C65617365006D61726B6572 {
    fn drop(&mut self) {
        if !self.__terrane_constructed {
            return;
        }
        if std::sync::Arc::strong_count(&self.__terrane_lifetime) != 1 {
            return;
        }
        self.destruct();
    }
}
fn test_scenario_terrane_function_scope_release() {
    let mut value: TerraneNsFunctionScopeReleaseMarkerIdentity2F66756E6374696F6E2D73636F70652D72656C65617365006D61726B6572;
    let mut count: terrane_int_support::Int;
    let value_2: String;
    let retained: TerraneNsFunctionScopeReleaseMarkerIdentity2F66756E6374696F6E2D73636F70652D72656C65617365006D61726B6572;
    value = TerraneNsFunctionScopeReleaseMarkerIdentity2F66756E6374696F6E2D73636F70652D72656C65617365006D61726B6572::terrane_construct(
        String::from("first"),
    );
    println!("{}", terrane_scalar_support::scalar_text(&value.name));
    println!("{}", String::from("after-if"));
    count = terrane_int_support::Int::from(0_i128);
    while count < terrane_int_support::Int::from(2_i128) {
        value = TerraneNsFunctionScopeReleaseMarkerIdentity2F66756E6374696F6E2D73636F70652D72656C65617365006D61726B6572::terrane_construct(
            String::from("loop"),
        );
        println!("{}", terrane_scalar_support::scalar_text(&value.name));
        count = count.clone() + terrane_int_support::Int::from(1_i128);
    }
    println!("{}", String::from("after-loop"));
    let __terrane_replacement = String::from("done");
    drop(value);
    value_2 = __terrane_replacement;
    println!("{}", terrane_scalar_support::scalar_text(&value_2));
    retained = TerraneNsFunctionScopeReleaseMarkerIdentity2F66756E6374696F6E2D73636F70652D72656C65617365006D61726B6572::terrane_construct(
        String::from("retained"),
    );
    println!("{}", terrane_scalar_support::scalar_text(&retained.name));
    println!("{}", String::from("function-end"));
}
// Source: tests/integration/function-scope-zero-loop/case.trn
// Namespace: function-scope-zero-loop
fn value_terrane_function_scope_zero_loop(mut choose: bool) -> terrane_int_support::Int {
    let mut x: Option<i64> = None;
    while choose {
        let _ = x.insert(3);
        choose = false;
    }
    return terrane_int_support::Int::from(
        x
            .as_ref()
            .unwrap_or_else(|| __terrane_uninitialized_binding("x", "case.trn", 6, 12))
            .clone() as i128,
    );
}
fn test_scenario_terrane_function_scope_zero_loop() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&value_terrane_function_scope_zero_loop(true))
    );
}
// Source: tests/integration/grouped-precedence/case.trn
// Namespace: grouped-precedence
fn test_scenario_terrane_grouped_precedence() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&(terrane_int_support::Int::from(3_i128) *
        terrane_int_support::Int::from(3_i128)))
    );
}
// Source: tests/integration/grouped-prefix-statements/case.trn
// Namespace: grouped-prefix-statements
#[derive(Clone)]
pub struct TerraneNsGroupedPrefixStatementsHolderIdentity2F67726F757065642D7072656669782D73746174656D656E747300686F6C646572 {
    pub value: terrane_int_support::Int,
}
impl TerraneNsGroupedPrefixStatementsHolderIdentity2F67726F757065642D7072656669782D73746174656D656E747300686F6C646572 {
    pub fn terrane_construct() -> Self {
        Self {
            value: terrane_int_support::Int::from(1_i128),
        }
    }
}
fn test_scenario_terrane_grouped_prefix_statements() {
    let x: TerraneNsGroupedPrefixStatementsHolderIdentity2F67726F757065642D7072656669782D73746174656D656E747300686F6C646572;
    let flag: bool;
    x = TerraneNsGroupedPrefixStatementsHolderIdentity2F67726F757065642D7072656669782D73746174656D656E747300686F6C646572::terrane_construct();
    println!("{}", terrane_scalar_support::scalar_text(&x.value));
    flag = true;
    println!("{}", terrane_scalar_support::scalar_text(&flag));
    println!("{}", String::from("after"));
}
// Source: tests/integration/identity-evaluation/case.trn
// Namespace: identity-evaluation
fn observed_terrane_identity_evaluation(
    item: terrane_int_support::Int,
) -> terrane_int_support::Int {
    println!("{}", terrane_scalar_support::scalar_text(&item));
    return item.clone();
}
fn test_scenario_terrane_identity_evaluation() {
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let _ =
        observed_terrane_identity_evaluation(terrane_int_support::Int::from(1_i128)) +
        terrane_int_support::Int::from(1_i128); true })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let _ =
        observed_terrane_identity_evaluation(terrane_int_support::Int::from(2_i128)); let
        _ = observed_terrane_identity_evaluation(terrane_int_support::Int::from(3_i128));
        true })
    );
}
// Source: tests/integration/layout-calls/case.trn
// Namespace: layout-calls
fn observed_terrane_layout_calls(value: String) -> String {
    println!("{}", terrane_scalar_support::scalar_text(&value));
    return value;
}
fn combine(first: String, second: String) -> String {
    return {
        let mut __terrane_text = String::with_capacity(1);
        terrane_scalar_support::ScalarDisplay::write_scalar(&first, &mut __terrane_text);
        __terrane_text.push_str(":");
        terrane_scalar_support::ScalarDisplay::write_scalar(
            &second,
            &mut __terrane_text,
        );
        __terrane_text
    };
}
fn subtract(
    left: terrane_int_support::Int,
    right: terrane_int_support::Int,
) -> terrane_int_support::Int {
    return &left - &right;
}
#[allow(dead_code)]
fn wrapped(first: String, second: String) -> String {
    return {
        let mut __terrane_text = String::with_capacity(0);
        terrane_scalar_support::ScalarDisplay::write_scalar(&first, &mut __terrane_text);
        terrane_scalar_support::ScalarDisplay::write_scalar(
            &second,
            &mut __terrane_text,
        );
        __terrane_text
    };
}
fn apply(callback: std::sync::Arc<dyn Fn() -> String + Send + Sync>) -> String {
    return callback();
}
fn one(value: String) -> String {
    return value;
}
fn pick_terrane_layout_calls(
    first: String,
    second: String,
) -> Option<std::sync::Arc<dyn Fn() -> String + Send + Sync>> {
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let mut __terrane_text =
        String::with_capacity(0);
        terrane_scalar_support::ScalarDisplay::write_scalar(&first, &mut __terrane_text);
        terrane_scalar_support::ScalarDisplay::write_scalar(&second, &mut
        __terrane_text); __terrane_text })
    );
    return None;
}
fn wrap(a: String, b: String) -> String {
    return {
        let mut __terrane_text = String::with_capacity(3);
        __terrane_text.push_str("[");
        terrane_scalar_support::ScalarDisplay::write_scalar(&a, &mut __terrane_text);
        __terrane_text.push_str("|");
        terrane_scalar_support::ScalarDisplay::write_scalar(&b, &mut __terrane_text);
        __terrane_text.push_str("]");
        __terrane_text
    };
}
fn opt(v: String, w: String) -> String {
    return {
        let mut __terrane_text = String::with_capacity(0);
        terrane_scalar_support::ScalarDisplay::write_scalar(&v, &mut __terrane_text);
        terrane_scalar_support::ScalarDisplay::write_scalar(&w, &mut __terrane_text);
        __terrane_text
    };
}
fn test_scenario_terrane_layout_calls() {
    let text: String;
    let result: String;
    let literal: String;
    let wrapped_2: String;
    let wrapped_one: String;
    let picked: Option<std::sync::Arc<dyn Fn() -> String + Send + Sync>>;
    let sealed: String;
    let same_line: String;
    let mixed: String;
    let explicit: String;
    let grouped: String;
    let named: String;
    let parenthesized: String;
    let parenthesized_nested: String;
    let parenthesized_deeper: String;
    text = String::from("  hello world  ");
    result = {
        let __terrane_receiver_value_0 = &{
            let __terrane_receiver_value_1 = &terrane_string_support::trim(&text);
            let __terrane_string_argument_0 = &observed_terrane_layout_calls(
                String::from("world"),
            );
            let __terrane_string_argument_1 = &observed_terrane_layout_calls(
                String::from("Terrane"),
            );
            terrane_string_support::replace(
                &__terrane_receiver_value_1,
                &std::convert::AsRef::<str>::as_ref(&__terrane_string_argument_0),
                &std::convert::AsRef::<str>::as_ref(&__terrane_string_argument_1),
            )
        };
        terrane_string_support::upper(&__terrane_receiver_value_0)
    };
    println!("{}", terrane_scalar_support::scalar_text(&result));
    println!("{}", terrane_scalar_support::scalar_text(&text));
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&combine(observed_terrane_layout_calls(String::from("left")),
        observed_terrane_layout_calls(String::from("right"))))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&combine(String::from("nested"),
        String::from("calls")))
    );
    literal = {
        let __terrane_receiver_value_2 = &{
            let __terrane_receiver_value_3 = &String::from("unused");
            let __terrane_string_argument_0 = "unused";
            let __terrane_string_argument_1 = ".not-a-call;";
            terrane_string_support::replace(
                &__terrane_receiver_value_3,
                &std::convert::AsRef::<str>::as_ref(&__terrane_string_argument_0),
                &std::convert::AsRef::<str>::as_ref(&__terrane_string_argument_1),
            )
        };
        terrane_string_support::upper(&__terrane_receiver_value_2)
    };
    println!("{}", terrane_scalar_support::scalar_text(&literal));
    println!(
        "{}", terrane_scalar_support::scalar_text(&apply({ std::sync::Arc::new(move | |
        -> String { return String::from("r"); }) }))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&apply({ std::sync::Arc::new(move | |
        -> String { return String::from("r"); }) }))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&apply({ std::sync::Arc::new(move | |
        -> String { return String::from("r"); }) }))
    );
    wrapped_2 = combine(
        {
            let mut __terrane_text = String::with_capacity(2);
            __terrane_text.push_str("a");
            __terrane_text.push_str("b");
            __terrane_text
        },
        String::from("c"),
    );
    println!("{}", terrane_scalar_support::scalar_text(&wrapped_2));
    println!(
        "{}", terrane_scalar_support::scalar_text(&combine(String::from("a"),
        String::from("b")))
    );
    wrapped_one = one({
        let mut __terrane_text = String::with_capacity(2);
        __terrane_text.push_str("a");
        __terrane_text.push_str("b");
        __terrane_text
    });
    println!("{}", terrane_scalar_support::scalar_text(&wrapped_one));
    picked = pick_terrane_layout_calls(String::from("a"), String::from("b"));
    println!("{}", terrane_scalar_support::scalar_text(&picked.is_none()));
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&subtract(terrane_int_support::Int::from(5_i128),
        terrane_int_support::Int::from(- 2_i128)))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&wrapped(String::from("wrapped"),
        String::from("arguments")))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&wrapped(wrapped(String::from("nested"),
        String::from("dedent")), String::from("sibling")))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&combine({ let mut __terrane_text =
        String::with_capacity(2); __terrane_text.push_str("a"); __terrane_text
        .push_str("b"); __terrane_text }, String::from("b text")))
    );
    sealed = wrap(opt(String::from("a"), String::from("")), String::from("b"));
    println!("{}", terrane_scalar_support::scalar_text(&sealed));
    same_line = wrap(opt(String::from("a"), String::from("b")), String::from("-"));
    println!("{}", terrane_scalar_support::scalar_text(&same_line));
    mixed = wrap(opt(String::from("a"), String::from("b")), String::from("-"));
    println!("{}", terrane_scalar_support::scalar_text(&mixed));
    explicit = wrap(opt(String::from("a"), String::from("b")), String::from("c"));
    println!("{}", terrane_scalar_support::scalar_text(&explicit));
    grouped = wrap(opt(String::from("a"), String::from("")), String::from("b"));
    println!("{}", terrane_scalar_support::scalar_text(&grouped));
    named = wrap(opt(String::from("a"), String::from("")), String::from("b"));
    println!("{}", terrane_scalar_support::scalar_text(&named));
    parenthesized = wrap(opt(String::from("a"), String::from("b")), String::from("-"));
    println!("{}", terrane_scalar_support::scalar_text(&parenthesized));
    parenthesized_nested = wrap(
        opt(String::from("a"), String::from("b")),
        String::from("c"),
    );
    println!("{}", terrane_scalar_support::scalar_text(&parenthesized_nested));
    parenthesized_deeper = wrap(
        opt(String::from("a"), String::from("")),
        String::from("b"),
    );
    println!("{}", terrane_scalar_support::scalar_text(&parenthesized_deeper));
}
// Source: tests/integration/lexical-replacement/case.trn
// Namespace: lexical-replacement
fn test_scenario_terrane_lexical_replacement() {
    let value: i8;
    let value_2: i64;
    value = 1;
    println!("{}", terrane_scalar_support::scalar_text(&value));
    value_2 = 2;
    println!("{}", terrane_scalar_support::scalar_text(&value_2));
}
// Source: tests/integration/list-callable-invocation-effects/case.trn
// Namespace: list-callable-invocation-effects
fn read_value(text: String) -> Result<terrane_int_support::Int, TerraneError> {
    return Ok(
        __terrane_raised_err(
            terrane_int_support::parse_radix(&text, &16),

                128 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:6:12-6:26 */,
        )?,
    );
}
fn read_other(
    __trn_5f74657874: String,
) -> Result<terrane_int_support::Int, TerraneError> {
    let _ = &__trn_5f74657874;
    return Err(
        TerraneError::raised(
            TerraneErrorKind::CoercionError,

                129 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:9:5-9:25 */,
        ),
    );
}
fn indexed() -> Result<terrane_int_support::Int, TerraneError> {
    let callbacks: terrane_collection_support::List<
        std::sync::Arc<
            dyn Fn(
                String,
            ) -> Result<terrane_int_support::Int, TerraneError> + Send + Sync,
        >,
    >;
    let copy: terrane_collection_support::List<
        std::sync::Arc<
            dyn Fn(
                String,
            ) -> Result<terrane_int_support::Int, TerraneError> + Send + Sync,
        >,
    >;
    callbacks = terrane_collection_support::List::<
        std::sync::Arc<
            dyn Fn(
                String,
            ) -> Result<terrane_int_support::Int, TerraneError> + Send + Sync,
        >,
    >::new(vec![std::sync::Arc::new(read_value), std::sync::Arc::new(read_other)]);
    copy = callbacks;
    let __terrane_completion_0: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_0: TerraneCompletion<terrane_int_support::Int> = (|| {
            return TerraneCompletion::Return(
                __terrane_traced_completion!(
                    { let __terrane_index =
                    __terrane_raised_completion!(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                    130 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:15:23-15:24 */);
                    __terrane_raised_completion!(copy.get_or_error(__terrane_index),
                    131 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:15:18-15:25 */)
                    } (String::from("z")), 132 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:15:17-15:31 */
                ),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0
                    && __terrane_error_0.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("indexed inner"));
                    return TerraneCompletion::Error(
                        __terrane_error_0
                            .clone()
                            .at(

                                    133 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:18:9-18:14 */,
                            ),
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
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn retrieved() -> Result<terrane_int_support::Int, TerraneError> {
    let callbacks: terrane_collection_support::List<
        std::sync::Arc<
            dyn Fn(
                String,
            ) -> Result<terrane_int_support::Int, TerraneError> + Send + Sync,
        >,
    >;
    let callback: std::sync::Arc<
        dyn Fn(String) -> Result<terrane_int_support::Int, TerraneError> + Send + Sync,
    >;
    callbacks = terrane_collection_support::List::<
        std::sync::Arc<
            dyn Fn(
                String,
            ) -> Result<terrane_int_support::Int, TerraneError> + Send + Sync,
        >,
    >::new(vec![std::sync::Arc::new(read_other)]);
    callback = {
        let __terrane_result = {
            let __terrane_index = __terrane_raised_err(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                ),

                    134 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:22:16-22:32 */,
            )?;
            __terrane_raised_err(
                callbacks.get_or_error(__terrane_index),

                    134 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:22:16-22:32 */,
            )?
        };
        __terrane_result
    };
    return Ok(
        __terrane_traced_err(
            callback(String::from("z")),

                135 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:23:12-23:25 */,
        )?,
    );
}
fn constant(__trn_5f74657874: String) -> terrane_int_support::Int {
    let _ = &__trn_5f74657874;
    return terrane_int_support::Int::from(17_i128);
}
fn run_safe() -> terrane_int_support::Int {
    let callbacks: terrane_collection_support::List<
        std::sync::Arc<dyn Fn(String) -> terrane_int_support::Int + Send + Sync>,
    >;
    let callback: std::sync::Arc<
        dyn Fn(String) -> terrane_int_support::Int + Send + Sync,
    >;
    callbacks = terrane_collection_support::List::<
        std::sync::Arc<dyn Fn(String) -> terrane_int_support::Int + Send + Sync>,
    >::new(vec![std::sync::Arc::new(constant)]);
    callback = {
        let __terrane_result = {
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                ),

                    136 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:30:16-30:32 */,
            );
            __terrane_raised(
                callbacks.get_or_error(__terrane_index),

                    136 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:30:16-30:32 */,
            )
        };
        __terrane_result
    };
    return callback(String::from("z"));
}
async fn read_later(
    __trn_5f74657874: String,
) -> Result<terrane_int_support::Int, TerraneError> {
    let _ = &__trn_5f74657874;
    return Err(
        TerraneError::raised(
            TerraneErrorKind::CoercionError,

                137 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:34:5-34:25 */,
        ),
    );
}
async fn forward_later() -> Result<terrane_int_support::Int, TerraneError> {
    let callbacks: terrane_collection_support::List<
        std::sync::Arc<
            dyn Fn(
                String,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = Result<terrane_int_support::Int, TerraneError>,
                        > + Send,
                    >,
                > + Send + Sync,
        >,
    >;
    let task;
    callbacks = terrane_collection_support::List::<
        std::sync::Arc<
            dyn Fn(
                String,
            ) -> std::pin::Pin<
                    Box<
                        dyn Future<
                            Output = Result<terrane_int_support::Int, TerraneError>,
                        > + Send,
                    >,
                > + Send + Sync,
        >,
    >::new(
        vec![
            std::sync::Arc::new(move | argument_0 : String | -> std::pin::Pin < Box < dyn
            Future < Output = _ > + Send >> { Box::pin(read_later(argument_0)) })
        ],
    );
    task = {
        let __terrane_index = __terrane_raised_err(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),

                138 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:38:23-38:24 */,
        )?;
        __terrane_raised_err(
            callbacks.get_or_error(__terrane_index),

                139 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:38:13-38:25 */,
        )?
    }(String::from("z"));
    return Ok(
        __terrane_traced_err(
            __terrane_await(task).await,

                140 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:39:18-39:22 */,
        )?,
    );
}
async fn test_scenario_terrane_list_callable_invocation_effects() {
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(indexed(),
                141 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:43:17-43:25 */))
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
                    && __terrane_error_1.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_1 = true;
                    println!("{}", String::from("indexed outer"));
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
    let __terrane_completion_2: TerraneCompletion<()> = (|| {
        let __terrane_try_2: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(retrieved(),
                142 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:47:17-47:27 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2
                    && __terrane_error_2.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_2 = true;
                    println!("{}", String::from("get caught"));
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_2 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!("{}", terrane_scalar_support::scalar_text(&run_safe()));
    let __terrane_completion_3: TerraneCompletion<()> = async {
        let __terrane_try_3: TerraneCompletion<()> = async {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(__terrane_await(forward_later())
                . await, 144 /* terrane-site: tests/integration/list-callable-invocation-effects/case.trn:52:22-52:38 */))
            );
            TerraneCompletion::Normal
        }
            .await;
        match __terrane_try_3 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_3) => {
                let mut __terrane_handled_3 = false;
                if !__terrane_handled_3
                    && __terrane_error_3.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_3 = true;
                    println!("{}", String::from("async caught"));
                }
                if !__terrane_handled_3 {
                    return TerraneCompletion::Error(__terrane_error_3);
                }
            }
        }
        TerraneCompletion::Normal
    }
        .await;
    match __terrane_completion_3 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
// Source: tests/integration/local-function-lexical-boundaries/case.trn
// Namespace: local-function-lexical-boundaries
static __TERRANE_F35_SHARED: std::sync::LazyLock<terrane_int_support::Int> = std::sync::LazyLock::new(||
terrane_int_support::Int::from(10_i128));
fn helper_terrane_local_function_lexical_boundaries() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(1_i128);
}
fn outer() -> String {
    fn helper_terrane_local_function_lexical_boundaries() -> String {
        return String::from("local");
    }
    let value: String;
    value = helper_terrane_local_function_lexical_boundaries();
    return value;
}
fn factorial() -> terrane_int_support::Int {
    fn fact(n: terrane_int_support::Int) -> terrane_int_support::Int {
        if n <= terrane_int_support::Int::from(1_i128) {
            return terrane_int_support::Int::from(1_i128);
        }
        return n.clone() * fact(&n - &terrane_int_support::Int::from(1_i128));
    }
    return fact(terrane_int_support::Int::from(5_i128));
}
fn forward_terrane_local_function_lexical_boundaries() -> terrane_int_support::Int {
    fn later() -> terrane_int_support::Int {
        return terrane_int_support::Int::from(2_i128);
    }
    let value: terrane_int_support::Int;
    value = later();
    return value.clone();
}
fn parity(value: terrane_int_support::Int) -> terrane_int_support::Int {
    fn even(n: terrane_int_support::Int) -> bool {
        if n == terrane_int_support::Int::from(0_i128) {
            return true;
        }
        return odd(&n - &terrane_int_support::Int::from(1_i128));
    }
    fn odd(n: terrane_int_support::Int) -> bool {
        if n == terrane_int_support::Int::from(0_i128) {
            return false;
        }
        return even(&n - &terrane_int_support::Int::from(1_i128));
    }
    if even(value.clone()) {
        return terrane_int_support::Int::from(1_i128);
    }
    return terrane_int_support::Int::from(0_i128);
}
fn own_closure() -> terrane_int_support::Int {
    fn nested_terrane_local_function_lexical_boundaries(
        value: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        let local: terrane_int_support::Int;
        let callback: std::sync::Arc<dyn Fn() -> terrane_int_support::Int + Send + Sync>;
        local = &value + &*__TERRANE_F35_SHARED;
        callback = {
            let local = local.clone();
            std::sync::Arc::new(move || -> terrane_int_support::Int {
                return local.clone()
                    + helper_terrane_local_function_lexical_boundaries();
            })
        };
        return callback();
    }
    return nested_terrane_local_function_lexical_boundaries(
        terrane_int_support::Int::from(1_i128),
    );
}
fn test_scenario_terrane_local_function_lexical_boundaries() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&helper_terrane_local_function_lexical_boundaries())
    );
    println!("{}", terrane_scalar_support::scalar_text(&outer()));
    println!("{}", terrane_scalar_support::scalar_text(&factorial()));
    println!("{}", terrane_scalar_support::scalar_text(&own_closure()));
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&parity(terrane_int_support::Int::from(8_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&parity(terrane_int_support::Int::from(7_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&forward_terrane_local_function_lexical_boundaries())
    );
}
// Source: tests/integration/local-function-results/case.trn
// Namespace: local-function-results
fn first() -> terrane_int_support::Int {
    fn helper_terrane_local_function_results() -> terrane_int_support::Int {
        return terrane_int_support::Int::from(1_i128);
    }
    let value: terrane_int_support::Int;
    value = helper_terrane_local_function_results();
    return value.clone();
}
fn second() -> String {
    fn helper_terrane_local_function_results() -> String {
        return String::from("second");
    }
    let value: String;
    value = helper_terrane_local_function_results();
    return value;
}
fn guarded() -> terrane_int_support::Int {
    fn helper_terrane_local_function_results() -> terrane_int_support::Int {
        return terrane_int_support::Int::from(3_i128);
    }
    let mut value: Option<terrane_int_support::Int> = None;
    let mut __terrane_completion_0: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_0: TerraneCompletion<terrane_int_support::Int> = (|| {
            let _ = value.insert(helper_terrane_local_function_results());
            return TerraneCompletion::Return(
                value.as_ref().expect("flow-proven available binding").clone(),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<terrane_int_support::Int> = (|| {
        println!("{}", String::from("F"));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn test_scenario_terrane_local_function_results() {
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&first()),
        terrane_scalar_support::scalar_text(&second()),
        terrane_scalar_support::scalar_text(&guarded())
    );
}
// Source: tests/integration/local-function-self-static-member/case.trn
// Namespace: local-function-self-static-member
pub static TERRANE_STATIC_COUNTER_TOTAL: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(0_i128),
));
#[derive(Clone)]
pub struct Counter {
    pub value: terrane_int_support::Int,
}
impl Counter {
    pub fn terrane_construct() -> Self {
        Self {
            value: terrane_int_support::Int::from(4_i128),
        }
    }
    pub fn increment(&self) -> terrane_int_support::Int {
        fn read() -> terrane_int_support::Int {
            return {
                let __terrane_value = TERRANE_STATIC_COUNTER_TOTAL
                    .lock()
                    .expect("static field lock poisoned")
                    .clone();
                __terrane_value
            };
        }
        {
            let __terrane_static_value: terrane_int_support::Int = {
                let __terrane_value = TERRANE_STATIC_COUNTER_TOTAL
                    .lock()
                    .expect("static field lock poisoned")
                    .clone();
                __terrane_value
            } + terrane_int_support::Int::from(1_i128);
            *TERRANE_STATIC_COUNTER_TOTAL.lock().expect("static field lock poisoned") = __terrane_static_value;
        }
        return read();
    }
    pub fn read_closure(&self) -> terrane_int_support::Int {
        let offset: i64;
        let callback: std::sync::Arc<dyn Fn() -> terrane_int_support::Int + Send + Sync>;
        offset = 3;
        callback = {
            let offset = offset.clone();
            let this = self.clone();
            std::sync::Arc::new(move || -> terrane_int_support::Int {
                return this.value.clone()
                    + {
                        let __terrane_value = TERRANE_STATIC_COUNTER_TOTAL
                            .lock()
                            .expect("static field lock poisoned")
                            .clone();
                        __terrane_value
                    } + terrane_int_support::Int::from(offset as i128);
            })
        };
        return callback();
    }
}
pub static TERRANE_STATIC_STATICCOUNTER_TOTAL: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(7_i128),
));
#[derive(Clone)]
pub struct StaticCounter {}
impl StaticCounter {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn terrane_static_read() -> terrane_int_support::Int {
        fn nested_terrane_local_function_self_static_member() -> terrane_int_support::Int {
            return {
                let __terrane_value = TERRANE_STATIC_STATICCOUNTER_TOTAL
                    .lock()
                    .expect("static field lock poisoned")
                    .clone();
                __terrane_value
            };
        }
        return nested_terrane_local_function_self_static_member();
    }
    pub fn terrane_static_read_closure() -> terrane_int_support::Int {
        let offset: i64;
        let callback: std::sync::Arc<dyn Fn() -> terrane_int_support::Int + Send + Sync>;
        offset = 5;
        callback = {
            let offset = offset.clone();
            std::sync::Arc::new(move || -> terrane_int_support::Int {
                return {
                    let __terrane_value = TERRANE_STATIC_STATICCOUNTER_TOTAL
                        .lock()
                        .expect("static field lock poisoned")
                        .clone();
                    __terrane_value
                } + terrane_int_support::Int::from(offset as i128);
            })
        };
        return callback();
    }
    pub fn terrane_static_read_explicit() -> terrane_int_support::Int {
        let callback: std::sync::Arc<dyn Fn() -> terrane_int_support::Int + Send + Sync>;
        callback = {
            std::sync::Arc::new(move || -> terrane_int_support::Int {
                return {
                    let __terrane_value = TERRANE_STATIC_STATICCOUNTER_TOTAL
                        .lock()
                        .expect("static field lock poisoned")
                        .clone();
                    __terrane_value
                };
            })
        };
        return callback();
    }
}
pub static TERRANE_STATIC_INHERITEDCOUNTER_TOTAL: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(2_i128),
));
#[derive(Clone)]
pub struct InheritedCounterStorage {}
impl InheritedCounterStorage {
    pub fn terrane_construct() -> Self {
        Self {}
    }
}
#[derive(Clone)]
pub enum InheritedCounter {
    Own(InheritedCounterStorage),
    DerivedCounter(DerivedCounter),
}
impl InheritedCounter {
    pub fn terrane_construct() -> Self {
        Self::Own(InheritedCounterStorage::terrane_construct())
    }
    pub fn terrane_static_read() -> terrane_int_support::Int {
        fn nested_terrane_local_function_self_static_member() -> terrane_int_support::Int {
            return {
                let __terrane_value = TERRANE_STATIC_INHERITEDCOUNTER_TOTAL
                    .lock()
                    .expect("static field lock poisoned")
                    .clone();
                __terrane_value
            };
        }
        return nested_terrane_local_function_self_static_member();
    }
    pub fn terrane_static_read_closure() -> terrane_int_support::Int {
        let callback: std::sync::Arc<dyn Fn() -> terrane_int_support::Int + Send + Sync>;
        callback = {
            std::sync::Arc::new(move || -> terrane_int_support::Int {
                return {
                    let __terrane_value = TERRANE_STATIC_INHERITEDCOUNTER_TOTAL
                        .lock()
                        .expect("static field lock poisoned")
                        .clone();
                    __terrane_value
                };
            })
        };
        return callback();
    }
}
pub static TERRANE_STATIC_DERIVEDCOUNTER_TOTAL: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(2_i128),
));
#[derive(Clone)]
pub struct DerivedCounter {}
impl DerivedCounter {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn terrane_static_read() -> terrane_int_support::Int {
        fn nested_terrane_local_function_self_static_member() -> terrane_int_support::Int {
            return {
                let __terrane_value = TERRANE_STATIC_DERIVEDCOUNTER_TOTAL
                    .lock()
                    .expect("static field lock poisoned")
                    .clone();
                __terrane_value
            };
        }
        return nested_terrane_local_function_self_static_member();
    }
    pub fn terrane_static_read_closure() -> terrane_int_support::Int {
        let callback: std::sync::Arc<dyn Fn() -> terrane_int_support::Int + Send + Sync>;
        callback = {
            std::sync::Arc::new(move || -> terrane_int_support::Int {
                return {
                    let __terrane_value = TERRANE_STATIC_DERIVEDCOUNTER_TOTAL
                        .lock()
                        .expect("static field lock poisoned")
                        .clone();
                    __terrane_value
                };
            })
        };
        return callback();
    }
}
fn test_scenario_terrane_local_function_self_static_member() {
    let item: Counter;
    item = Counter::terrane_construct();
    println!("{}", terrane_scalar_support::scalar_text(&item.increment()));
    println!("{}", terrane_scalar_support::scalar_text(&item.read_closure()));
    println!(
        "{}", terrane_scalar_support::scalar_text(&StaticCounter::terrane_static_read())
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&StaticCounter::terrane_static_read_closure())
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&StaticCounter::terrane_static_read_explicit())
    );
    {
        let __terrane_static_value: terrane_int_support::Int = terrane_int_support::Int::from(
            9_i128,
        );
        *TERRANE_STATIC_DERIVEDCOUNTER_TOTAL
            .lock()
            .expect("static field lock poisoned") = __terrane_static_value;
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&InheritedCounter::terrane_static_read())
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&DerivedCounter::terrane_static_read())
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&InheritedCounter::terrane_static_read_closure())
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&DerivedCounter::terrane_static_read_closure())
    );
}
// Source: tests/integration/loop-binder-owner-rebind/case.trn
// Namespace: loop-binder-owner-rebind
fn shared_shared() {
    let mut values: terrane_collection_support::List<terrane_int_support::Int>;
    let mut value: &terrane_int_support::Int;
    values = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(1_i128)]);
    let __terrane_iterable_0 = &values;
    let mut __terrane_iterator_0 = __terrane_iterable_0.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&* value));
    }
    values = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(2_i128),
            terrane_int_support::Int::from(3_i128)
        ],
    );
    let __terrane_iterable_1 = &values;
    let mut __terrane_iterator_1 = __terrane_iterable_1.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_1.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&* value));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
}
fn shared_exclusive() {
    let mut values: terrane_collection_support::List<terrane_int_support::Int>;
    let mut value: &terrane_int_support::Int;
    values = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(1_i128)]);
    let __terrane_iterable_2 = &values;
    let mut __terrane_iterator_2 = __terrane_iterable_2.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_2.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&* value));
    }
    values = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(2_i128),
            terrane_int_support::Int::from(3_i128)
        ],
    );
    let __terrane_iterable_3 = &mut values;
    let mut __terrane_iterator_3 = __terrane_iterable_3.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_3.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&* value));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
}
fn exclusive_shared() {
    let mut values: terrane_collection_support::List<terrane_int_support::Int>;
    let mut value: &terrane_int_support::Int;
    values = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(1_i128)]);
    let __terrane_iterable_4 = &mut values;
    let mut __terrane_iterator_4 = __terrane_iterable_4.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_4.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&* value));
    }
    values = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(2_i128),
            terrane_int_support::Int::from(3_i128)
        ],
    );
    let __terrane_iterable_5 = &values;
    let mut __terrane_iterator_5 = __terrane_iterable_5.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_5.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&* value));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
}
fn exclusive_exclusive() {
    let mut values: terrane_collection_support::List<terrane_int_support::Int>;
    let mut value: &terrane_int_support::Int;
    values = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(1_i128)]);
    let __terrane_iterable_6 = &mut values;
    let mut __terrane_iterator_6 = __terrane_iterable_6.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_6.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&* value));
    }
    values = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(2_i128),
            terrane_int_support::Int::from(3_i128)
        ],
    );
    let __terrane_iterable_7 = &mut values;
    let mut __terrane_iterator_7 = __terrane_iterable_7.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_7.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&* value));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
}
fn test_scenario_terrane_loop_binder_owner_rebind() {
    shared_shared();
    shared_exclusive();
    exclusive_shared();
    exclusive_exclusive();
}
// Source: tests/integration/loop-body-backedge-arithmetic/case.trn
// Namespace: conformance/loop-body-backedge-arithmetic
fn inferred() {
    let mut count: terrane_int_support::Int;
    let mut total: terrane_int_support::Int;
    let mut result: terrane_int_support::Int;
    let mut typed_result: terrane_int_support::Int;
    let mut step: terrane_int_support::Int;
    let mut composed: terrane_int_support::Int;
    let mut chained: terrane_int_support::Int;
    let mut comparison: bool;
    let mut previous: Option<terrane_int_support::Int> = None;
    count = terrane_int_support::Int::from(0_i128);
    total = terrane_int_support::Int::from(0_i128);
    while count < terrane_int_support::Int::from(3_i128) {
        count = &count + &terrane_int_support::Int::from(1_i128);
        if count > terrane_int_support::Int::from(1_i128) {
            result = &*previous
                .as_ref()
                .unwrap_or_else(|| __terrane_uninitialized_binding(
                    "previous",
                    "case.trn",
                    10,
                    22,
                )) + &terrane_int_support::Int::from(1_i128);
            typed_result = &*previous
                .as_ref()
                .unwrap_or_else(|| __terrane_uninitialized_binding(
                    "previous",
                    "case.trn",
                    11,
                    32,
                )) + &terrane_int_support::Int::from(1_i128);
            step = previous
                .as_ref()
                .unwrap_or_else(|| __terrane_uninitialized_binding(
                    "previous",
                    "case.trn",
                    12,
                    20,
                ))
                .clone();
            composed = &step * &terrane_int_support::Int::from(2_i128)
                + terrane_int_support::Int::from(1_i128);
            chained = &step + &terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128)
                + terrane_int_support::Int::from(1_i128);
            comparison = *previous
                .as_ref()
                .unwrap_or_else(|| __terrane_uninitialized_binding(
                    "previous",
                    "case.trn",
                    15,
                    26,
                )) > terrane_int_support::Int::from(1_i128);
            total = &total + &step;
            println!("{}", terrane_scalar_support::scalar_text(&result));
            println!("{}", terrane_scalar_support::scalar_text(&typed_result));
            println!("{}", terrane_scalar_support::scalar_text(&composed));
            println!("{}", terrane_scalar_support::scalar_text(&chained));
            println!("{}", terrane_scalar_support::scalar_text(&comparison));
        }
        let _ = previous.insert(count.clone());
    }
    println!("{}", terrane_scalar_support::scalar_text(&total));
}
fn typed() {
    let mut total: terrane_int_support::Int;
    let mut count: terrane_int_support::Int;
    let mut previous: Option<terrane_int_support::Int> = None;
    total = terrane_int_support::Int::from(0_i128);
    count = terrane_int_support::Int::from(1_i128);
    '__terrane_break_0: while count < terrane_int_support::Int::from(4_i128) {
        '__terrane_continue_0: {
            if count > terrane_int_support::Int::from(1_i128) {
                total = &total
                    + &*previous
                        .as_ref()
                        .unwrap_or_else(|| __terrane_uninitialized_binding(
                            "previous",
                            "case.trn",
                            29,
                            29,
                        ));
            }
            let _ = previous.insert(count.clone());
        }
        count = count.clone() + terrane_int_support::Int::from(1_i128);
    }
    println!("{}", terrane_scalar_support::scalar_text(&total));
}
fn test_scenario_terrane_conformance_loop_body_backedge_arithmetic() {
    inferred();
    typed();
}
// Source: tests/integration/loop-body-backedge-for/case.trn
// Namespace: conformance/loop-body-backedge-for
fn test_scenario_terrane_conformance_loop_body_backedge_for() {
    let mut first: bool;
    let mut item: String;
    let mut previous: Option<String> = None;
    first = true;
    {
        let __terrane_iterable_0 = &String::from("abc");
        let mut __terrane_iterator_0 = terrane_string_support::graphemes(
            &__terrane_iterable_0,
        );
        loop {
            item = match __terrane_iterator_0.next() {
                Some(item) => item,
                None => break,
            };
            if !first {
                println!(
                    "{}", terrane_scalar_support::scalar_text(&previous.as_ref()
                    .unwrap_or_else(| | __terrane_uninitialized_binding("previous",
                    "case.trn", 8, 20)))
                );
            }
            let _ = previous.insert(item);
            first = false;
        }
    }
}
// Source: tests/integration/loop-body-backedge-inferred-rhs/case.trn
// Namespace: conformance/loop-body-backedge-inferred-rhs
fn test_scenario_terrane_conformance_loop_body_backedge_inferred_rhs() {
    let mut first: bool;
    let mut current: String;
    let mut observed: String;
    let mut item: Option<String> = None;
    first = true;
    {
        let __terrane_iterable_0 = &String::from("abc");
        let mut __terrane_iterator_0 = terrane_string_support::graphemes(
            &__terrane_iterable_0,
        );
        loop {
            current = match __terrane_iterator_0.next() {
                Some(item) => item,
                None => break,
            };
            if !first {
                observed = item
                    .as_ref()
                    .unwrap_or_else(|| __terrane_uninitialized_binding(
                        "item",
                        "case.trn",
                        8,
                        24,
                    ))
                    .clone();
                println!("{}", terrane_scalar_support::scalar_text(&observed));
            }
            let _ = item.insert(current);
            first = false;
        }
    }
}
// Source: tests/integration/loop-body-backedge-while/case.trn
// Namespace: conformance/loop-body-backedge-while
fn test_scenario_terrane_conformance_loop_body_backedge_while() {
    let mut index: terrane_int_support::Int;
    let mut item: Option<String> = None;
    index = terrane_int_support::Int::from(0_i128);
    while index < terrane_int_support::Int::from(3_i128) {
        if index > terrane_int_support::Int::from(0_i128) {
            println!(
                "{}", terrane_scalar_support::scalar_text(&item.as_ref().unwrap_or_else(|
                | __terrane_uninitialized_binding("item", "case.trn", 8, 20)))
            );
        }
        if index == terrane_int_support::Int::from(0_i128) {
            let _ = item.insert(String::from("a"));
        } else {
            let _ = item.insert(String::from("b"));
        }
        index = index.clone() + terrane_int_support::Int::from(1_i128);
        continue;
    }
}
// Source: tests/integration/loop-shadowing-scope/case.trn
// Namespace: loop-shadowing-scope
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF43S130 {
    Arm0(terrane_collection_support::List<String>),
    Arm1(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF43S130 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(_) => {
                unreachable!("semantic display refinement excludes this union arm")
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF43S316 {
    Arm0(
        terrane_collection_support::Entry<
            String,
            terrane_collection_support::List<terrane_int_support::Int>,
        >,
    ),
    Arm1(terrane_int_support::Int),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF43S316 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(_) => {
                unreachable!("semantic display refinement excludes this union arm")
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
fn value_terrane_loop_shadowing_scope() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(1_i128);
}
fn test_scenario_terrane_loop_shadowing_scope() {
    let mut items: TerraneUnionF43S130;
    let groups: terrane_collection_support::Map<
        String,
        terrane_collection_support::List<terrane_int_support::Int>,
    >;
    let mut entry: Option<TerraneUnionF43S316> = None;
    let numbers: terrane_collection_support::List<terrane_int_support::Int>;
    let numbers_2: String;
    let mut value_2: i64;
    let copy: terrane_int_support::Int;
    items = TerraneUnionF43S130::Arm0(
        terrane_collection_support::List::<
            String,
        >::new(vec![String::from("ab"), String::from("c")]),
    );
    let __terrane_iterable_0 = match &items {
        TerraneUnionF43S130::Arm0(value) => value,
        _ => unreachable!("flow-proven storage refinement"),
    }
        .clone();
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        items = TerraneUnionF43S130::Arm1(
            match __terrane_iterator_0.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            },
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &items {
            TerraneUnionF43S130::Arm1(value) => value, _ =>
            unreachable!("flow-proven storage refinement") })
        );
    }
    if matches!(&&items, TerraneUnionF43S130::Arm1(_)) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &items {
            TerraneUnionF43S130::Arm1(value) => value, _ =>
            unreachable!("flow-proven storage refinement") })
        );
    }
    groups = terrane_collection_support::Map::<
        String,
        terrane_collection_support::List<terrane_int_support::Int>,
    >::new(
        vec![
            terrane_collection_support::Entry::new(String::from("first"),
            terrane_collection_support::List::< terrane_int_support::Int
            >::new(vec![terrane_int_support::Int::from(1_i128),
            terrane_int_support::Int::from(2_i128)]))
        ],
    );
    let __terrane_iterable_1 = groups;
    let mut __terrane_iterator_1 = terrane_collection_support::Iterable::terrane_iterator(
        &__terrane_iterable_1,
    );
    loop {
        let _ = entry
            .insert(
                TerraneUnionF43S316::Arm0(
                    match __terrane_iterator_1.next() {
                        terrane_collection_support::IterationStep::Item(item) => item,
                        terrane_collection_support::IterationStep::End => break,
                    },
                ),
            );
        let __terrane_iterable_2 = match entry
            .as_ref()
            .expect("flow-proven available binding")
        {
            TerraneUnionF43S316::Arm0(value) => value,
            _ => unreachable!("flow-proven storage refinement"),
        }
            .value
            .clone();
        let mut __terrane_iterator_2 = terrane_collection_support::slice_iterator(
            __terrane_iterable_2.as_slice(),
        );
        loop {
            let _ = entry
                .insert(
                    TerraneUnionF43S316::Arm1(
                        match __terrane_iterator_2.next() {
                            terrane_collection_support::IterationStep::Item(item) => item,
                            terrane_collection_support::IterationStep::End => break,
                        },
                    ),
                );
            println!(
                "{}", terrane_scalar_support::scalar_text(&match entry.as_ref()
                .expect("flow-proven available binding") {
                TerraneUnionF43S316::Arm1(value) => value, _ =>
                unreachable!("flow-proven storage refinement") })
            );
        }
    }
    if matches!(
        &entry.as_ref().unwrap_or_else(|| __terrane_uninitialized_binding("entry",
        "case.trn", 18, 6)), TerraneUnionF43S316::Arm1(_)
    ) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match entry.as_ref()
            .unwrap_or_else(| | __terrane_uninitialized_binding("entry", "case.trn", 19,
            12)) { TerraneUnionF43S316::Arm1(value) => value, _ =>
            unreachable!("flow-proven storage refinement") })
        );
    }
    numbers = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(1_i128),
            terrane_int_support::Int::from(2_i128)
        ],
    );
    let _ = &numbers;
    let __terrane_replacement = String::from("ab");
    drop(numbers);
    numbers_2 = __terrane_replacement;
    println!("{}", terrane_scalar_support::scalar_text(&numbers_2));
    println!("{}", terrane_scalar_support::scalar_text(&numbers_2));
    println!(
        "{}", terrane_scalar_support::scalar_text(&value_terrane_loop_shadowing_scope())
    );
    value_2 = 5;
    copy = terrane_int_support::Int::from(value_2 as i128);
    println!("{}", terrane_scalar_support::scalar_text(&copy));
    value_2 = __terrane_raised(
        terrane_int_support::coerce::<
            i64,
        >(
            &(terrane_int_support::Int::from(value_2 as i128)
                + terrane_int_support::Int::from(1_i128)),
        ),

            145 /* terrane-site: tests/integration/loop-shadowing-scope/case.trn:31:15-31:24 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&value_2));
}
// Source: tests/integration/mutable-loop-loan-boundaries/case.trn
// Namespace: mutable-loop-loan-boundaries
fn test_scenario_terrane_mutable_loop_loan_boundaries() {
    let mut values: terrane_collection_support::List<terrane_int_support::Int>;
    let mut other: terrane_collection_support::List<terrane_int_support::Int>;
    let mut value: &terrane_int_support::Int;
    values = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(1_i128),
            terrane_int_support::Int::from(2_i128)
        ],
    );
    other = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(3_i128)]);
    let __terrane_iterable_0 = &mut values;
    let mut __terrane_iterator_0 = __terrane_iterable_0.terrane_borrowing_iterator();
    {
        let __terrane_list_append_0 = other.make_unique();
        loop {
            value = match __terrane_iterator_0.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            };
            println!("{}", terrane_scalar_support::scalar_text(&* value));
            {
                let __terrane_collection_argument_0 = terrane_int_support::Int::from(
                    4_i128,
                );
                __terrane_list_append_0.push(__terrane_collection_argument_0);
            };
        }
    }
    {
        let __terrane_collection_argument_0 = terrane_int_support::Int::from(5_i128);
        values.append(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(other
        .length()))
    );
    let __terrane_iterable_1 = &mut values;
    let mut __terrane_iterator_1 = __terrane_iterable_1.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_1.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&* value));
        break;
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
}
// Source: tests/integration/name-aliasing/case.trn
// Namespace: name-aliasing
static __TERRANE_F45_ORIGINAL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| String::from(
    "namespace",
));
static __TERRANE_F45_ALIAS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    (*__TERRANE_F45_ORIGINAL).clone()
});
fn test_scenario_terrane_name_aliasing() {
    let local: String;
    let copy: String;
    local = String::from("function");
    copy = local;
    println!("{}", terrane_scalar_support::scalar_text(&* __TERRANE_F45_ALIAS));
    println!("{}", terrane_scalar_support::scalar_text(&copy));
}
// Source: tests/integration/nested-collection-for-binding/case.trn
// Namespace: nested-collection-for-binding
fn test_scenario_terrane_nested_collection_for_binding() {
    let nested: terrane_collection_support::List<
        terrane_collection_support::List<terrane_int_support::Int>,
    >;
    let mut row: terrane_collection_support::List<terrane_int_support::Int>;
    let groups: terrane_collection_support::Map<
        String,
        terrane_collection_support::List<terrane_int_support::Int>,
    >;
    let mut group: terrane_collection_support::Entry<
        String,
        terrane_collection_support::List<terrane_int_support::Int>,
    >;
    nested = terrane_collection_support::List::<
        terrane_collection_support::List<terrane_int_support::Int>,
    >::new(
        vec![
            terrane_collection_support::List::< terrane_int_support::Int
            >::new(vec![terrane_int_support::Int::from(1_i128),
            terrane_int_support::Int::from(2_i128)]), terrane_collection_support::List::<
            terrane_int_support::Int >::new(vec![terrane_int_support::Int::from(3_i128)])
        ],
    );
    let __terrane_iterable_0 = nested;
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        row = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(row
            .length())), terrane_scalar_support::scalar_text(&{ let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            146 /* terrane-site: tests/integration/nested-collection-for-binding/case.trn:7:28-7:29 */);
            __terrane_raised(row.get_or_error(__terrane_index), 147 /* terrane-site: tests/integration/nested-collection-for-binding/case.trn:7:24-7:30 */) })
        );
    }
    groups = terrane_collection_support::Map::<
        String,
        terrane_collection_support::List<terrane_int_support::Int>,
    >::new(
        vec![
            terrane_collection_support::Entry::< String, terrane_collection_support::List
            < terrane_int_support::Int >>::new(String::from("a"),
            terrane_collection_support::List::< terrane_int_support::Int
            >::new(vec![terrane_int_support::Int::from(4_i128),
            terrane_int_support::Int::from(5_i128)]))
        ],
    );
    let __terrane_iterable_1 = groups;
    let mut __terrane_iterator_1 = terrane_collection_support::Iterable::terrane_iterator(
        &__terrane_iterable_1,
    );
    loop {
        group = match __terrane_iterator_1.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_owner_0 =
            group.value.clone(); { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
            148 /* terrane-site: tests/integration/nested-collection-for-binding/case.trn:10:24-10:25 */);
            __terrane_raised(__terrane_receiver_owner_0.get_or_error(__terrane_index),
            149 /* terrane-site: tests/integration/nested-collection-for-binding/case.trn:10:12-10:26 */) } })
        );
    }
}
// Source: tests/integration/nested-inline-finalizers/case.trn
// Namespace: nested-inline-finalizers
fn trial_terrane_nested_inline_finalizers(
    mode: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    let first: String;
    let next: String;
    let mut view: &String;
    let mut index: terrane_int_support::Int;
    first = String::from("first");
    next = String::from("next");
    view = &first;
    println!("{}", terrane_scalar_support::scalar_text(&* view));
    index = terrane_int_support::Int::from(0_i128);
    '__terrane_break_0: while index < terrane_int_support::Int::from(3_i128) {
        '__terrane_continue_0: {
            #[allow(unused_labels, unreachable_code)]
            '__terrane_after_0: {
                '__terrane_pending_continue_0: {
                    '__terrane_pending_break_0: {
                        let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_0: {
                            let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                                '__terrane_normal_0: {
                                    let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                                        if index == terrane_int_support::Int::from(0_i128) {
                                            break '__terrane_pending_continue_0;
                                        }
                                        if mode == terrane_int_support::Int::from(0_i128) {
                                            break '__terrane_pending_break_0;
                                        }
                                        if mode == terrane_int_support::Int::from(1_i128) {
                                            break '__terrane_pending_return_0 terrane_int_support::Int::from(
                                                11_i128,
                                            );
                                        }
                                        break '__terrane_catch_0 TerraneError::raised(
                                            TerraneErrorKind::ArithmeticOverflow,

                                                150 /* terrane-site: tests/integration/nested-inline-finalizers/case.trn:18:13-18:38 */,
                                        );
                                    };
                                    if __terrane_error_0.kind
                                        == TerraneErrorKind::ArithmeticOverflow
                                    {
                                        if mode < terrane_int_support::Int::from(4_i128) {
                                            break '__terrane_pending_error_0 __terrane_error_0
                                                .clone()
                                                .at(

                                                        151 /* terrane-site: tests/integration/nested-inline-finalizers/case.trn:21:17-21:22 */,
                                                );
                                        }
                                        break '__terrane_normal_0;
                                    }
                                    break '__terrane_pending_error_0 __terrane_error_0;
                                }
                                #[allow(unused_labels, unreachable_code)]
                                '__terrane_after_1: {
                                    '__terrane_pending_continue_1: {
                                        '__terrane_pending_break_1: {
                                            let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_1: {
                                                let __terrane_pending_error: TerraneError = '__terrane_pending_error_1: {
                                                    println!(
                                                        "{}{}", String::from("step "),
                                                        terrane_scalar_support::scalar_text(&index)
                                                    );
                                                    if mode == terrane_int_support::Int::from(3_i128)
                                                        && index == terrane_int_support::Int::from(1_i128)
                                                    {
                                                        break '__terrane_pending_return_1 terrane_int_support::Int::from(
                                                            33_i128,
                                                        );
                                                    }
                                                    view = &next;
                                                    let _ = &view;
                                                    println!(
                                                        "{}", terrane_scalar_support::scalar_text(&* view)
                                                    );
                                                    break '__terrane_after_1;
                                                };
                                            };
                                            view = &next;
                                            let _ = &view;
                                            println!(
                                                "{}", terrane_scalar_support::scalar_text(&* view)
                                            );
                                            return Ok(__terrane_pending_value);
                                        };
                                    };
                                }
                                break '__terrane_after_0;
                            };
                            #[allow(unused_labels, unreachable_code)]
                            '__terrane_after_2: {
                                '__terrane_pending_continue_2: {
                                    '__terrane_pending_break_2: {
                                        let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_2: {
                                            let __terrane_pending_error: TerraneError = '__terrane_pending_error_2: {
                                                println!(
                                                    "{}{}", String::from("step "),
                                                    terrane_scalar_support::scalar_text(&index)
                                                );
                                                if mode == terrane_int_support::Int::from(3_i128)
                                                    && index == terrane_int_support::Int::from(1_i128)
                                                {
                                                    break '__terrane_pending_return_2 terrane_int_support::Int::from(
                                                        33_i128,
                                                    );
                                                }
                                                view = &next;
                                                let _ = &view;
                                                println!(
                                                    "{}", terrane_scalar_support::scalar_text(&* view)
                                                );
                                                break '__terrane_after_2;
                                            };
                                        };
                                        view = &next;
                                        let _ = &view;
                                        println!(
                                            "{}", terrane_scalar_support::scalar_text(&* view)
                                        );
                                        return Ok(__terrane_pending_value);
                                    };
                                };
                            }
                            return Err(__terrane_pending_error);
                        };
                        #[allow(unused_labels, unreachable_code)]
                        '__terrane_after_3: {
                            '__terrane_pending_continue_3: {
                                '__terrane_pending_break_3: {
                                    let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_3: {
                                        let __terrane_pending_error: TerraneError = '__terrane_pending_error_3: {
                                            println!(
                                                "{}{}", String::from("step "),
                                                terrane_scalar_support::scalar_text(&index)
                                            );
                                            if mode == terrane_int_support::Int::from(3_i128)
                                                && index == terrane_int_support::Int::from(1_i128)
                                            {
                                                break '__terrane_pending_return_3 terrane_int_support::Int::from(
                                                    33_i128,
                                                );
                                            }
                                            view = &next;
                                            let _ = &view;
                                            println!(
                                                "{}", terrane_scalar_support::scalar_text(&* view)
                                            );
                                            break '__terrane_after_3;
                                        };
                                    };
                                    view = &next;
                                    let _ = &view;
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&* view)
                                    );
                                    return Ok(__terrane_pending_value);
                                };
                            };
                        }
                        return Ok(__terrane_pending_value);
                    };
                    #[allow(unused_labels, unreachable_code)]
                    '__terrane_after_4: {
                        '__terrane_pending_continue_4: {
                            '__terrane_pending_break_4: {
                                let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_4: {
                                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_4: {
                                        println!(
                                            "{}{}", String::from("step "),
                                            terrane_scalar_support::scalar_text(&index)
                                        );
                                        if mode == terrane_int_support::Int::from(3_i128)
                                            && index == terrane_int_support::Int::from(1_i128)
                                        {
                                            break '__terrane_pending_return_4 terrane_int_support::Int::from(
                                                33_i128,
                                            );
                                        }
                                        view = &next;
                                        let _ = &view;
                                        println!(
                                            "{}", terrane_scalar_support::scalar_text(&* view)
                                        );
                                        break '__terrane_after_4;
                                    };
                                };
                                view = &next;
                                let _ = &view;
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&* view)
                                );
                                return Ok(__terrane_pending_value);
                            };
                        };
                    }
                    break '__terrane_break_0;
                };
                #[allow(unused_labels, unreachable_code)]
                '__terrane_after_5: {
                    '__terrane_pending_continue_5: {
                        '__terrane_pending_break_5: {
                            let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_5: {
                                let __terrane_pending_error: TerraneError = '__terrane_pending_error_5: {
                                    println!(
                                        "{}{}", String::from("step "),
                                        terrane_scalar_support::scalar_text(&index)
                                    );
                                    if mode == terrane_int_support::Int::from(3_i128)
                                        && index == terrane_int_support::Int::from(1_i128)
                                    {
                                        break '__terrane_pending_return_5 terrane_int_support::Int::from(
                                            33_i128,
                                        );
                                    }
                                    view = &next;
                                    let _ = &view;
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&* view)
                                    );
                                    break '__terrane_after_5;
                                };
                            };
                            view = &next;
                            let _ = &view;
                            println!("{}", terrane_scalar_support::scalar_text(&* view));
                            return Ok(__terrane_pending_value);
                        };
                    };
                }
                break '__terrane_continue_0;
            }
            println!("{}", String::from("after body"));
        }
        index = &index + &terrane_int_support::Int::from(1_i128);
    }
    return Ok(&terrane_int_support::Int::from(100_i128) + &index);
}
fn separate(terminal: bool) -> terrane_int_support::Int {
    let mut retained: Option<String> = None;
    let first: String;
    let next: String;
    let mut view: &String;
    let mut moved: Option<String> = None;
    let _ = retained.insert(String::from("retained"));
    first = String::from("first");
    next = String::from("next");
    view = &first;
    println!("{}", terrane_scalar_support::scalar_text(&* view));
    #[allow(unused_labels)]
    '__terrane_break_1: loop {
        #[allow(unused_labels, unreachable_code)]
        '__terrane_after_6: {
            '__terrane_pending_continue_6: {
                '__terrane_pending_break_6: {
                    let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_6: {
                        let __terrane_pending_error: TerraneError = '__terrane_pending_error_6: {
                            if terminal {
                                let _ = moved
                                    .insert(retained.take().expect("flow-proven availability"));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                    .expect("flow-proven available binding"))
                                );
                                break '__terrane_pending_return_6 terrane_int_support::Int::from(
                                    6_i128,
                                );
                            }
                            break '__terrane_pending_break_6;
                        };
                    };
                    view = &next;
                    let _ = &view;
                    println!("{}", terrane_scalar_support::scalar_text(&* view));
                    return __terrane_pending_value;
                };
                view = &next;
                let _ = &view;
                println!("{}", terrane_scalar_support::scalar_text(&* view));
                break '__terrane_break_1;
            };
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&retained.as_ref()
        .expect("flow-proven available binding"))
    );
    return terrane_int_support::Int::from(7_i128);
}
fn test_scenario_terrane_nested_inline_finalizers() {
    let mut mode: terrane_int_support::Int;
    mode = terrane_int_support::Int::from(0_i128);
    '__terrane_break_2: while mode < terrane_int_support::Int::from(5_i128) {
        '__terrane_continue_2: {
            let __terrane_completion_7: TerraneCompletion<()> = (|| {
                let __terrane_try_7: TerraneCompletion<()> = (|| {
                    println!(
                        "{}",
                        terrane_scalar_support::scalar_text(&__terrane_traced_completion!(trial_terrane_nested_inline_finalizers(mode
                        .clone()), 152 /* terrane-site: tests/integration/nested-inline-finalizers/case.trn:55:21-55:32 */))
                    );
                    TerraneCompletion::Normal
                })();
                match __terrane_try_7 {
                    TerraneCompletion::Return(value) => {
                        return TerraneCompletion::Return(value);
                    }
                    TerraneCompletion::Break => return TerraneCompletion::Break,
                    TerraneCompletion::Continue => return TerraneCompletion::Continue,
                    TerraneCompletion::Normal => {}
                    TerraneCompletion::Error(__terrane_error_7) => {
                        let mut __terrane_handled_7 = false;
                        if !__terrane_handled_7
                            && __terrane_error_7.kind
                                == TerraneErrorKind::ArithmeticOverflow
                        {
                            __terrane_handled_7 = true;
                            println!("{}", String::from("escaped"));
                        }
                        if !__terrane_handled_7 {
                            return TerraneCompletion::Error(__terrane_error_7);
                        }
                    }
                }
                TerraneCompletion::Normal
            })();
            match __terrane_completion_7 {
                TerraneCompletion::Normal => {}
                TerraneCompletion::Return(value) => return value,
                TerraneCompletion::Error(error) => __terrane_uncaught(error),
                TerraneCompletion::Break => break '__terrane_break_2,
                TerraneCompletion::Continue => {
                    __terrane_generated_defect("non-continuing try produced continue")
                }
            }
        }
        mode = &mode + &terrane_int_support::Int::from(1_i128);
    }
    println!("{}", terrane_scalar_support::scalar_text(&separate(true)));
    println!("{}", terrane_scalar_support::scalar_text(&separate(false)));
}
// Source: tests/integration/partial-field-finalizer-restoration/case.trn
// Namespace: partial-field-finalizer-restoration
#[derive(Clone)]
pub struct TerraneNsPartialFieldFinalizerRestorationRecordIdentity2F7061727469616C2D6669656C642D66696E616C697A65722D726573746F726174696F6E007265636F7264 {
    pub value: String,
}
impl TerraneNsPartialFieldFinalizerRestorationRecordIdentity2F7061727469616C2D6669656C642D66696E616C697A65722D726573746F726174696F6E007265636F7264 {
    pub fn terrane_construct() -> Self {
        Self {
            value: String::from("saved"),
        }
    }
}
fn test_scenario_terrane_partial_field_finalizer_restoration() {
    let mut owned: TerraneNsPartialFieldFinalizerRestorationRecordIdentity2F7061727469616C2D6669656C642D66696E616C697A65722D726573746F726174696F6E007265636F7264;
    let mut i: terrane_int_support::Int;
    let mut taken: Option<String> = None;
    owned = TerraneNsPartialFieldFinalizerRestorationRecordIdentity2F7061727469616C2D6669656C642D66696E616C697A65722D726573746F726174696F6E007265636F7264::terrane_construct();
    i = terrane_int_support::Int::from(0_i128);
    '__terrane_break_0: while i < terrane_int_support::Int::from(2_i128) {
        '__terrane_continue_0: {
            #[allow(unused_labels, unreachable_code)]
            '__terrane_after_0: {
                let __terrane_completion_0: TerraneCompletion<()> = '__terrane_completion_0: {
                    break '__terrane_completion_0 TerraneCompletion::Continue;
                };
                if i == terrane_int_support::Int::from(1_i128) {
                    let _ = taken.insert(owned.value);
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&taken.as_ref()
                        .expect("flow-proven available binding"))
                    );
                    break '__terrane_break_0;
                }
                println!("{}", String::from("continue"));
                match __terrane_completion_0 {
                    TerraneCompletion::Continue => break '__terrane_continue_0,
                    _ => __terrane_generated_defect("unexpected inline try completion"),
                }
            }
        }
        i = i.clone() + terrane_int_support::Int::from(1_i128);
    }
    {
        let __terrane_value: String = String::from("restored");
        owned.value = __terrane_value;
    }
    println!("{}", terrane_scalar_support::scalar_text(&owned.value));
}
// Source: tests/integration/reference-reassign-reaching-assignments/case.trn
// Namespace: reference-reassign-reaching-assignments
fn test_scenario_terrane_reference_reassign_reaching_assignments() {
    let mut a: terrane_int_support::Int;
    let mut b: terrane_int_support::Int;
    let mut c: terrane_int_support::Int;
    let mut r: &terrane_int_support::Int;
    let mutable_value: &mut terrane_int_support::Int;
    a = terrane_int_support::Int::from(1_i128);
    b = terrane_int_support::Int::from(2_i128);
    c = terrane_int_support::Int::from(3_i128);
    r = &a;
    println!("{}", terrane_scalar_support::scalar_text(&* r));
    r = &b;
    a = terrane_int_support::Int::from(4_i128);
    println!("{}", terrane_scalar_support::scalar_text(&* r));
    r = &c;
    b = terrane_int_support::Int::from(5_i128);
    println!("{}", terrane_scalar_support::scalar_text(&b));
    println!("{}", terrane_scalar_support::scalar_text(&* r));
    r = &a;
    println!("{}", terrane_scalar_support::scalar_text(&* r));
    mutable_value = &mut c;
    *mutable_value = terrane_int_support::Int::from(6_i128);
    println!("{}", terrane_scalar_support::scalar_text(&c));
}
// Source: tests/integration/reference-return-reassigned-parameter/case.trn
// Namespace: reference-return-reassigned-parameter
fn pick_terrane_reference_return_reassigned_parameter<'a>(
    a: &terrane_int_support::Int,
    b: &'a terrane_int_support::Int,
) -> &'a terrane_int_support::Int {
    let r: &terrane_int_support::Int;
    r = a;
    let _ = &r;
    let r = b;
    return r;
}
fn pick_observed<'a>(
    a: &terrane_int_support::Int,
    b: &'a terrane_int_support::Int,
) -> &'a terrane_int_support::Int {
    let r: &terrane_int_support::Int;
    r = a;
    println!("{}", terrane_scalar_support::scalar_text(&* r));
    let r = b;
    return r;
}
fn test_scenario_terrane_reference_return_reassigned_parameter() {
    let a: terrane_int_support::Int;
    let b: terrane_int_support::Int;
    let r: &terrane_int_support::Int;
    let observed: &terrane_int_support::Int;
    a = terrane_int_support::Int::from(1_i128);
    b = terrane_int_support::Int::from(2_i128);
    r = pick_terrane_reference_return_reassigned_parameter(&a, &b);
    println!("{}", terrane_scalar_support::scalar_text(&* r));
    observed = pick_observed(&a, &b);
    println!("{}", terrane_scalar_support::scalar_text(&* observed));
}
// Source: tests/integration/return-catch-class-in-loop/case.trn
// Namespace: return-catch-class-in-loop
#[derive(Clone)]
pub struct TerraneNsReturnCatchClassInLoopErrIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F7000457272 {
    pub message: String,
}
impl TerraneNsReturnCatchClassInLoopErrIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F7000457272 {
    pub fn terrane_construct() -> Self {
        Self { message: String::from("x") }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
fn bad_terrane_return_catch_class_in_loop() -> Result<
    terrane_int_support::Int,
    TerraneError,
> {
    return Err({
        let value = TerraneNsReturnCatchClassInLoopErrIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F7000457272::terrane_construct();
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        TerraneError::raised_with_rendered_message(
            TerraneErrorKind::Custom(DescriptorId(1)),
            message,
            rendered,

                153 /* terrane-site: tests/integration/return-catch-class-in-loop/case.trn:11:5-11:24 */,
        )
    });
}
#[derive(Clone)]
pub struct TerraneNsReturnCatchClassInLoopKIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F70004B {
    pub n: terrane_int_support::Int,
}
impl TerraneNsReturnCatchClassInLoopKIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F70004B {
    pub fn terrane_construct() -> Self {
        Self {
            n: terrane_int_support::Int::from(4_i128),
        }
    }
}
fn eatk_terrane_return_catch_class_in_loop(
    x: TerraneNsReturnCatchClassInLoopKIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F70004B,
) -> Result<
    TerraneNsReturnCatchClassInLoopKIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F70004B,
    TerraneError,
> {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(bad_terrane_return_catch_class_in_loop(),
        154 /* terrane-site: tests/integration/return-catch-class-in-loop/case.trn:17:13-17:17 */) ?)
    );
    return Ok(x);
}
fn f_terrane_return_catch_class_in_loop(
    o: TerraneNsReturnCatchClassInLoopKIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F70004B,
) -> TerraneNsReturnCatchClassInLoopKIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F70004B {
    let mut i: terrane_int_support::Int;
    let __terrane_iterable_0 = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(1_i128),
            terrane_int_support::Int::from(2_i128)
        ],
    );
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        i = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        let __terrane_completion_0: TerraneCompletion<
            TerraneNsReturnCatchClassInLoopKIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F70004B,
        > = (|| {
            let __terrane_try_0: TerraneCompletion<
                TerraneNsReturnCatchClassInLoopKIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F70004B,
            > = (|| {
                return TerraneCompletion::Return(
                    __terrane_traced_completion!(
                        eatk_terrane_return_catch_class_in_loop(o.clone()),
                        155 /* terrane-site: tests/integration/return-catch-class-in-loop/case.trn:23:21-23:28 */
                    ),
                );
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
                        println!("{}", terrane_scalar_support::scalar_text(&i));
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
            TerraneCompletion::Break => break,
            TerraneCompletion::Continue => {
                __terrane_generated_defect("non-continuing try produced continue")
            }
        }
    }
    return o;
}
fn test_scenario_terrane_return_catch_class_in_loop() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&f_terrane_return_catch_class_in_loop(TerraneNsReturnCatchClassInLoopKIdentity2F72657475726E2D63617463682D636C6173732D696E2D6C6F6F70004B::terrane_construct())
        .n)
    );
}
// Source: tests/integration/return-catch-class-no-later-read/case.trn
// Namespace: return-catch-class-no-later-read
#[derive(Clone)]
pub struct TerraneNsReturnCatchClassNoLaterReadErrIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D7265616400457272 {
    pub message: String,
}
impl TerraneNsReturnCatchClassNoLaterReadErrIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D7265616400457272 {
    pub fn terrane_construct() -> Self {
        Self { message: String::from("x") }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
fn bad_terrane_return_catch_class_no_later_read() -> Result<
    terrane_int_support::Int,
    TerraneError,
> {
    return Err({
        let value = TerraneNsReturnCatchClassNoLaterReadErrIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D7265616400457272::terrane_construct();
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        TerraneError::raised_with_rendered_message(
            TerraneErrorKind::Custom(DescriptorId(2)),
            message,
            rendered,

                156 /* terrane-site: tests/integration/return-catch-class-no-later-read/case.trn:11:5-11:24 */,
        )
    });
}
#[derive(Clone)]
pub struct TerraneNsReturnCatchClassNoLaterReadKIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D72656164004B {
    pub n: terrane_int_support::Int,
}
impl TerraneNsReturnCatchClassNoLaterReadKIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D72656164004B {
    pub fn terrane_construct() -> Self {
        Self {
            n: terrane_int_support::Int::from(4_i128),
        }
    }
}
fn eatk_terrane_return_catch_class_no_later_read(
    x: TerraneNsReturnCatchClassNoLaterReadKIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D72656164004B,
) -> Result<
    TerraneNsReturnCatchClassNoLaterReadKIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D72656164004B,
    TerraneError,
> {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(bad_terrane_return_catch_class_no_later_read(),
        157 /* terrane-site: tests/integration/return-catch-class-no-later-read/case.trn:17:13-17:17 */) ?)
    );
    return Ok(x);
}
fn f_terrane_return_catch_class_no_later_read(
    o: TerraneNsReturnCatchClassNoLaterReadKIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D72656164004B,
    d: TerraneNsReturnCatchClassNoLaterReadKIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D72656164004B,
) -> TerraneNsReturnCatchClassNoLaterReadKIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D72656164004B {
    let __terrane_completion_0: TerraneCompletion<
        TerraneNsReturnCatchClassNoLaterReadKIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D72656164004B,
    > = (|| {
        let __terrane_try_0: TerraneCompletion<
            TerraneNsReturnCatchClassNoLaterReadKIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D72656164004B,
        > = (|| {
            return TerraneCompletion::Return(
                __terrane_traced_completion!(
                    eatk_terrane_return_catch_class_no_later_read(o),
                    158 /* terrane-site: tests/integration/return-catch-class-no-later-read/case.trn:22:17-22:24 */
                ),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    println!("{}", terrane_scalar_support::scalar_text(&0));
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
    return d;
}
fn test_scenario_terrane_return_catch_class_no_later_read() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&f_terrane_return_catch_class_no_later_read(TerraneNsReturnCatchClassNoLaterReadKIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D72656164004B::terrane_construct(),
        TerraneNsReturnCatchClassNoLaterReadKIdentity2F72657475726E2D63617463682D636C6173732D6E6F2D6C617465722D72656164004B::terrane_construct())
        .n)
    );
}
// Source: tests/integration/return-catch-class-read-in-catch/case.trn
// Namespace: return-catch-class-read-in-catch
#[derive(Clone)]
pub struct TerraneNsReturnCatchClassReadInCatchErrIdentity2F72657475726E2D63617463682D636C6173732D726561642D696E2D636174636800457272 {
    pub message: String,
}
impl TerraneNsReturnCatchClassReadInCatchErrIdentity2F72657475726E2D63617463682D636C6173732D726561642D696E2D636174636800457272 {
    pub fn terrane_construct() -> Self {
        Self { message: String::from("x") }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
fn bad_terrane_return_catch_class_read_in_catch() -> Result<
    terrane_int_support::Int,
    TerraneError,
> {
    return Err({
        let value = TerraneNsReturnCatchClassReadInCatchErrIdentity2F72657475726E2D63617463682D636C6173732D726561642D696E2D636174636800457272::terrane_construct();
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        TerraneError::raised_with_rendered_message(
            TerraneErrorKind::Custom(DescriptorId(3)),
            message,
            rendered,

                159 /* terrane-site: tests/integration/return-catch-class-read-in-catch/case.trn:11:5-11:24 */,
        )
    });
}
#[derive(Clone)]
pub struct TerraneNsReturnCatchClassReadInCatchKIdentity2F72657475726E2D63617463682D636C6173732D726561642D696E2D6361746368004B {
    pub n: terrane_int_support::Int,
}
impl TerraneNsReturnCatchClassReadInCatchKIdentity2F72657475726E2D63617463682D636C6173732D726561642D696E2D6361746368004B {
    pub fn terrane_construct() -> Self {
        Self {
            n: terrane_int_support::Int::from(4_i128),
        }
    }
}
fn eatk_terrane_return_catch_class_read_in_catch(
    x: TerraneNsReturnCatchClassReadInCatchKIdentity2F72657475726E2D63617463682D636C6173732D726561642D696E2D6361746368004B,
) -> Result<
    TerraneNsReturnCatchClassReadInCatchKIdentity2F72657475726E2D63617463682D636C6173732D726561642D696E2D6361746368004B,
    TerraneError,
> {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(bad_terrane_return_catch_class_read_in_catch(),
        160 /* terrane-site: tests/integration/return-catch-class-read-in-catch/case.trn:17:13-17:17 */) ?)
    );
    return Ok(x);
}
fn f_terrane_return_catch_class_read_in_catch(
    o: TerraneNsReturnCatchClassReadInCatchKIdentity2F72657475726E2D63617463682D636C6173732D726561642D696E2D6361746368004B,
) -> terrane_int_support::Int {
    let __terrane_completion_0: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_0: TerraneCompletion<terrane_int_support::Int> = (|| {
            return TerraneCompletion::Return(
                __terrane_traced_completion!(
                    eatk_terrane_return_catch_class_read_in_catch(o.clone()),
                    161 /* terrane-site: tests/integration/return-catch-class-read-in-catch/case.trn:22:17-22:24 */
                )
                    .n
                    .clone(),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    println!("{}", terrane_scalar_support::scalar_text(&o.n));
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
    return terrane_int_support::Int::from(0_i128);
}
fn test_scenario_terrane_return_catch_class_read_in_catch() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&f_terrane_return_catch_class_read_in_catch(TerraneNsReturnCatchClassReadInCatchKIdentity2F72657475726E2D63617463682D636C6173732D726561642D696E2D6361746368004B::terrane_construct()))
    );
}
// Source: tests/integration/return-catch-class-then-read/case.trn
// Namespace: return-catch-class-then-read
#[derive(Clone)]
pub struct TerraneNsReturnCatchClassThenReadErrIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D7265616400457272 {
    pub message: String,
}
impl TerraneNsReturnCatchClassThenReadErrIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D7265616400457272 {
    pub fn terrane_construct() -> Self {
        Self { message: String::from("x") }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
fn bad_terrane_return_catch_class_then_read() -> Result<
    terrane_int_support::Int,
    TerraneError,
> {
    return Err({
        let value = TerraneNsReturnCatchClassThenReadErrIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D7265616400457272::terrane_construct();
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        TerraneError::raised_with_rendered_message(
            TerraneErrorKind::Custom(DescriptorId(4)),
            message,
            rendered,

                162 /* terrane-site: tests/integration/return-catch-class-then-read/case.trn:11:5-11:24 */,
        )
    });
}
#[derive(Clone)]
pub struct TerraneNsReturnCatchClassThenReadKIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D72656164004B {
    pub n: terrane_int_support::Int,
}
impl TerraneNsReturnCatchClassThenReadKIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D72656164004B {
    pub fn terrane_construct() -> Self {
        Self {
            n: terrane_int_support::Int::from(4_i128),
        }
    }
}
fn eatk_terrane_return_catch_class_then_read(
    x: TerraneNsReturnCatchClassThenReadKIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D72656164004B,
) -> Result<
    TerraneNsReturnCatchClassThenReadKIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D72656164004B,
    TerraneError,
> {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(bad_terrane_return_catch_class_then_read(),
        163 /* terrane-site: tests/integration/return-catch-class-then-read/case.trn:17:13-17:17 */) ?)
    );
    return Ok(x);
}
fn f_terrane_return_catch_class_then_read(
    o: TerraneNsReturnCatchClassThenReadKIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D72656164004B,
) -> TerraneNsReturnCatchClassThenReadKIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D72656164004B {
    let __terrane_completion_0: TerraneCompletion<
        TerraneNsReturnCatchClassThenReadKIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D72656164004B,
    > = (|| {
        let __terrane_try_0: TerraneCompletion<
            TerraneNsReturnCatchClassThenReadKIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D72656164004B,
        > = (|| {
            return TerraneCompletion::Return(
                __terrane_traced_completion!(
                    eatk_terrane_return_catch_class_then_read(o.clone()),
                    164 /* terrane-site: tests/integration/return-catch-class-then-read/case.trn:22:17-22:24 */
                ),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    println!("{}", terrane_scalar_support::scalar_text(&0));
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
    return o;
}
fn test_scenario_terrane_return_catch_class_then_read() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&f_terrane_return_catch_class_then_read(TerraneNsReturnCatchClassThenReadKIdentity2F72657475726E2D63617463682D636C6173732D7468656E2D72656164004B::terrane_construct())
        .n)
    );
}
// Source: tests/integration/return-catch-list-then-read/case.trn
// Namespace: return-catch-list-then-read
#[derive(Clone)]
pub struct TerraneNsReturnCatchListThenReadErrIdentity2F72657475726E2D63617463682D6C6973742D7468656E2D7265616400457272 {
    pub message: String,
}
impl TerraneNsReturnCatchListThenReadErrIdentity2F72657475726E2D63617463682D6C6973742D7468656E2D7265616400457272 {
    pub fn terrane_construct() -> Self {
        Self { message: String::from("x") }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
fn bad_terrane_return_catch_list_then_read() -> Result<
    terrane_int_support::Int,
    TerraneError,
> {
    return Err({
        let value = TerraneNsReturnCatchListThenReadErrIdentity2F72657475726E2D63617463682D6C6973742D7468656E2D7265616400457272::terrane_construct();
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        TerraneError::raised_with_rendered_message(
            TerraneErrorKind::Custom(DescriptorId(5)),
            message,
            rendered,

                165 /* terrane-site: tests/integration/return-catch-list-then-read/case.trn:11:5-11:24 */,
        )
    });
}
fn eatl(
    x: terrane_collection_support::List<terrane_int_support::Int>,
) -> Result<terrane_collection_support::List<terrane_int_support::Int>, TerraneError> {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(bad_terrane_return_catch_list_then_read(),
        166 /* terrane-site: tests/integration/return-catch-list-then-read/case.trn:14:13-14:17 */) ?)
    );
    return Ok(x);
}
fn f_terrane_return_catch_list_then_read(
    o: terrane_collection_support::List<terrane_int_support::Int>,
) -> terrane_collection_support::List<terrane_int_support::Int> {
    let __terrane_completion_0: TerraneCompletion<
        terrane_collection_support::List<terrane_int_support::Int>,
    > = (|| {
        let __terrane_try_0: TerraneCompletion<
            terrane_collection_support::List<terrane_int_support::Int>,
        > = (|| {
            return TerraneCompletion::Return(
                __terrane_traced_completion!(
                    eatl(o.clone()), 167 /* terrane-site: tests/integration/return-catch-list-then-read/case.trn:19:17-19:24 */
                ),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    println!("{}", terrane_scalar_support::scalar_text(&0));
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
    return o;
}
fn test_scenario_terrane_return_catch_list_then_read() {
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_value_0 =
        &f_terrane_return_catch_list_then_read(terrane_collection_support::List:: <
        terrane_int_support::Int > ::new(vec![terrane_int_support::Int::from(1_i128),
        terrane_int_support::Int::from(2_i128)]));
        terrane_int_support::Int::from(__terrane_receiver_value_0.length()) })
    );
}
// Source: tests/integration/return-catch-string-then-read/case.trn
// Namespace: return-catch-string-then-read
#[derive(Clone)]
pub struct TerraneNsReturnCatchStringThenReadErrIdentity2F72657475726E2D63617463682D737472696E672D7468656E2D7265616400457272 {
    pub message: String,
}
impl TerraneNsReturnCatchStringThenReadErrIdentity2F72657475726E2D63617463682D737472696E672D7468656E2D7265616400457272 {
    pub fn terrane_construct() -> Self {
        Self { message: String::from("x") }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
fn bad_terrane_return_catch_string_then_read() -> Result<
    terrane_int_support::Int,
    TerraneError,
> {
    return Err({
        let value = TerraneNsReturnCatchStringThenReadErrIdentity2F72657475726E2D63617463682D737472696E672D7468656E2D7265616400457272::terrane_construct();
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        TerraneError::raised_with_rendered_message(
            TerraneErrorKind::Custom(DescriptorId(6)),
            message,
            rendered,

                168 /* terrane-site: tests/integration/return-catch-string-then-read/case.trn:11:5-11:24 */,
        )
    });
}
fn eats(x: String) -> Result<String, TerraneError> {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(bad_terrane_return_catch_string_then_read(),
        169 /* terrane-site: tests/integration/return-catch-string-then-read/case.trn:14:13-14:17 */) ?)
    );
    return Ok(x);
}
fn f_terrane_return_catch_string_then_read(o: String) -> String {
    let __terrane_completion_0: TerraneCompletion<String> = (|| {
        let __terrane_try_0: TerraneCompletion<String> = (|| {
            return TerraneCompletion::Return(
                __terrane_traced_completion!(
                    eats(o.clone()), 170 /* terrane-site: tests/integration/return-catch-string-then-read/case.trn:19:17-19:24 */
                ),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    println!("{}", terrane_scalar_support::scalar_text(&0));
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
    return o;
}
fn test_scenario_terrane_return_catch_string_then_read() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&f_terrane_return_catch_string_then_read(String::from("a")))
    );
}
// Source: tests/integration/return-finally-class-read/case.trn
// Namespace: return-finally-class-read
#[derive(Clone)]
pub struct TerraneNsReturnFinallyClassReadErrIdentity2F72657475726E2D66696E616C6C792D636C6173732D7265616400457272 {
    pub message: String,
}
impl TerraneNsReturnFinallyClassReadErrIdentity2F72657475726E2D66696E616C6C792D636C6173732D7265616400457272 {
    pub fn terrane_construct() -> Self {
        Self { message: String::from("x") }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
fn bad_terrane_return_finally_class_read() -> Result<
    terrane_int_support::Int,
    TerraneError,
> {
    return Err({
        let value = TerraneNsReturnFinallyClassReadErrIdentity2F72657475726E2D66696E616C6C792D636C6173732D7265616400457272::terrane_construct();
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        TerraneError::raised_with_rendered_message(
            TerraneErrorKind::Custom(DescriptorId(7)),
            message,
            rendered,

                171 /* terrane-site: tests/integration/return-finally-class-read/case.trn:11:5-11:24 */,
        )
    });
}
#[derive(Clone)]
pub struct TerraneNsReturnFinallyClassReadKIdentity2F72657475726E2D66696E616C6C792D636C6173732D72656164004B {
    pub n: terrane_int_support::Int,
}
impl TerraneNsReturnFinallyClassReadKIdentity2F72657475726E2D66696E616C6C792D636C6173732D72656164004B {
    pub fn terrane_construct() -> Self {
        Self {
            n: terrane_int_support::Int::from(4_i128),
        }
    }
}
fn eatk_terrane_return_finally_class_read(
    x: TerraneNsReturnFinallyClassReadKIdentity2F72657475726E2D66696E616C6C792D636C6173732D72656164004B,
) -> Result<
    TerraneNsReturnFinallyClassReadKIdentity2F72657475726E2D66696E616C6C792D636C6173732D72656164004B,
    TerraneError,
> {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(bad_terrane_return_finally_class_read(),
        172 /* terrane-site: tests/integration/return-finally-class-read/case.trn:17:13-17:17 */) ?)
    );
    return Ok(x);
}
fn f_terrane_return_finally_class_read(
    o: TerraneNsReturnFinallyClassReadKIdentity2F72657475726E2D66696E616C6C792D636C6173732D72656164004B,
) -> Result<
    TerraneNsReturnFinallyClassReadKIdentity2F72657475726E2D66696E616C6C792D636C6173732D72656164004B,
    TerraneError,
> {
    let mut __terrane_completion_0: TerraneCompletion<
        TerraneNsReturnFinallyClassReadKIdentity2F72657475726E2D66696E616C6C792D636C6173732D72656164004B,
    > = (|| {
        let __terrane_try_0: TerraneCompletion<
            TerraneNsReturnFinallyClassReadKIdentity2F72657475726E2D66696E616C6C792D636C6173732D72656164004B,
        > = (|| {
            return TerraneCompletion::Return(
                __terrane_traced_completion!(
                    eatk_terrane_return_finally_class_read(o.clone()),
                    173 /* terrane-site: tests/integration/return-finally-class-read/case.trn:22:17-22:24 */
                ),
            );
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<
        TerraneNsReturnFinallyClassReadKIdentity2F72657475726E2D66696E616C6C792D636C6173732D72656164004B,
    > = (|| {
        println!("{}", terrane_scalar_support::scalar_text(&o.n));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn test_scenario_terrane_return_finally_class_read() {
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(f_terrane_return_finally_class_read(TerraneNsReturnFinallyClassReadKIdentity2F72657475726E2D66696E616C6C792D636C6173732D72656164004B::terrane_construct()),
                174 /* terrane-site: tests/integration/return-finally-class-read/case.trn:28:17-28:33 */) .n)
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
                if !__terrane_handled_1 {
                    __terrane_handled_1 = true;
                    println!("{}", terrane_scalar_support::scalar_text(&0));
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
// Source: tests/integration/return-plain-return-in-try-class/case.trn
// Namespace: return-plain-return-in-try-class
#[derive(Clone)]
pub struct TerraneNsReturnPlainReturnInTryClassErrIdentity2F72657475726E2D706C61696E2D72657475726E2D696E2D7472792D636C61737300457272 {
    pub message: String,
}
impl TerraneNsReturnPlainReturnInTryClassErrIdentity2F72657475726E2D706C61696E2D72657475726E2D696E2D7472792D636C61737300457272 {
    pub fn terrane_construct() -> Self {
        Self { message: String::from("x") }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
fn bad_terrane_return_plain_return_in_try_class() -> Result<
    terrane_int_support::Int,
    TerraneError,
> {
    return Err({
        let value = TerraneNsReturnPlainReturnInTryClassErrIdentity2F72657475726E2D706C61696E2D72657475726E2D696E2D7472792D636C61737300457272::terrane_construct();
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        TerraneError::raised_with_rendered_message(
            TerraneErrorKind::Custom(DescriptorId(8)),
            message,
            rendered,

                175 /* terrane-site: tests/integration/return-plain-return-in-try-class/case.trn:11:5-11:24 */,
        )
    });
}
#[derive(Clone)]
pub struct TerraneNsReturnPlainReturnInTryClassKIdentity2F72657475726E2D706C61696E2D72657475726E2D696E2D7472792D636C617373004B {
    pub n: terrane_int_support::Int,
}
impl TerraneNsReturnPlainReturnInTryClassKIdentity2F72657475726E2D706C61696E2D72657475726E2D696E2D7472792D636C617373004B {
    pub fn terrane_construct() -> Self {
        Self {
            n: terrane_int_support::Int::from(4_i128),
        }
    }
}
fn f_terrane_return_plain_return_in_try_class(
    o: TerraneNsReturnPlainReturnInTryClassKIdentity2F72657475726E2D706C61696E2D72657475726E2D696E2D7472792D636C617373004B,
    b: bool,
) -> TerraneNsReturnPlainReturnInTryClassKIdentity2F72657475726E2D706C61696E2D72657475726E2D696E2D7472792D636C617373004B {
    let __terrane_completion_0: TerraneCompletion<
        TerraneNsReturnPlainReturnInTryClassKIdentity2F72657475726E2D706C61696E2D72657475726E2D696E2D7472792D636C617373004B,
    > = (|| {
        let __terrane_try_0: TerraneCompletion<
            TerraneNsReturnPlainReturnInTryClassKIdentity2F72657475726E2D706C61696E2D72657475726E2D696E2D7472792D636C617373004B,
        > = (|| {
            if b {
                println!(
                    "{}",
                    terrane_scalar_support::scalar_text(&__terrane_traced_completion!(bad_terrane_return_plain_return_in_try_class(),
                    176 /* terrane-site: tests/integration/return-plain-return-in-try-class/case.trn:19:21-19:25 */))
                );
            }
            return TerraneCompletion::Return(o.clone());
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    println!("{}", terrane_scalar_support::scalar_text(&0));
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
    return o;
}
fn test_scenario_terrane_return_plain_return_in_try_class() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&f_terrane_return_plain_return_in_try_class(TerraneNsReturnPlainReturnInTryClassKIdentity2F72657475726E2D706C61696E2D72657475726E2D696E2D7472792D636C617373004B::terrane_construct(),
        true).n)
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&f_terrane_return_plain_return_in_try_class(TerraneNsReturnPlainReturnInTryClassKIdentity2F72657475726E2D706C61696E2D72657475726E2D696E2D7472792D636C617373004B::terrane_construct(),
        false).n)
    );
}
// Source: tests/integration/return-tail-block-strings/case.trn
// Namespace: return-tail-block-strings
fn render(value: terrane_int_support::Int) -> Result<String, TerraneError> {
    if value < terrane_int_support::Int::from(0_i128) {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,

                    177 /* terrane-site: tests/integration/return-tail-block-strings/case.trn:6:5-6:25 */,
            ),
        );
    }
    return Ok(String::from("ok"));
}
fn render_lines() -> String {
    return String::from("first line\nsecond line");
}
fn test_scenario_terrane_return_tail_block_strings() -> Result<(), TerraneError> {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(render(terrane_int_support::Int::from(1_i128)),
        178 /* terrane-site: tests/integration/return-tail-block-strings/case.trn:15:11-15:20 */) ?)
    );
    println!("{}", terrane_scalar_support::scalar_text(&render_lines()));
    Ok(())
}
// Source: tests/integration/returned-callable-local-loop/case.trn
// Namespace: returned-callable-local-loop
fn count(
    values: terrane_collection_support::List<terrane_int_support::Int>,
) -> terrane_int_support::Int {
    return terrane_int_support::Int::from(values.length());
}
fn make_terrane_returned_callable_local_loop() -> std::sync::Arc<
    dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
> {
    return {
        std::sync::Arc::new(move |
            result: terrane_int_support::Int,
        | -> terrane_int_support::Int {
            let values: terrane_collection_support::List<terrane_int_support::Int>;
            let mut i: terrane_int_support::Int;
            values = terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(
                vec![
                    terrane_int_support::Int::from(1_i128),
                    terrane_int_support::Int::from(2_i128)
                ],
            );
            let __terrane_iterable_0 = terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(
                vec![
                    terrane_int_support::Int::from(1_i128),
                    terrane_int_support::Int::from(2_i128)
                ],
            );
            let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
                __terrane_iterable_0.as_slice(),
            );
            loop {
                i = match __terrane_iterator_0.next() {
                    terrane_collection_support::IterationStep::Item(item) => item,
                    terrane_collection_support::IterationStep::End => break,
                };
                let _ = &i;
                println!(
                    "{}", terrane_scalar_support::scalar_text(&count(values.clone()))
                );
            }
            return result.clone();
        })
    };
}
fn test_scenario_terrane_returned_callable_local_loop() {
    let f: std::sync::Arc<
        dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
    >;
    f = make_terrane_returned_callable_local_loop();
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&f(terrane_int_support::Int::from(7_i128)))
    );
}
// Source: tests/integration/static-call-throw-inference/case.trn
// Namespace: static-call-throw-inference
fn make_terrane_static_call_throw_inference(
    value: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    let d: Duration;
    d = __terrane_traced_err(
        Duration::terrane_static_seconds(value.clone()),

            179 /* terrane-site: tests/integration/static-call-throw-inference/case.trn:5:9-5:33 */,
    )?;
    return Ok(d.total_nanoseconds.clone());
}
#[derive(Clone)]
pub struct Maker {}
impl Maker {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn terrane_static_build(
        value: terrane_int_support::Int,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        let d: Duration;
        d = __terrane_traced_err(
            Duration::terrane_static_seconds(value.clone()),

                180 /* terrane-site: tests/integration/static-call-throw-inference/case.trn:10:13-10:37 */,
        )?;
        return Ok(d.total_nanoseconds.clone());
    }
    pub fn terrane_static_accept(
        value: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        return value.clone();
    }
}
fn argument() -> Result<terrane_int_support::Int, TerraneError> {
    return Ok(
        __terrane_traced_err(
            make_terrane_static_call_throw_inference(
                terrane_int_support::Int::from(-1_i128),
            ),

                181 /* terrane-site: tests/integration/static-call-throw-inference/case.trn:17:12-17:20 */,
        )?,
    );
}
fn forward_argument() -> Result<terrane_int_support::Int, TerraneError> {
    return Ok(
        Maker::terrane_static_accept(
            __terrane_traced_err(
                argument(),

                    182 /* terrane-site: tests/integration/static-call-throw-inference/case.trn:20:28-20:37 */,
            )?,
        ),
    );
}
fn test_scenario_terrane_static_call_throw_inference() -> Result<(), TerraneError> {
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(make_terrane_static_call_throw_inference(terrane_int_support::Int::from(-
                1_i128)), 183 /* terrane-site: tests/integration/static-call-throw-inference/case.trn:24:17-24:25 */))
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
                    && __terrane_error_0.kind
                        == TerraneErrorKind::Custom(DescriptorId(9))
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("caught-free"));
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
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(Maker::terrane_static_build(terrane_int_support::Int::from(-
                1_i128)), 184 /* terrane-site: tests/integration/static-call-throw-inference/case.trn:28:17-28:33 */))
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
                    && __terrane_error_1.kind
                        == TerraneErrorKind::Custom(DescriptorId(9))
                {
                    __terrane_handled_1 = true;
                    println!("{}", String::from("caught-static"));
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
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_2: TerraneCompletion<()> = (|| {
        let __terrane_try_2: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(forward_argument(),
                185 /* terrane-site: tests/integration/static-call-throw-inference/case.trn:32:17-32:34 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2
                    && __terrane_error_2.kind
                        == TerraneErrorKind::Custom(DescriptorId(9))
                {
                    __terrane_handled_2 = true;
                    println!("{}", String::from("caught-argument"));
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_2 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(Maker::terrane_static_build(terrane_int_support::Int::from(2_i128)),
        186 /* terrane-site: tests/integration/static-call-throw-inference/case.trn:35:13-35:28 */) ?)
    );
    Ok(())
}
// Source: tests/integration/switch-boundaries/case.trn
// Namespace: switch-boundaries
#[derive(Clone)]
pub struct TerraneNsSwitchBoundariesMarkerIdentity2F7377697463682D626F756E646172696573006D61726B6572 {
    __terrane_constructed: bool,
    __terrane_lifetime: std::sync::Arc<()>,
    pub name: String,
}
impl TerraneNsSwitchBoundariesMarkerIdentity2F7377697463682D626F756E646172696573006D61726B6572 {
    pub fn terrane_construct(name: String) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_constructed: false,
            name: String::new(),
            __terrane_lifetime: std::sync::Arc::new(()),
        };
        __terrane_constructed_value.construct(name);
        __terrane_constructed_value.__terrane_constructed = true;
        __terrane_constructed_value
    }
    pub fn terrane_separate(&self) -> Self {
        let mut value = self.clone();
        value.__terrane_lifetime = std::sync::Arc::new(());
        value
    }
    pub fn construct(&mut self, name: String) {
        {
            let __terrane_value: String = name;
            self.name = __terrane_value;
        }
    }
    pub fn to_string(&self) -> String {
        return self.name.clone();
    }
    pub fn destruct(&mut self) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let mut __terrane_text =
            String::with_capacity(5); __terrane_text.push_str("drop:");
            terrane_scalar_support::ScalarDisplay::write_scalar(&self.name, &mut
            __terrane_text); __terrane_text })
        );
    }
}
impl Drop
for TerraneNsSwitchBoundariesMarkerIdentity2F7377697463682D626F756E646172696573006D61726B6572 {
    fn drop(&mut self) {
        if !self.__terrane_constructed {
            return;
        }
        if std::sync::Arc::strong_count(&self.__terrane_lifetime) != 1 {
            return;
        }
        self.destruct();
    }
}
#[derive(Clone)]
pub struct RequiredValue {
    pub text: String,
}
impl RequiredValue {
    pub fn terrane_construct(text: String) -> Self {
        let mut __terrane_constructed_value = Self { text: String::new() };
        __terrane_constructed_value.construct(text);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, text: String) {
        {
            let __terrane_value: String = text;
            self.text = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct Configured {
    pub slot: Option<RequiredValue>,
}
impl Configured {
    pub fn terrane_construct(value: String) -> Self {
        let mut __terrane_constructed_value = Self { slot: None };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: String) {
        let __terrane_switch_value_429 = &value;
        if __terrane_switch_value_429.as_str() == "a" {
            {
                let __terrane_value: RequiredValue = RequiredValue::terrane_construct(
                    String::from("first"),
                );
                self.slot = Some(__terrane_value);
            }
        } else {
            {
                let __terrane_value: RequiredValue = RequiredValue::terrane_construct(
                    String::from("other"),
                );
                self.slot = Some(__terrane_value);
            }
        }
    }
}
fn consume(
    item: TerraneNsSwitchBoundariesMarkerIdentity2F7377697463682D626F756E646172696573006D61726B6572,
) -> bool {
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let mut __terrane_text =
        String::with_capacity(9); __terrane_text.push_str("consumed:"); __terrane_text
        .push_str(&item.to_string()); __terrane_text })
    );
    return false;
}
fn absent() -> Option<String> {
    println!("{}", String::from("none-expression"));
    return None;
}
fn resource_case(ready: bool) {
    let item: TerraneNsSwitchBoundariesMarkerIdentity2F7377697463682D626F756E646172696573006D61726B6572;
    item = TerraneNsSwitchBoundariesMarkerIdentity2F7377697463682D626F756E646172696573006D61726B6572::terrane_construct(
        String::from("retained"),
    );
    if ready {
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let mut __terrane_text =
            String::with_capacity(9); __terrane_text.push_str("resource:");
            __terrane_text.push_str(&item.to_string()); __terrane_text })
        );
        println!("{}", item.to_string());
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let mut __terrane_text =
            String::with_capacity(0); __terrane_text.push_str(""); __terrane_text
            .push_str(&item.to_string()); __terrane_text })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_separator = &"|";
            let mut __terrane_text = String::with_capacity(1); __terrane_text
            .push_str(&item.to_string()); __terrane_text.push_str(__terrane_separator);
            __terrane_text.push_str(&item.to_string()); __terrane_text })
        );
    } else if consume(item) {
        println!("{}", String::from("wrong"));
    }
}
fn test_scenario_terrane_switch_boundaries() {
    let selector: u8;
    let other: u16;
    let first: Configured;
    let second: Configured;
    selector = 255;
    other = 511;
    let __terrane_switch_value_1149 = &selector;
    if &(*__terrane_switch_value_1149 as u16) == &other {
        println!("{}", String::from("wrong-truncated"));
    } else if __terrane_switch_value_1149 == &255 {
        println!("{}", String::from("wide-comparison"));
    }
    let __terrane_switch_value_1279 = &absent();
    if {
        let _ = ();
        __terrane_switch_value_1279.is_none()
    } {
        println!("{}", String::from("optional-none"));
    }
    let __terrane_switch_value_1353 = &();
    if absent().is_none() {
        println!("{}", String::from("none-both"));
    }
    first = Configured::terrane_construct(String::from("a"));
    second = Configured::terrane_construct(String::from("b"));
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&first.slot.as_ref()
        .expect("required field initialized").text), String::from("|"),
        terrane_scalar_support::scalar_text(&second.slot.as_ref()
        .expect("required field initialized").text)
    );
    resource_case(true);
}
// Source: <compiler-generated test registry>
// Namespace: core/testing/runner
fn __terrane_test_hex(value: &str) -> String {
    use std::fmt::Write as _;
    let mut encoded = String::with_capacity(value.len() * 2);
    for byte in value.as_bytes() {
        write!(encoded, "{byte:02x}").expect("writing to a string cannot fail");
    }
    encoded
}
fn __terrane_test_record(outcome: &str, error: &TerraneError) {
    let Ok(path) = std::env::var("TERRANE_TEST_RESULT") else {
        return;
    };
    let details = error.structured_details();
    let frames = error.source_frames();
    let mut record = format!(
        "1\n{}\n{}\n{}\n{}\n{}\n", outcome, __terrane_test_hex(&error.descriptor_name()),
        __terrane_test_hex(error.message()), details.len(), frames.len(),
    );
    for detail in details {
        record.push_str(&__terrane_test_hex(detail));
        record.push('\n');
    }
    for frame in frames {
        record.push_str(&__terrane_test_hex(&frame));
        record.push('\n');
    }
    let _ = std::fs::write(path, record);
}
fn main() {
    let selected = std::env::args().nth(1).unwrap_or_default();
    match selected.as_str() {
        "0" => {
            test_scenario_terrane_adaptive_integer_interrupted_reset();
        }
        "1" => {
            test_scenario_terrane_aggregate_loan_try_builtin_interruption();
        }
        "2" => {
            test_scenario_terrane_aggregate_loan_try_conversion_order();
        }
        "3" => {
            __terrane_run(async move {
                test_scenario_terrane_async_finalizer_ownership_routes().await;
            });
        }
        "4" => {
            test_scenario_terrane_catch_binding_function_scope();
        }
        "5" => {
            test_scenario_terrane_catch_finally_lexical_scopes();
        }
        "6" => {
            __terrane_run(async move {
                if let Err(error) = test_scenario_terrane_effect_await_joined_and_operands()
                    .await
                {
                    let skipped = error.descriptor_name() == "/core/testing::test-skip";
                    __terrane_test_record(
                        if skipped { "skipped" } else { "failed" },
                        &error,
                    );
                    std::process::exit(if skipped { 102 } else { 101 });
                }
            });
        }
        "7" => {
            if let Err(error) = test_scenario_terrane_effect_callee_grouped_and_rebound() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "8" => {
            test_scenario_terrane_effect_grouped_print();
        }
        "9" => {
            if let Err(error) = test_scenario_terrane_effect_owner_conversion() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "10" => {
            if let Err(error) = test_scenario_terrane_effect_rethrow_broad_and_lookup() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "11" => {
            if let Err(error) = test_scenario_terrane_effect_rethrow_fixed() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "12" => {
            test_scenario_terrane_effect_throw_payload_handled();
        }
        "13" => {
            test_scenario_terrane_finalizer_ownership_routes();
        }
        "14" => {
            test_scenario_terrane_finalizer_reaching_versions();
        }
        "15" => {
            test_scenario_terrane_finally_control_flow();
        }
        "16" => {
            test_scenario_terrane_finally_error_replacement();
        }
        "17" => {
            test_scenario_terrane_finally_throwable_replacement();
        }
        "18" => {
            test_scenario_terrane_fizz_buzz();
        }
        "19" => {
            test_scenario_terrane_for_loops();
        }
        "20" => {
            test_scenario_terrane_function_scope_assignment_destination();
        }
        "21" => {
            test_scenario_terrane_function_scope_boundaries();
        }
        "22" => {
            test_scenario_terrane_function_scope_catch_value();
        }
        "23" => {
            test_scenario_terrane_function_scope_control_equivalence();
        }
        "24" => {
            test_scenario_terrane_function_scope_partial_inferred();
        }
        "25" => {
            test_scenario_terrane_function_scope_partial_typed();
        }
        "26" => {
            test_scenario_terrane_function_scope_release();
        }
        "27" => {
            test_scenario_terrane_function_scope_zero_loop();
        }
        "28" => {
            test_scenario_terrane_grouped_precedence();
        }
        "29" => {
            test_scenario_terrane_grouped_prefix_statements();
        }
        "30" => {
            test_scenario_terrane_identity_evaluation();
        }
        "31" => {
            test_scenario_terrane_layout_calls();
        }
        "32" => {
            test_scenario_terrane_lexical_replacement();
        }
        "33" => {
            __terrane_run(async move {
                test_scenario_terrane_list_callable_invocation_effects().await;
            });
        }
        "34" => {
            test_scenario_terrane_local_function_lexical_boundaries();
        }
        "35" => {
            test_scenario_terrane_local_function_results();
        }
        "36" => {
            test_scenario_terrane_local_function_self_static_member();
        }
        "37" => {
            test_scenario_terrane_loop_binder_owner_rebind();
        }
        "38" => {
            test_scenario_terrane_conformance_loop_body_backedge_arithmetic();
        }
        "39" => {
            test_scenario_terrane_conformance_loop_body_backedge_for();
        }
        "40" => {
            test_scenario_terrane_conformance_loop_body_backedge_inferred_rhs();
        }
        "41" => {
            test_scenario_terrane_conformance_loop_body_backedge_while();
        }
        "42" => {
            test_scenario_terrane_loop_shadowing_scope();
        }
        "43" => {
            test_scenario_terrane_mutable_loop_loan_boundaries();
        }
        "44" => {
            test_scenario_terrane_name_aliasing();
        }
        "45" => {
            test_scenario_terrane_nested_collection_for_binding();
        }
        "46" => {
            test_scenario_terrane_nested_inline_finalizers();
        }
        "47" => {
            test_scenario_terrane_partial_field_finalizer_restoration();
        }
        "48" => {
            test_scenario_terrane_reference_reassign_reaching_assignments();
        }
        "49" => {
            test_scenario_terrane_reference_return_reassigned_parameter();
        }
        "50" => {
            test_scenario_terrane_return_catch_class_in_loop();
        }
        "51" => {
            test_scenario_terrane_return_catch_class_no_later_read();
        }
        "52" => {
            test_scenario_terrane_return_catch_class_read_in_catch();
        }
        "53" => {
            test_scenario_terrane_return_catch_class_then_read();
        }
        "54" => {
            test_scenario_terrane_return_catch_list_then_read();
        }
        "55" => {
            test_scenario_terrane_return_catch_string_then_read();
        }
        "56" => {
            test_scenario_terrane_return_finally_class_read();
        }
        "57" => {
            test_scenario_terrane_return_plain_return_in_try_class();
        }
        "58" => {
            if let Err(error) = test_scenario_terrane_return_tail_block_strings() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "59" => {
            test_scenario_terrane_returned_callable_local_loop();
        }
        "60" => {
            if let Err(error) = test_scenario_terrane_static_call_throw_inference() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "61" => {
            test_scenario_terrane_switch_boundaries();
        }
        _ => {
            eprintln!("unknown Terrane test case");
            std::process::exit(103);
        }
    }
}
