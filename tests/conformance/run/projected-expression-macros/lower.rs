// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn contextual() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let __terrane_macro_result: i64 = core::convert::Into::into(
                                    witness::sum!(20_i64, 22_i64),
                                );
                                __terrane_macro_result
                            })
                        }),
                    )
                    .unwrap_or_else(|payload| Err(
                        crate::__terrane_dependency_panic(
                            payload,
                            "terrane-expression-macro-witness",
                            "witness::sum",
                        ),
                    )),
                0 /* terrane-site: src/main.trn:10:12-10:23 */,
            ),
        ),
    );
}
fn disable_record(record: &mut Packet) -> terrane_int_support::Int {
    return terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let __terrane_macro_result: i64 = core::convert::Into::into(
                                    witness::disable!(&mut * record),
                                );
                                __terrane_macro_result
                            })
                        }),
                    )
                    .unwrap_or_else(|payload| Err(
                        crate::__terrane_dependency_panic(
                            payload,
                            "terrane-expression-macro-witness",
                            "witness::disable",
                        ),
                    )),
                1 /* terrane-site: src/main.trn:13:12-13:27 */,
            ),
        ),
    );
}
fn checked_operand(fail: bool) -> Result<terrane_int_support::Int, TerraneError> {
    println!("{}", String::from("evaluating operand"));
    if fail {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,
                2 /* terrane-site: src/main.trn:18:9-18:29 */,
            ),
        );
    }
    return Ok(terrane_int_support::Int::from(3_i128));
}
fn select_operand(
    evaluate: bool,
    fail: bool,
) -> Result<terrane_int_support::Int, TerraneError> {
    let mut __terrane_completion_0: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_0: TerraneCompletion<terrane_int_support::Int> = (|| {
            return TerraneCompletion::Return(
                terrane_int_support::Int::from(
                    i128::from(
                        __terrane_raised_completion!(
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                            Result < _, crate ::TerraneMacroError > { Ok({ let
                            __terrane_macro_result : i64 =
                            core::convert::Into::into(witness::selected!(evaluate,
                            witness::twice!(terrane_int_support::coerce::< i64 >
                            (&__terrane_traced_err(checked_operand(fail),
                            3 /* terrane-site: src/main.trn:23:45-23:66 */) ?)
                            .map_err(| error | crate ::TerraneForeignError(crate
                            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?),
                            17_i64)); __terrane_macro_result }) })).unwrap_or_else(|
                            payload | Err(crate ::__terrane_dependency_panic(payload,
                            "terrane-expression-macro-witness", "witness::selected")
                            .into())), 4 /* terrane-site: src/main.trn:23:16-23:72 */
                        ),
                    ),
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
        println!("{}", String::from("operand finally"));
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
fn main() {
    let empty: terrane_int_support::Int;
    let total: terrane_int_support::Int;
    let nested: terrane_int_support::Int;
    let mut record: Packet;
    let observed: terrane_int_support::Int;
    let text: String;
    let sequence: terrane_collection_support::List<terrane_int_support::Int>;
    let mut value: terrane_int_support::Int;
    let repeated: terrane_int_support::Int;
    let chosen: terrane_int_support::Int;
    let combined: terrane_int_support::Int;
    let empty_values: terrane_collection_support::List<terrane_int_support::Int>;
    let mut checked: Option<terrane_int_support::Int> = None;
    let mut failure: Option<TerraneError> = None;
    let mut panic_message: Option<String> = None;
    empty = terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let __terrane_macro_result: i64 = core::convert::Into::into(
                                    witness::sum!(),
                                );
                                __terrane_macro_result
                            })
                        }),
                    )
                    .unwrap_or_else(|payload| Err(
                        crate::__terrane_dependency_panic(
                            payload,
                            "terrane-expression-macro-witness",
                            "witness::sum",
                        ),
                    )),
                5 /* terrane-site: src/main.trn:28:17-28:21 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&empty));
    total = terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let __terrane_macro_result: i64 = core::convert::Into::into(
                                    witness::sum!(1_i64, 2_i64, 3_i64),
                                );
                                __terrane_macro_result
                            })
                        }),
                    )
                    .unwrap_or_else(|payload| Err(
                        crate::__terrane_dependency_panic(
                            payload,
                            "terrane-expression-macro-witness",
                            "witness::sum",
                        ),
                    )),
                6 /* terrane-site: src/main.trn:30:17-30:29 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&total));
    nested = terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let __terrane_macro_result: i64 = core::convert::Into::into(
                                    witness::sum!(witness::sum!(2_i64, 3_i64), 4_i64),
                                );
                                __terrane_macro_result
                            })
                        }),
                    )
                    .unwrap_or_else(|payload| Err(
                        crate::__terrane_dependency_panic(
                            payload,
                            "terrane-expression-macro-witness",
                            "witness::sum",
                        ),
                    )),
                7 /* terrane-site: src/main.trn:32:18-32:37 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&nested));
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(sum(),
        8 /* terrane-site: src/main.trn:34:13-34:26 */))
    );
    record = __terrane_raised(
        std::panic::catch_unwind(
                std::panic::AssertUnwindSafe(|| -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: witness::Packet = core::convert::Into::into(
                            witness::packet!(7_i64, true),
                        );
                        __terrane_macro_result
                    })
                }),
            )
            .unwrap_or_else(|payload| Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-expression-macro-witness",
                    "witness::packet",
                ),
            )),
        9 /* terrane-site: src/main.trn:35:21-35:36 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&record.value));
    println!("{}", terrane_scalar_support::scalar_text(&record.enabled));
    observed = disable_record(&mut record);
    println!("{}", terrane_scalar_support::scalar_text(&observed));
    println!("{}", terrane_scalar_support::scalar_text(&record.enabled));
    text = __terrane_raised(
        std::panic::catch_unwind(
                std::panic::AssertUnwindSafe(|| -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: String = core::convert::Into::into(
                            witness::message!("{}:{}", 7_i64, true),
                        );
                        __terrane_macro_result
                    })
                }),
            )
            .unwrap_or_else(|payload| Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-expression-macro-witness",
                    "witness::message",
                ),
            )),
        10 /* terrane-site: src/main.trn:41:19-41:51 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&text));
    sequence = terrane_collection_support::List::new(
        __terrane_raised(
                std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let __terrane_macro_result: std::vec::Vec<i64> = core::convert::Into::into(
                                    witness::values!(3_i64, 5_i64, 8_i64),
                                );
                                __terrane_macro_result
                            })
                        }),
                    )
                    .unwrap_or_else(|payload| Err(
                        crate::__terrane_dependency_panic(
                            payload,
                            "terrane-expression-macro-witness",
                            "witness::values",
                        ),
                    )),
                11 /* terrane-site: src/main.trn:43:28-43:43 */,
            )
            .into_iter()
            .map(|item| terrane_int_support::Int::from(i128::from(item)))
            .collect(),
    );
    let __terrane_iterable_0 = sequence;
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
    repeated = terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let __terrane_macro_result: i64 = core::convert::Into::into(
                                    witness::twice!(
                                        terrane_int_support::coerce::< i64 >
                                        (&__terrane_raised(next(), 12 /* terrane-site: src/main.trn:46:28-46:33 */)).map_err(| error | crate
                                        ::TerraneForeignError(crate ::TerraneRaised::raised(error,
                                        crate ::TERRANE_NO_SITE))) ?
                                    ),
                                );
                                __terrane_macro_result
                            })
                        }),
                    )
                    .unwrap_or_else(|payload| Err(
                        crate::__terrane_dependency_panic(
                            payload,
                            "terrane-expression-macro-witness",
                            "witness::twice",
                        ),
                    )),
                13 /* terrane-site: src/main.trn:46:20-46:34 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&repeated));
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(evaluations(),
        14 /* terrane-site: src/main.trn:48:13-48:25 */))
    );
    chosen = terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let __terrane_macro_result: i64 = core::convert::Into::into(
                                    witness::selected!(
                                        false, terrane_int_support::coerce::< i64 >
                                        (&__terrane_raised(next(), 15 /* terrane-site: src/main.trn:49:36-49:41 */)).map_err(| error | crate
                                        ::TerraneForeignError(crate ::TerraneRaised::raised(error,
                                        crate ::TERRANE_NO_SITE))) ?, 17_i64
                                    ),
                                );
                                __terrane_macro_result
                            })
                        }),
                    )
                    .unwrap_or_else(|payload| Err(
                        crate::__terrane_dependency_panic(
                            payload,
                            "terrane-expression-macro-witness",
                            "witness::selected",
                        ),
                    )),
                16 /* terrane-site: src/main.trn:49:18-49:46 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&chosen));
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(evaluations(),
        17 /* terrane-site: src/main.trn:51:13-51:25 */))
    );
    println!("{}", terrane_scalar_support::scalar_text(&contextual()));
    combined = terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let __terrane_macro_result: i64 = core::convert::Into::into(
                                    witness::layout::combine!(4_i64, 6_i64),
                                );
                                __terrane_macro_result
                            })
                        }),
                    )
                    .unwrap_or_else(|payload| Err(
                        crate::__terrane_dependency_panic(
                            payload,
                            "terrane-expression-macro-witness",
                            "witness::layout::combine",
                        ),
                    )),
                18 /* terrane-site: src/main.trn:53:20-53:33 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&combined));
    empty_values = terrane_collection_support::List::new(
        __terrane_raised(
                std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let __terrane_macro_result: std::vec::Vec<i64> = core::convert::Into::into(
                                    witness::values!(),
                                );
                                __terrane_macro_result
                            })
                        }),
                    )
                    .unwrap_or_else(|payload| Err(
                        crate::__terrane_dependency_panic(
                            payload,
                            "terrane-expression-macro-witness",
                            "witness::values",
                        ),
                    )),
                19 /* terrane-site: src/main.trn:55:32-55:39 */,
            )
            .into_iter()
            .map(|item| terrane_int_support::Int::from(i128::from(item)))
            .collect(),
    );
    let __terrane_iterable_1 = empty_values;
    let mut __terrane_iterator_1 = terrane_collection_support::slice_iterator(
        __terrane_iterable_1.as_slice(),
    );
    loop {
        value = match __terrane_iterator_1.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&value));
    }
    println!("{}", String::from("empty collection selected"));
    let mut __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            let _ = checked
                .insert(
                    terrane_int_support::Int::from(
                        i128::from(
                            __terrane_raised_completion!(
                                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ->
                                Result < _, crate ::TerraneMacroError > { Ok({ let
                                __terrane_macro_result : i64 =
                                core::convert::Into::into(witness::checked_value!(true));
                                __terrane_macro_result }) })).unwrap_or_else(| payload |
                                Err(crate ::__terrane_dependency_panic(payload,
                                "terrane-expression-macro-witness",
                                "witness::checked_value").into())), 20 /* terrane-site: src/main.trn:60:23-60:42 */
                            ),
                        ),
                    ),
                );
            println!(
                "{}", terrane_scalar_support::scalar_text(&checked.as_ref()
                .expect("flow-proven available binding"))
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
                        == TerraneErrorKind::Custom(DescriptorId(1))
                {
                    __terrane_handled_1 = true;
                    let _ = failure.insert(__terrane_error_1.clone());
                    let _ = panic_message
                        .insert(
                            failure
                                .as_ref()
                                .expect("flow-proven available binding")
                                .message()
                                .to_owned(),
                        );
                    println!(
                        "{}{}", String::from("macro panic attributed: "),
                        terrane_scalar_support::scalar_text(&{ let
                        __terrane_string_argument_0 = "witness::checked_value";
                        panic_message.as_ref().expect("flow-proven available binding")
                        .contains(std::convert::AsRef:: < str >
                        ::as_ref(&__terrane_string_argument_0)) })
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
        println!("{}", String::from("panic finally"));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_1 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_1 = replacement,
    }
    match __terrane_completion_1 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_traced(select_operand(false,
        true), 21 /* terrane-site: src/main.trn:67:13-67:40 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_traced(select_operand(true,
        false), 22 /* terrane-site: src/main.trn:68:13-68:40 */))
    );
    let __terrane_completion_2: TerraneCompletion<()> = (|| {
        let __terrane_try_2: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(select_operand(true,
                true), 23 /* terrane-site: src/main.trn:70:17-70:43 */))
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
                    println!("{}", String::from("caught operand coercion-error"));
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
