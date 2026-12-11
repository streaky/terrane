// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn contextual() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: i64 = core::convert::Into::into(
                            witness::sum!(20_i64, 22_i64),
                        );
                        __terrane_macro_result
                    })
                }(),
                0 /* terrane-site: src/main.trn:8:12-8:23 */,
            ),
        ),
    );
}
fn disable_record(record: &mut Packet) -> terrane_int_support::Int {
    return terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: i64 = core::convert::Into::into(
                            witness::disable!(&mut * record),
                        );
                        __terrane_macro_result
                    })
                }(),
                1 /* terrane-site: src/main.trn:11:12-11:27 */,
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
    empty = terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: i64 = core::convert::Into::into(
                            witness::sum!(),
                        );
                        __terrane_macro_result
                    })
                }(),
                2 /* terrane-site: src/main.trn:14:17-14:21 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&empty));
    total = terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: i64 = core::convert::Into::into(
                            witness::sum!(1_i64, 2_i64, 3_i64),
                        );
                        __terrane_macro_result
                    })
                }(),
                3 /* terrane-site: src/main.trn:16:17-16:29 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&total));
    nested = terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: i64 = core::convert::Into::into(
                            witness::sum!(witness::sum!(2_i64, 3_i64), 4_i64),
                        );
                        __terrane_macro_result
                    })
                }(),
                4 /* terrane-site: src/main.trn:18:18-18:37 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&nested));
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(sum(),
        5 /* terrane-site: src/main.trn:20:13-20:26 */))
    );
    record = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            Ok({
                let __terrane_macro_result: witness::Packet = core::convert::Into::into(
                    witness::packet!(7_i64, true),
                );
                __terrane_macro_result
            })
        }(),
        6 /* terrane-site: src/main.trn:21:21-21:36 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&record.value));
    println!("{}", terrane_scalar_support::scalar_text(&record.enabled));
    observed = disable_record(&mut record);
    println!("{}", terrane_scalar_support::scalar_text(&observed));
    println!("{}", terrane_scalar_support::scalar_text(&record.enabled));
    text = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            Ok({
                let __terrane_macro_result: String = core::convert::Into::into(
                    witness::message!("{}:{}", 7_i64, true),
                );
                __terrane_macro_result
            })
        }(),
        7 /* terrane-site: src/main.trn:27:19-27:44 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&text));
    sequence = terrane_collection_support::List::new(
        __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: std::vec::Vec<i64> = core::convert::Into::into(
                            witness::values!(3_i64, 5_i64, 8_i64),
                        );
                        __terrane_macro_result
                    })
                }(),
                8 /* terrane-site: src/main.trn:29:28-29:43 */,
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
                || -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: i64 = core::convert::Into::into(
                            witness::twice!(
                                terrane_int_support::coerce::< i64 >
                                (&__terrane_raised(next(), 9 /* terrane-site: src/main.trn:32:28-32:33 */)).map_err(| error | crate
                                ::TerraneForeignError(crate ::TerraneRaised::raised(error,
                                crate ::TERRANE_NO_SITE))) ?
                            ),
                        );
                        __terrane_macro_result
                    })
                }(),
                10 /* terrane-site: src/main.trn:32:20-32:34 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&repeated));
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(evaluations(),
        11 /* terrane-site: src/main.trn:34:13-34:25 */))
    );
    chosen = terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: i64 = core::convert::Into::into(
                            witness::selected!(
                                false, terrane_int_support::coerce::< i64 >
                                (&__terrane_raised(next(), 12 /* terrane-site: src/main.trn:35:36-35:41 */)).map_err(| error | crate
                                ::TerraneForeignError(crate ::TerraneRaised::raised(error,
                                crate ::TERRANE_NO_SITE))) ?, 17_i64
                            ),
                        );
                        __terrane_macro_result
                    })
                }(),
                13 /* terrane-site: src/main.trn:35:18-35:46 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&chosen));
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(evaluations(),
        14 /* terrane-site: src/main.trn:37:13-37:25 */))
    );
    println!("{}", terrane_scalar_support::scalar_text(&contextual()));
    combined = terrane_int_support::Int::from(
        i128::from(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: i64 = core::convert::Into::into(
                            witness::layout::combine!(4_i64, 6_i64),
                        );
                        __terrane_macro_result
                    })
                }(),
                15 /* terrane-site: src/main.trn:39:20-39:33 */,
            ),
        ),
    );
    println!("{}", terrane_scalar_support::scalar_text(&combined));
    empty_values = terrane_collection_support::List::new(
        __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    Ok({
                        let __terrane_macro_result: std::vec::Vec<i64> = core::convert::Into::into(
                            witness::values!(),
                        );
                        __terrane_macro_result
                    })
                }(),
                16 /* terrane-site: src/main.trn:41:32-41:39 */,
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
}
