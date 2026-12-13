// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: rethrow-catch-all
fn fail(first: bool) -> Result<(), TerraneError> {
    if first {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::DivisionByZero,
                0 /* terrane-site: case.trn:6:5-6:27 */,
            ),
        );
    }
    return Err(
        TerraneError::raised(
            TerraneErrorKind::ArithmeticOverflow,
            1 /* terrane-site: case.trn:7:3-7:28 */,
        ),
    );
}
fn forward(first: bool) -> Result<(), TerraneError> {
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                fail(first), 2 /* terrane-site: case.trn:11:5-11:16 */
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
                    && __terrane_error_0.kind == TerraneErrorKind::DivisionByZero
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("handled first"));
                }
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    let __terrane_completion_1: TerraneCompletion<()> = (|| {
                        let __terrane_try_1: TerraneCompletion<()> = (|| {
                            return TerraneCompletion::Error(
                                __terrane_error_0
                                    .clone()
                                    .at(3 /* terrane-site: case.trn:16:7-16:12 */),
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
                                if !__terrane_handled_1
                                    && (__terrane_error_1.kind
                                        == TerraneErrorKind::CoercionError
                                        || __terrane_error_1.kind
                                            == TerraneErrorKind::ArithmeticOverflow)
                                {
                                    __terrane_handled_1 = true;
                                    return TerraneCompletion::Error(
                                        __terrane_error_1
                                            .clone()
                                            .at(4 /* terrane-site: case.trn:18:7-18:12 */),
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
fn main() {
    let mut __terrane_completion_2: TerraneCompletion<()> = (|| {
        let __terrane_try_2: TerraneCompletion<()> = (|| {
            let __terrane_completion_3: TerraneCompletion<()> = (|| {
                let __terrane_try_3: TerraneCompletion<()> = (|| {
                    return TerraneCompletion::Error(
                        TerraneError::raised(
                            TerraneErrorKind::ArithmeticOverflow,
                            5 /* terrane-site: case.trn:23:7-23:32 */,
                        ),
                    );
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
                        if !__terrane_handled_3
                            && __terrane_error_3.kind
                                == TerraneErrorKind::ArithmeticOverflow
                        {
                            __terrane_handled_3 = true;
                            return TerraneCompletion::Error(
                                __terrane_error_3
                                    .clone()
                                    .at(6 /* terrane-site: case.trn:25:7-25:12 */),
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
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2 {
                    __terrane_handled_2 = true;
                    println!("{}", String::from("caught"));
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_2: TerraneCompletion<()> = (|| {
        println!("{}", String::from("finally"));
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
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    __terrane_traced(forward(true), 7 /* terrane-site: case.trn:30:3-30:16 */);
    let __terrane_completion_4: TerraneCompletion<()> = (|| {
        let __terrane_try_4: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                forward(false), 8 /* terrane-site: case.trn:32:5-32:19 */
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
                    && __terrane_error_4.kind == TerraneErrorKind::ArithmeticOverflow
                {
                    __terrane_handled_4 = true;
                    println!("{}", String::from("rethrown to caller"));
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
}
