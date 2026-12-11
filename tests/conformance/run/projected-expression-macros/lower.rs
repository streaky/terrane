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
                2 /* terrane-site: src/main.trn:16:17-16:21 */,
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
                3 /* terrane-site: src/main.trn:18:17-18:29 */,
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
                4 /* terrane-site: src/main.trn:20:18-20:37 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&nested));
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(sum(),
        5 /* terrane-site: src/main.trn:22:13-22:26 */))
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
        6 /* terrane-site: src/main.trn:23:21-23:36 */,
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
        7 /* terrane-site: src/main.trn:29:19-29:51 */,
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
                8 /* terrane-site: src/main.trn:31:28-31:43 */,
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
                                        (&__terrane_raised(next(), 9 /* terrane-site: src/main.trn:34:28-34:33 */)).map_err(| error | crate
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
                10 /* terrane-site: src/main.trn:34:20-34:34 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&repeated));
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(evaluations(),
        11 /* terrane-site: src/main.trn:36:13-36:25 */))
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
                                        (&__terrane_raised(next(), 12 /* terrane-site: src/main.trn:37:36-37:41 */)).map_err(| error | crate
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
                13 /* terrane-site: src/main.trn:37:18-37:46 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&chosen));
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(evaluations(),
        14 /* terrane-site: src/main.trn:39:13-39:25 */))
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
                15 /* terrane-site: src/main.trn:41:20-41:33 */,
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
                16 /* terrane-site: src/main.trn:43:32-43:39 */,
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
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            let _ = checked
                .insert(
                    terrane_int_support::Int::from(
                        i128::from(
                            __terrane_raised_completion!(
                                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ->
                                Result < _, crate ::TerraneForeignError > { Ok({ let
                                __terrane_macro_result : i64 =
                                core::convert::Into::into(witness::checked_value!(true));
                                __terrane_macro_result }) })).unwrap_or_else(| payload |
                                Err(crate ::__terrane_dependency_panic(payload,
                                "terrane-expression-macro-witness",
                                "witness::checked_value"))), 17 /* terrane-site: src/main.trn:48:23-48:42 */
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
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0
                    && __terrane_error_0.kind
                        == TerraneErrorKind::Custom(DescriptorId(1))
                {
                    __terrane_handled_0 = true;
                    let _ = failure.insert(__terrane_error_0.clone());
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
