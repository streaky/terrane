// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn right(
    value: terrane_int_support::Int,
    count: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    return Ok(
        __terrane_raised_err(
            value.shift_right(&count),
            0 /* terrane-site: case.trn:8:12-8:26 */,
        )?,
    );
}
fn left(
    value: terrane_int_support::Int,
    count: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    return Ok(
        __terrane_raised_err(
            value.shift_left(&count),
            1 /* terrane-site: case.trn:11:12-11:26 */,
        )?,
    );
}
fn named_left(
    value: terrane_int_support::Int,
    count: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    return Ok(
        __terrane_raised_err(
            value.clone().shift_left(&count.clone()),
            2 /* terrane-site: case.trn:14:13-14:36 */,
        )?,
    );
}
fn named_right(
    value: terrane_int_support::Int,
    count: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    return Ok(
        __terrane_raised_err(
            value.clone().shift_right(&count.clone()),
            3 /* terrane-site: case.trn:17:13-17:37 */,
        )?,
    );
}
fn quotient(
    value: terrane_int_support::Int,
    divisor: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    return Ok(
        __terrane_raised_err(
            value.clone().euclidean_div(&divisor.clone()),
            4 /* terrane-site: case.trn:20:13-20:34 */,
        )?,
    );
}
fn remainder(
    value: terrane_int_support::Int,
    divisor: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    return Ok(
        __terrane_raised_err(
            value.clone().modulo(&divisor.clone()),
            5 /* terrane-site: case.trn:23:13-23:37 */,
        )?,
    );
}
fn combined(
    value: terrane_int_support::Int,
    divisor: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    return Ok(
        __terrane_raised_err(
                value.clone().div_rem(&divisor.clone()),
                6 /* terrane-site: case.trn:26:13-26:35 */,
            )?
            .quotient,
    );
}
fn mapped(count: terrane_int_support::Int) -> Result<(), TerraneError> {
    let values: terrane_collection_support::List<terrane_int_support::Int>;
    let result: terrane_collection_support::List<terrane_int_support::Int>;
    values = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(2_i128),
            terrane_int_support::Int::from(3_i128)
        ],
    );
    result = {
        let __terrane_pipeline_source = &values;
        let __terrane_pipeline_callback_1 = {
            let count = count.clone();
            std::sync::Arc::new(move |
                item: terrane_int_support::Int,
            | -> Result<terrane_int_support::Int, TerraneError> {
                return Ok(
                    __terrane_raised_err(
                        item.shift_left(&count),
                        7 /* terrane-site: case.trn:32:20-32:33 */,
                    )?,
                );
            })
        };
        let mut __terrane_pipeline_output: Vec<terrane_int_support::Int> = Vec::with_capacity(
            __terrane_pipeline_source.as_slice().len(),
        );
        for __terrane_pipeline_item in __terrane_pipeline_source.as_slice() {
            {
                let __terrane_pipeline_mapped_1 = __terrane_traced_err(
                    __terrane_pipeline_callback_1((*__terrane_pipeline_item).clone()),
                    8 /* terrane-site: case.trn:30:39-32:34 */,
                )?;
                __terrane_pipeline_output.push(__terrane_pipeline_mapped_1);
            }
        }
        terrane_collection_support::List::new(__terrane_pipeline_output)
    };
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
        __terrane_raised_err(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        9 /* terrane-site: case.trn:34:19-34:20 */) ?; __terrane_raised_err(result
        .get_or_error(__terrane_index), 10 /* terrane-site: case.trn:34:12-34:21 */) ?
        }), String::from(" "), terrane_scalar_support::scalar_text(&{ let __terrane_index
        =
        __terrane_raised_err(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
        11 /* terrane-site: case.trn:34:35-34:36 */) ?; __terrane_raised_err(result
        .get_or_error(__terrane_index), 12 /* terrane-site: case.trn:34:28-34:37 */) ?
        })
    );
    Ok(())
}
fn main() {
    let value: i64;
    let zero: i64;
    let constant_zero: i64;
    let floor: i64;
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(right(terrane_int_support::Int::from(1_i128),
                terrane_int_support::Int::from(- 1_i128)), 13 /* terrane-site: case.trn:38:17-38:29 */))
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
                    && __terrane_error_0.kind == TerraneErrorKind::NegativeShiftCount
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("right caught"));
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
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(named_right(terrane_int_support::Int::from(1_i128),
                terrane_int_support::Int::from(- 1_i128)), 14 /* terrane-site: case.trn:42:17-42:35 */))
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
                    && __terrane_error_1.kind == TerraneErrorKind::NegativeShiftCount
                {
                    __terrane_handled_1 = true;
                    println!("{}", String::from("named right caught"));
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
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(left(terrane_int_support::Int::from(1_i128),
                terrane_int_support::Int::from(- 1_i128)), 15 /* terrane-site: case.trn:46:17-46:28 */))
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
                    && __terrane_error_2.kind == TerraneErrorKind::NegativeShiftCount
                {
                    __terrane_handled_2 = true;
                    println!("{}", String::from("left caught"));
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
    let __terrane_completion_3: TerraneCompletion<()> = (|| {
        let __terrane_try_3: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(named_left(terrane_int_support::Int::from(1_i128),
                terrane_int_support::Int::from(- 1_i128)), 16 /* terrane-site: case.trn:50:17-50:34 */))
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
                    && __terrane_error_3.kind == TerraneErrorKind::NegativeShiftCount
                {
                    __terrane_handled_3 = true;
                    println!("{}", String::from("named left caught"));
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
    let __terrane_completion_4: TerraneCompletion<()> = (|| {
        let __terrane_try_4: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                mapped(terrane_int_support::Int::from(1_i128)), 17 /* terrane-site: case.trn:54:9-54:18 */
            );
            __terrane_traced_completion!(
                mapped(terrane_int_support::Int::from(- 1_i128)), 18 /* terrane-site: case.trn:55:9-55:19 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_4 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_4) => {
                let mut __terrane_handled_4 = false;
                if !__terrane_handled_4
                    && __terrane_error_4.kind == TerraneErrorKind::NegativeShiftCount
                {
                    __terrane_handled_4 = true;
                    println!("{}", String::from("mapper caught"));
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
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_5: TerraneCompletion<()> = (|| {
        let __terrane_try_5: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(quotient(terrane_int_support::Int::from(10_i128),
                terrane_int_support::Int::from(0_i128)), 19 /* terrane-site: case.trn:59:17-59:32 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_5 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_5) => {
                let mut __terrane_handled_5 = false;
                if !__terrane_handled_5
                    && __terrane_error_5.kind == TerraneErrorKind::DivisionByZero
                {
                    __terrane_handled_5 = true;
                    println!("{}", String::from("divide caught"));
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
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_6: TerraneCompletion<()> = (|| {
        let __terrane_try_6: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(remainder(terrane_int_support::Int::from(10_i128),
                terrane_int_support::Int::from(0_i128)), 20 /* terrane-site: case.trn:63:17-63:33 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_6 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_6) => {
                let mut __terrane_handled_6 = false;
                if !__terrane_handled_6
                    && __terrane_error_6.kind == TerraneErrorKind::DivisionByZero
                {
                    __terrane_handled_6 = true;
                    println!("{}", String::from("remainder caught"));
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
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_7: TerraneCompletion<()> = (|| {
        let __terrane_try_7: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(combined(terrane_int_support::Int::from(10_i128),
                terrane_int_support::Int::from(0_i128)), 21 /* terrane-site: case.trn:67:17-67:32 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_7 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_7) => {
                let mut __terrane_handled_7 = false;
                if !__terrane_handled_7
                    && __terrane_error_7.kind == TerraneErrorKind::DivisionByZero
                {
                    __terrane_handled_7 = true;
                    println!("{}", String::from("div-rem caught"));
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
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    value = 10;
    zero = 0;
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(value
        as i128).euclidean_div(&terrane_int_support::Int::from(zero as i128)).ok()
        .is_none())
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(value
        as i128).modulo(&terrane_int_support::Int::from(zero as i128)).ok().is_none())
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced(right(__terrane_traced(left(terrane_int_support::Int::from(3_i128),
        terrane_int_support::Int::from(1048576_i128)), 22 /* terrane-site: case.trn:74:21-74:37 */), terrane_int_support::Int::from(1048576_i128)),
        23 /* terrane-site: case.trn:74:13-74:47 */))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced(named_right(__terrane_traced(named_left(terrane_int_support::Int::from(-
        3_i128), terrane_int_support::Int::from(1048576_i128)), 24 /* terrane-site: case.trn:75:27-75:50 */), terrane_int_support::Int::from(1048576_i128)),
        25 /* terrane-site: case.trn:75:13-75:60 */))
    );
    let __terrane_completion_8: TerraneCompletion<()> = (|| {
        let __terrane_try_8: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(left(terrane_int_support::Int::from(1_i128),
                terrane_int_support::Int::from(1048577_i128)), 26 /* terrane-site: case.trn:77:17-77:33 */))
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
                    && __terrane_error_8.kind == TerraneErrorKind::ResourceError
                {
                    __terrane_handled_8 = true;
                    println!("{}", String::from("left limit"));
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
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_9: TerraneCompletion<()> = (|| {
        let __terrane_try_9: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(named_left(terrane_int_support::Int::from(-
                1_i128), terrane_int_support::Int::from(1048577_i128)),
                27 /* terrane-site: case.trn:81:17-81:40 */))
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
                    && __terrane_error_9.kind == TerraneErrorKind::ResourceError
                {
                    __terrane_handled_9 = true;
                    println!("{}", String::from("named left limit"));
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
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced(left(terrane_int_support::Int::from(0_i128),
        terrane_int_support::Int::from(1048577_i128)), 28 /* terrane-site: case.trn:84:13-84:29 */))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced(named_right(terrane_int_support::Int::from(-
        2_i128), terrane_int_support::Int::from(1048577_i128)), 29 /* terrane-site: case.trn:85:13-85:37 */))
    );
    constant_zero = 0;
    floor = -1;
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&constant_zero), String::from(" "),
        terrane_scalar_support::scalar_text(&floor)
    );
}
