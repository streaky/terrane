// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: completion-parameter-body-only-restore
fn eat(
    value: terrane_collection_support::List<terrane_int_support::Int>,
) -> terrane_int_support::Int {
    return terrane_int_support::Int::from(value.length());
}
fn restored(
    value: terrane_collection_support::List<terrane_int_support::Int>,
) -> terrane_int_support::Int {
    let mut value: Option<terrane_collection_support::List<terrane_int_support::Int>> = Some(
        value,
    );
    let __terrane_completion_0: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_0: TerraneCompletion<terrane_int_support::Int> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&eat(value.as_ref()
                .expect("flow-proven available binding").clone()))
            );
            let _ = value
                .insert(
                    terrane_collection_support::List::<
                        terrane_int_support::Int,
                    >::new(vec![terrane_int_support::Int::from(2_i128)]),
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
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    println!("{}", terrane_scalar_support::scalar_text(&9));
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
    return {
        let __terrane_index = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            0 /* terrane-site: case.trn:14:18-14:19 */,
        );
        __terrane_raised(
            value
                .as_ref()
                .expect("flow-proven available binding")
                .get_or_error(__terrane_index),
            1 /* terrane-site: case.trn:14:12-14:20 */,
        )
    };
}
fn restored_explicitly(
    value: terrane_collection_support::List<terrane_int_support::Int>,
) -> terrane_int_support::Int {
    let mut value: Option<terrane_collection_support::List<terrane_int_support::Int>> = Some(
        value,
    );
    let __terrane_completion_1: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_1: TerraneCompletion<terrane_int_support::Int> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&eat(value.take()
                .expect("flow-proven availability")))
            );
            let _ = value
                .insert(
                    terrane_collection_support::List::<
                        terrane_int_support::Int,
                    >::new(vec![terrane_int_support::Int::from(2_i128)]),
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
                    println!("{}", terrane_scalar_support::scalar_text(&9));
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
    return {
        let __terrane_index = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            2 /* terrane-site: case.trn:22:18-22:19 */,
        );
        __terrane_raised(
            value
                .as_ref()
                .expect("flow-proven available binding")
                .get_or_error(__terrane_index),
            3 /* terrane-site: case.trn:22:12-22:20 */,
        )
    };
}
fn routed(
    value: terrane_collection_support::List<terrane_int_support::Int>,
    route: terrane_int_support::Int,
) -> terrane_int_support::Int {
    let mut value: Option<terrane_collection_support::List<terrane_int_support::Int>> = Some(
        value,
    );
    let mut index: terrane_int_support::Int;
    index = terrane_int_support::Int::from(0_i128);
    while index < terrane_int_support::Int::from(2_i128) {
        index = &index + &terrane_int_support::Int::from(1_i128);
        let mut __terrane_completion_2: TerraneCompletion<terrane_int_support::Int> = (||
        {
            let __terrane_try_2: TerraneCompletion<terrane_int_support::Int> = (|| {
                if route == terrane_int_support::Int::from(0_i128) {
                    return TerraneCompletion::Error(
                        TerraneError::raised(
                            TerraneErrorKind::CoercionError,
                            4 /* terrane-site: case.trn:30:17-30:37 */,
                        ),
                    );
                }
                println!(
                    "{}", terrane_scalar_support::scalar_text(&eat(value.take()
                    .expect("flow-proven availability")))
                );
                let _ = value
                    .insert(
                        terrane_collection_support::List::<
                            terrane_int_support::Int,
                        >::new(vec![&index + &terrane_int_support::Int::from(2_i128)]),
                    );
                if index == terrane_int_support::Int::from(1_i128) {
                    return TerraneCompletion::Continue;
                }
                if route == terrane_int_support::Int::from(1_i128) {
                    return TerraneCompletion::Return({
                        let __terrane_index = __terrane_raised_completion!(
                            terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                            5 /* terrane-site: case.trn:36:30-36:31 */
                        );
                        __terrane_raised_completion!(
                            value.as_ref().expect("flow-proven available binding")
                            .get_or_error(__terrane_index), 6 /* terrane-site: case.trn:36:24-36:32 */
                        )
                    });
                }
                return TerraneCompletion::Break;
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
                    if !__terrane_handled_2
                        && __terrane_error_2.kind == TerraneErrorKind::CoercionError
                    {
                        __terrane_handled_2 = true;
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_index =
                            __terrane_raised_completion!(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                            7 /* terrane-site: case.trn:39:26-39:27 */);
                            __terrane_raised_completion!(value.as_ref()
                            .expect("flow-proven available binding")
                            .get_or_error(__terrane_index), 8 /* terrane-site: case.trn:39:20-39:28 */) })
                        );
                        return TerraneCompletion::Break;
                    }
                    if !__terrane_handled_2 {
                        return TerraneCompletion::Error(__terrane_error_2);
                    }
                }
            }
            TerraneCompletion::Normal
        })();
        let __terrane_finally_2: TerraneCompletion<terrane_int_support::Int> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
                __terrane_raised_completion!(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                9 /* terrane-site: case.trn:42:26-42:27 */);
                __terrane_raised_completion!(value.as_ref()
                .expect("flow-proven available binding").get_or_error(__terrane_index),
                10 /* terrane-site: case.trn:42:20-42:28 */) })
            );
            TerraneCompletion::Normal
        })();
        match __terrane_finally_2 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_2 = replacement,
        }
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
    return {
        let __terrane_index = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            11 /* terrane-site: case.trn:43:18-43:19 */,
        );
        __terrane_raised(
            value
                .as_ref()
                .expect("flow-proven available binding")
                .get_or_error(__terrane_index),
            12 /* terrane-site: case.trn:43:12-43:20 */,
        )
    };
}
fn restored_nested(
    value: terrane_collection_support::List<terrane_int_support::Int>,
) -> terrane_int_support::Int {
    let mut value: Option<terrane_collection_support::List<terrane_int_support::Int>> = Some(
        value,
    );
    let __terrane_completion_3: TerraneCompletion<terrane_int_support::Int> = (|| {
        let __terrane_try_3: TerraneCompletion<terrane_int_support::Int> = (|| {
            let mut __terrane_completion_4: TerraneCompletion<
                terrane_int_support::Int,
            > = (|| {
                let __terrane_try_4: TerraneCompletion<terrane_int_support::Int> = (|| {
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&eat(value.take()
                        .expect("flow-proven availability")))
                    );
                    let _ = value
                        .insert(
                            terrane_collection_support::List::<
                                terrane_int_support::Int,
                            >::new(vec![terrane_int_support::Int::from(3_i128)]),
                        );
                    return TerraneCompletion::Error(
                        TerraneError::raised(
                            TerraneErrorKind::CoercionError,
                            13 /* terrane-site: case.trn:50:13-50:33 */,
                        ),
                    );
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
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
                    __terrane_raised_completion!(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                    14 /* terrane-site: case.trn:52:26-52:27 */);
                    __terrane_raised_completion!(value.as_ref()
                    .expect("flow-proven available binding")
                    .get_or_error(__terrane_index), 15 /* terrane-site: case.trn:52:20-52:28 */) })
                );
                TerraneCompletion::Normal
            })();
            match __terrane_finally_4 {
                TerraneCompletion::Normal => {}
                replacement => __terrane_completion_4 = replacement,
            }
            match __terrane_completion_4 {
                TerraneCompletion::Normal => {
                    __terrane_generated_defect("non-fallthrough try completed normally")
                }
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Error(error) => return TerraneCompletion::Error(error),
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => {
                    __terrane_generated_defect("non-continuing try produced continue")
                }
            }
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
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index
                        =
                        __terrane_raised_completion!(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                        16 /* terrane-site: case.trn:54:22-54:23 */);
                        __terrane_raised_completion!(value.as_ref()
                        .expect("flow-proven available binding")
                        .get_or_error(__terrane_index), 17 /* terrane-site: case.trn:54:16-54:24 */) })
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
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    return {
        let __terrane_index = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            18 /* terrane-site: case.trn:55:18-55:19 */,
        );
        __terrane_raised(
            value
                .as_ref()
                .expect("flow-proven available binding")
                .get_or_error(__terrane_index),
            19 /* terrane-site: case.trn:55:12-55:20 */,
        )
    };
}
fn main() {
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&restored(terrane_collection_support::List::
        < terrane_int_support::Int >
        ::new(vec![terrane_int_support::Int::from(1_i128)])))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&restored_explicitly(terrane_collection_support::List::
        < terrane_int_support::Int >
        ::new(vec![terrane_int_support::Int::from(1_i128)])))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&routed(terrane_collection_support::List:: <
        terrane_int_support::Int > ::new(vec![terrane_int_support::Int::from(1_i128)]),
        terrane_int_support::Int::from(0_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&routed(terrane_collection_support::List:: <
        terrane_int_support::Int > ::new(vec![terrane_int_support::Int::from(1_i128)]),
        terrane_int_support::Int::from(1_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&routed(terrane_collection_support::List:: <
        terrane_int_support::Int > ::new(vec![terrane_int_support::Int::from(1_i128)]),
        terrane_int_support::Int::from(2_i128)))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&restored_nested(terrane_collection_support::List::
        < terrane_int_support::Int >
        ::new(vec![terrane_int_support::Int::from(1_i128)])))
    );
}
