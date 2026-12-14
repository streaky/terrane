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
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_1: {
        '__terrane_pending_continue_1: {
            '__terrane_pending_break_1: {
                let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_1: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_1: {
                        '__terrane_normal_1: {
                            let __terrane_error_1: TerraneError = '__terrane_catch_1: {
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
                                break '__terrane_normal_1;
                            };
                            {
                                println!("{}", terrane_scalar_support::scalar_text(&9));
                                break '__terrane_normal_1;
                            }
                        }
                        break '__terrane_after_1;
                    };
                };
            };
        };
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
    #[allow(unused_labels)]
    '__terrane_break_0: while index < terrane_int_support::Int::from(2_i128) {
        index = &index + &terrane_int_support::Int::from(1_i128);
        #[allow(unused_labels, unreachable_code)]
        '__terrane_after_2: {
            '__terrane_pending_continue_2: {
                '__terrane_pending_break_2: {
                    let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_2: {
                        let __terrane_pending_error: TerraneError = '__terrane_pending_error_2: {
                            '__terrane_normal_2: {
                                let __terrane_error_2: TerraneError = '__terrane_catch_2: {
                                    if route == terrane_int_support::Int::from(0_i128) {
                                        break '__terrane_catch_2 TerraneError::raised(
                                            TerraneErrorKind::CoercionError,
                                            4 /* terrane-site: case.trn:30:17-30:37 */,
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
                                            >::new(
                                                vec![&index + &terrane_int_support::Int::from(2_i128)],
                                            ),
                                        );
                                    if index == terrane_int_support::Int::from(1_i128) {
                                        break '__terrane_pending_continue_2;
                                    }
                                    if route == terrane_int_support::Int::from(1_i128) {
                                        break '__terrane_pending_return_2 ({
                                            let __terrane_index = match terrane_collection_support::index_from_int(
                                                &terrane_int_support::Int::from(0_i128),
                                            ) {
                                                Ok(value) => value,
                                                Err(error) => {
                                                    break '__terrane_catch_2 __terrane_fresh_error(
                                                        error,
                                                        5 /* terrane-site: case.trn:36:30-36:31 */,
                                                    );
                                                }
                                            };
                                            match value
                                                .as_ref()
                                                .expect("flow-proven available binding")
                                                .get_or_error(__terrane_index)
                                            {
                                                Ok(value) => value,
                                                Err(error) => {
                                                    break '__terrane_catch_2 __terrane_fresh_error(
                                                        error,
                                                        6 /* terrane-site: case.trn:36:24-36:32 */,
                                                    );
                                                }
                                            }
                                        });
                                    }
                                    break '__terrane_pending_break_2;
                                };
                                if __terrane_error_2.kind == TerraneErrorKind::CoercionError
                                {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&{ let
                                        __terrane_index = match
                                        terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128))
                                        { Ok(value) => value, Err(error) => { break
                                        '__terrane_pending_error_2 __terrane_fresh_error(error,
                                        7 /* terrane-site: case.trn:39:26-39:27 */); } }; match
                                        value.as_ref().expect("flow-proven available binding")
                                        .get_or_error(__terrane_index) { Ok(value) => value,
                                        Err(error) => { break '__terrane_pending_error_2
                                        __terrane_fresh_error(error, 8 /* terrane-site: case.trn:39:20-39:28 */); } } })
                                    );
                                    break '__terrane_pending_break_2;
                                }
                                break '__terrane_pending_error_2 __terrane_error_2;
                            }
                        };
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_index =
                            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                            9 /* terrane-site: case.trn:42:26-42:27 */);
                            __terrane_raised(value.as_ref()
                            .expect("flow-proven available binding")
                            .get_or_error(__terrane_index), 10 /* terrane-site: case.trn:42:20-42:28 */) })
                        );
                        __terrane_uncaught(__terrane_pending_error);
                    };
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index
                        =
                        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                        9 /* terrane-site: case.trn:42:26-42:27 */);
                        __terrane_raised(value.as_ref()
                        .expect("flow-proven available binding")
                        .get_or_error(__terrane_index), 10 /* terrane-site: case.trn:42:20-42:28 */) })
                    );
                    return __terrane_pending_value;
                };
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
                    __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                    9 /* terrane-site: case.trn:42:26-42:27 */);
                    __terrane_raised(value.as_ref()
                    .expect("flow-proven available binding")
                    .get_or_error(__terrane_index), 10 /* terrane-site: case.trn:42:20-42:28 */) })
                );
                break '__terrane_break_0;
            };
            println!(
                "{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
                __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
                9 /* terrane-site: case.trn:42:26-42:27 */); __terrane_raised(value
                .as_ref().expect("flow-proven available binding")
                .get_or_error(__terrane_index), 10 /* terrane-site: case.trn:42:20-42:28 */) })
            );
            continue '__terrane_break_0;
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
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_3: {
        '__terrane_pending_continue_3: {
            '__terrane_pending_break_3: {
                let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_3: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_3: {
                        '__terrane_normal_3: {
                            let __terrane_error_3: TerraneError = '__terrane_catch_3: {
                                #[allow(unused_labels, unreachable_code)]
                                '__terrane_after_4: {
                                    '__terrane_pending_continue_4: {
                                        '__terrane_pending_break_4: {
                                            let __terrane_pending_value: terrane_int_support::Int = '__terrane_pending_return_4: {
                                                let __terrane_pending_error: TerraneError = '__terrane_pending_error_4: {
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
                                                    break '__terrane_pending_error_4 TerraneError::raised(
                                                        TerraneErrorKind::CoercionError,
                                                        13 /* terrane-site: case.trn:50:13-50:33 */,
                                                    );
                                                };
                                                println!(
                                                    "{}", terrane_scalar_support::scalar_text(&{ let
                                                    __terrane_index = match
                                                    terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128))
                                                    { Ok(value) => value, Err(error) => { break
                                                    '__terrane_catch_3 __terrane_fresh_error(error,
                                                    14 /* terrane-site: case.trn:52:26-52:27 */); } }; match
                                                    value.as_ref().expect("flow-proven available binding")
                                                    .get_or_error(__terrane_index) { Ok(value) => value,
                                                    Err(error) => { break '__terrane_catch_3
                                                    __terrane_fresh_error(error, 15 /* terrane-site: case.trn:52:20-52:28 */); } } })
                                                );
                                                break '__terrane_catch_3 __terrane_pending_error;
                                            };
                                        };
                                    };
                                }
                            };
                            if __terrane_error_3.kind == TerraneErrorKind::CoercionError
                            {
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&{ let
                                    __terrane_index = match
                                    terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128))
                                    { Ok(value) => value, Err(error) => { break
                                    '__terrane_pending_error_3 __terrane_fresh_error(error,
                                    16 /* terrane-site: case.trn:54:22-54:23 */); } }; match
                                    value.as_ref().expect("flow-proven available binding")
                                    .get_or_error(__terrane_index) { Ok(value) => value,
                                    Err(error) => { break '__terrane_pending_error_3
                                    __terrane_fresh_error(error, 17 /* terrane-site: case.trn:54:16-54:24 */); } } })
                                );
                                break '__terrane_normal_3;
                            }
                            break '__terrane_pending_error_3 __terrane_error_3;
                        }
                        break '__terrane_after_3;
                    };
                    __terrane_uncaught(__terrane_pending_error);
                };
            };
        };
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
