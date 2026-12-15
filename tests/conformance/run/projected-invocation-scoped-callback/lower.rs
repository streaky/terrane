// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/label.trn
// Namespace: app
fn exact_label<'view>(state: &'view String) -> witness::BorrowedLabel<'view> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        0 /* terrane-site: src/label.trn:6:12-6:33 */,
    );
}
// Source: src/main.trn
// Namespace: app
fn exact<'view>(state: &'view String) -> witness::BorrowedLabel<'view> {
    return exact_label(state);
}
fn exact_nested<'view>(state: &'view String) -> witness::BorrowedGroup<'view> {
    let first: witness::BorrowedLabel<'_>;
    let second: witness::BorrowedButton<'_>;
    first = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        1 /* terrane-site: src/main.trn:11:13-11:34 */,
    );
    second = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_button(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_button",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        2 /* terrane-site: src/main.trn:12:14-12:36 */,
    );
    return {
        let __terrane_conversion_input_0 = first;
        let __terrane_conversion_input_1 = second;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                witness::borrowed_group(
                                    __terrane_conversion_input_0,
                                    __terrane_conversion_input_1,
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::borrowed_group",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            3 /* terrane-site: src/main.trn:13:12-13:41 */,
        )
    };
}
fn exact_typed<'view>(
    state: &'view String,
) -> witness::BorrowedValue<'view, std::string::String> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_value(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_value",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        4 /* terrane-site: src/main.trn:16:12-16:33 */,
    );
}
fn exact_recursive<'view>(state: &'view String) -> witness::BorrowedLabel<'view> {
    let value: witness::BorrowedLabel<'_>;
    if terrane_int_support::Int::from(terrane_string_support::length(&*state) as i128)
        > terrane_int_support::Int::from(100_i128)
    {
        return exact_recursive(state);
    }
    value = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        5 /* terrane-site: src/main.trn:21:13-21:34 */,
    );
    return value;
}
fn exact_wrapped_binding<'view>(state: &'view String) -> witness::BorrowedGroup<'view> {
    let value: witness::BorrowedLabel<'_>;
    value = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        6 /* terrane-site: src/main.trn:25:13-25:34 */,
    );
    return {
        let __terrane_conversion_input_0 = value;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                witness::borrowed_label_group(__terrane_conversion_input_0),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::borrowed_label_group",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            7 /* terrane-site: src/main.trn:26:12-26:39 */,
        )
    };
}
fn exact_ping<'view>(state: &'view String) -> witness::BorrowedLabel<'view> {
    if terrane_int_support::Int::from(terrane_string_support::length(&*state) as i128)
        > terrane_int_support::Int::from(100_i128)
    {
        return exact_pong(state);
    }
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        8 /* terrane-site: src/main.trn:31:12-31:33 */,
    );
}
fn exact_pong<'view>(state: &'view String) -> witness::BorrowedLabel<'view> {
    if terrane_int_support::Int::from(terrane_string_support::length(&*state) as i128)
        > terrane_int_support::Int::from(100_i128)
    {
        return exact_ping(state);
    }
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        9 /* terrane-site: src/main.trn:36:12-36:33 */,
    );
}
fn exact_inner_label<'view>(state: &'view String) -> witness::BorrowedLabel<'view> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        10 /* terrane-site: src/main.trn:39:12-39:33 */,
    );
}
fn exact_outer_group<'view>(state: &'view String) -> witness::BorrowedGroup<'view> {
    return {
        let __terrane_conversion_input_0 = exact_inner_label(state);
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                witness::borrowed_label_group(__terrane_conversion_input_0),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::borrowed_label_group",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            11 /* terrane-site: src/main.trn:42:12-42:60 */,
        )
    };
}
fn exact_forwarded_binding<'view>(
    state: &'view String,
) -> witness::BorrowedLabel<'view> {
    let value: witness::BorrowedLabel<'_>;
    value = exact_inner_label(state);
    return value;
}
fn exact_reassign_helper_then_producer<'view>(
    state: &'view String,
) -> witness::BorrowedLabel<'view> {
    let mut value: witness::BorrowedLabel<'_>;
    value = exact_inner_label(state);
    let _ = &value;
    value = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        12 /* terrane-site: src/main.trn:50:13-50:34 */,
    );
    return value;
}
fn exact_reassign_reverse<'view>(state: &'view String) -> witness::BorrowedLabel<'view> {
    let mut value: witness::BorrowedLabel<'_>;
    value = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        13 /* terrane-site: src/main.trn:54:13-54:34 */,
    );
    let _ = &value;
    value = exact_inner_label(state);
    return value;
}
fn exact_reassign_conditional<'view>(
    state: &'view String,
) -> witness::BorrowedLabel<'view> {
    let mut value: witness::BorrowedLabel<'_>;
    value = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        14 /* terrane-site: src/main.trn:59:13-59:34 */,
    );
    if terrane_int_support::Int::from(terrane_string_support::length(&*state) as i128)
        > terrane_int_support::Int::from(0_i128)
    {
        value = exact_inner_label(state);
    }
    return value;
}
fn exact_reassign_alias<'view>(state: &'view String) -> witness::BorrowedLabel<'view> {
    let value: witness::BorrowedLabel<'_>;
    let mut alias: witness::BorrowedLabel<'_>;
    value = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        15 /* terrane-site: src/main.trn:65:13-65:34 */,
    );
    alias = value;
    let _ = &alias;
    alias = exact_inner_label(state);
    return alias;
}
fn exact_bound_wrapped<'view>(state: &'view String) -> witness::BorrowedGroup<'view> {
    let value: witness::BorrowedLabel<'_>;
    value = exact_inner_label(state);
    return {
        let __terrane_conversion_input_0 = value;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                witness::borrowed_label_group(__terrane_conversion_input_0),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::borrowed_label_group",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            16 /* terrane-site: src/main.trn:72:12-72:39 */,
        )
    };
}
fn exact_mixed_branch<'view>(state: &'view String) -> witness::BorrowedLabel<'view> {
    let value: witness::BorrowedLabel<'_>;
    if terrane_int_support::Int::from(terrane_string_support::length(&*state) as i128)
        > terrane_int_support::Int::from(1_i128)
    {
        value = exact_inner_label(state);
        return value;
    }
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        17 /* terrane-site: src/main.trn:78:12-78:33 */,
    );
}
fn exact_helper_aggregate<'view>(state: &'view String) -> witness::BorrowedGroup<'view> {
    let mut children: terrane_collection_support::List<witness::BorrowedLabel<'_>>;
    children = terrane_collection_support::List::<
        witness::BorrowedLabel<'_>,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = exact_inner_label(state);
        children.push_unique(__terrane_collection_argument_0);
    };
    {
        let __terrane_collection_argument_0 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok(witness::borrowed_label(&*state)) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::borrowed_label",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            18 /* terrane-site: src/main.trn:83:23-83:44 */,
        );
        children.push_unique(__terrane_collection_argument_0);
    };
    return {
        let __terrane_conversion_input_0 = children;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                witness::borrowed_row(
                                    __terrane_conversion_input_0.into_unique_vec(),
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::borrowed_row",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            19 /* terrane-site: src/main.trn:84:12-84:34 */,
        )
    };
}
fn exact_protected_aggregate<'view>(
    state: &'view String,
) -> witness::BorrowedGroup<'view> {
    let mut children: Option<
        terrane_collection_support::List<witness::BorrowedLabel<'_>>,
    > = None;
    let mut next: Option<witness::BorrowedLabel<'_>> = None;
    let _ = children
        .insert(
            terrane_collection_support::List::<
                witness::BorrowedLabel<'_>,
            >::new(
                vec![
                    { let value : witness::BorrowedLabel < '_ > = __terrane_raised(| | ->
                    Result < _, crate ::TerraneForeignError > { { let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok(witness::borrowed_label(&*
                    state)) })) { Ok(result) => result ?, Err(payload) => return
                    Err(crate ::__terrane_dependency_panic(payload,
                    "terrane-invocation-scoped-witness", "witness::borrowed_label")) };
                    Ok:: < _, crate ::TerraneForeignError > (value) } } (),
                    20 /* terrane-site: src/main.trn:87:23-87:44 */); value }
                ],
            ),
        );
    let _ = next.insert(exact_inner_label(state));
    let mut __terrane_completion_0: TerraneCompletion<witness::BorrowedGroup<'_>> = (|| {
        let __terrane_try_0: TerraneCompletion<witness::BorrowedGroup<'_>> = (|| {
            {
                let __terrane_collection_argument_0 = next
                    .take()
                    .expect("flow-proven availability");
                children
                    .as_mut()
                    .expect("flow-proven available binding")
                    .push_unique(__terrane_collection_argument_0);
            };
            return TerraneCompletion::Return({
                let __terrane_conversion_input_0 = children
                    .take()
                    .expect("flow-proven availability");
                __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > { { let value =
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                    Result < _, crate ::TerraneForeignError > {
                    Ok(witness::borrowed_row(__terrane_conversion_input_0
                    .into_unique_vec())) })) { Ok(result) => result ?, Err(payload) =>
                    return Err(crate ::__terrane_dependency_panic(payload,
                    "terrane-invocation-scoped-witness", "witness::borrowed_row")) };
                    Ok:: < _, crate ::TerraneForeignError > (value) } } (),
                    21 /* terrane-site: src/main.trn:91:16-91:40 */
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
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<witness::BorrowedGroup<'_>> = (|| {
        println!("{}", String::from("row complete"));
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
fn exact_branch<'view>(state: &'view String) -> witness::BorrowedGroup<'view> {
    let intermediate: witness::BorrowedLabel<'_>;
    let button_intermediate: witness::BorrowedButton<'_>;
    if terrane_int_support::Int::from(terrane_string_support::length(&*state) as i128)
        > terrane_int_support::Int::from(1_i128)
    {
        intermediate = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok(witness::borrowed_label(&*state)) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::borrowed_label",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            22 /* terrane-site: src/main.trn:97:24-97:45 */,
        );
        return {
            let __terrane_conversion_input_0 = intermediate;
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    witness::borrowed_label_group(__terrane_conversion_input_0),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-invocation-scoped-witness",
                                        "witness::borrowed_label_group",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                23 /* terrane-site: src/main.trn:98:16-98:50 */,
            )
        };
    }
    button_intermediate = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_button(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_button",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        24 /* terrane-site: src/main.trn:99:27-99:49 */,
    );
    return {
        let __terrane_conversion_input_0 = button_intermediate;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                witness::borrowed_button_group(__terrane_conversion_input_0),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::borrowed_button_group",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            25 /* terrane-site: src/main.trn:100:12-100:54 */,
        )
    };
}
fn exact_aggregate<'view>(state: &'view String) -> witness::BorrowedGroup<'view> {
    let mut children: terrane_collection_support::List<witness::BorrowedLabel<'_>>;
    children = terrane_collection_support::List::<
        witness::BorrowedLabel<'_>,
    >::new(
        vec![
            { let value : witness::BorrowedLabel < '_ > = __terrane_raised(| | -> Result
            < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(witness::borrowed_label(&* state)) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-invocation-scoped-witness",
            "witness::borrowed_label")) }; Ok:: < _, crate ::TerraneForeignError >
            (value) } } (), 26 /* terrane-site: src/main.trn:103:23-103:44 */); value
            }
        ],
    );
    {
        let __terrane_collection_argument_0 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok(witness::borrowed_label(&*state)) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::borrowed_label",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            27 /* terrane-site: src/main.trn:104:23-104:44 */,
        );
        children.push_unique(__terrane_collection_argument_0);
    };
    return {
        let __terrane_conversion_input_0 = children;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                witness::borrowed_row(
                                    __terrane_conversion_input_0.into_unique_vec(),
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::borrowed_row",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            28 /* terrane-site: src/main.trn:105:12-105:34 */,
        )
    };
}
fn direct(state: &i64) -> Label {
    return {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(
            __terrane_raised(
                terrane_int_support::fixed_addition(state.clone(), 1),
                29 /* terrane-site: src/main.trn:108:19-108:28 */,
            ) as i128,
        );
        __terrane_raised(
            label(__terrane_conversion_input_0),
            30 /* terrane-site: src/main.trn:108:12-108:28 */,
        )
    };
}
fn helper(value: i64) -> Label {
    return {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(value as i128);
        __terrane_raised(
            label(__terrane_conversion_input_0),
            31 /* terrane-site: src/main.trn:111:12-111:24 */,
        )
    };
}
fn through_helper(state: &i64) -> Label {
    return helper(
        __terrane_raised(
            terrane_int_support::fixed_addition(state.clone(), 1),
            32 /* terrane-site: src/main.trn:114:20-114:29 */,
        ),
    );
}
fn nested(state: &i64) -> Widget {
    return {
        let __terrane_conversion_input_0 = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                __terrane_raised(
                    terrane_int_support::fixed_addition(state.clone(), 1),
                    33 /* terrane-site: src/main.trn:117:34-117:43 */,
                ) as i128,
            );
            __terrane_raised(
                button(__terrane_conversion_input_0),
                34 /* terrane-site: src/main.trn:117:26-117:43 */,
            )
        };
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok(witness::into_widget(__terrane_conversion_input_0)) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::into_widget",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            35 /* terrane-site: src/main.trn:117:12-117:44 */,
        )
    };
}
fn branch(state: &i64) -> Widget {
    if *state > 0 {
        return {
            let __terrane_conversion_input_0 = {
                let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                    __terrane_raised(
                        terrane_int_support::fixed_addition(state.clone(), 0),
                        36 /* terrane-site: src/main.trn:121:37-121:46 */,
                    ) as i128,
                );
                __terrane_raised(
                    label(__terrane_conversion_input_0),
                    37 /* terrane-site: src/main.trn:121:30-121:46 */,
                )
            };
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok(witness::into_widget(__terrane_conversion_input_0)) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-invocation-scoped-witness",
                                        "witness::into_widget",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                38 /* terrane-site: src/main.trn:121:16-121:47 */,
            )
        };
    }
    return {
        let __terrane_conversion_input_0 = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                __terrane_raised(
                    terrane_int_support::fixed_addition(state.clone(), 7),
                    39 /* terrane-site: src/main.trn:122:34-122:43 */,
                ) as i128,
            );
            __terrane_raised(
                button(__terrane_conversion_input_0),
                40 /* terrane-site: src/main.trn:122:26-122:43 */,
            )
        };
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok(witness::into_widget(__terrane_conversion_input_0)) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::into_widget",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            41 /* terrane-site: src/main.trn:122:12-122:44 */,
        )
    };
}
fn aggregate(state: &i64) -> Widget {
    let mut children: terrane_collection_support::List<Widget>;
    let _ = &state;
    children = terrane_collection_support::List::<Widget>::new(vec![]);
    {
        let __terrane_collection_argument_0 = {
            let __terrane_conversion_input_0 = {
                let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                    1_i128,
                );
                __terrane_raised(
                    traced_label(__terrane_conversion_input_0),
                    42 /* terrane-site: src/main.trn:126:37-126:52 */,
                )
            };
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok(witness::into_widget(__terrane_conversion_input_0)) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-invocation-scoped-witness",
                                        "witness::into_widget",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                43 /* terrane-site: src/main.trn:126:23-126:53 */,
            )
        };
        children.append(__terrane_collection_argument_0);
    };
    {
        let __terrane_collection_argument_0 = {
            let __terrane_conversion_input_0 = {
                let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                    2_i128,
                );
                __terrane_raised(
                    traced_label(__terrane_conversion_input_0),
                    44 /* terrane-site: src/main.trn:127:37-127:52 */,
                )
            };
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok(witness::into_widget(__terrane_conversion_input_0)) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-invocation-scoped-witness",
                                        "witness::into_widget",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                45 /* terrane-site: src/main.trn:127:23-127:53 */,
            )
        };
        children.append(__terrane_collection_argument_0);
    };
    {
        let __terrane_collection_argument_0 = {
            let __terrane_conversion_input_0 = {
                let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                    3_i128,
                );
                __terrane_raised(
                    traced_label(__terrane_conversion_input_0),
                    46 /* terrane-site: src/main.trn:128:37-128:52 */,
                )
            };
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok(witness::into_widget(__terrane_conversion_input_0)) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-invocation-scoped-witness",
                                        "witness::into_widget",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                47 /* terrane-site: src/main.trn:128:23-128:53 */,
            )
        };
        children.append(__terrane_collection_argument_0);
    };
    return {
        let __terrane_conversion_input_0 = {
            let __terrane_conversion_input_0 = children;
            __terrane_raised(
                row(__terrane_conversion_input_0),
                48 /* terrane-site: src/main.trn:129:26-129:39 */,
            )
        };
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok(witness::into_widget(__terrane_conversion_input_0)) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-invocation-scoped-witness",
                                    "witness::into_widget",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),
            49 /* terrane-site: src/main.trn:129:12-129:40 */,
        )
    };
}
#[derive(Clone)]
pub struct DemoApplication {}
impl DemoApplication {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn title(&self) -> String {
        return String::from("ui");
    }
}
impl ApplicationProtocol for DemoApplication {
    fn clone_box(&self) -> Box<dyn ApplicationProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn ApplicationProtocol> {
        Box::new(self.clone())
    }
    fn title(&self) -> String {
        DemoApplication::title(&*self)
    }
}
impl From<DemoApplication> for Application {
    fn from(value: DemoApplication) -> Self {
        Self(Box::new(value))
    }
}
impl witness::Application for DemoApplication {
    fn title(&self) -> String {
        <DemoApplication>::title(&*self)
    }
}
fn borrowed_title<'view>(title: &'view String) -> witness::BorrowedLabel<'view> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::borrowed_label(&*title)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::borrowed_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        50 /* terrane-site: src/main.trn:136:12-136:33 */,
    );
}
fn boot() -> MutableState {
    return {
        let __terrane_conversion_input_0 = String::from("ui");
        __terrane_raised(
            terrane_static_trn_4d757461626c655374617465_new(
                __terrane_conversion_input_0,
            ),
            51 /* terrane-site: src/main.trn:139:12-139:35 */,
        )
    };
}
fn update(state: &mut MutableState, message: terrane_int_support::Int) {
    if message == terrane_int_support::Int::from(1_i128) {
        {
            match &mut *state {
                __terrane_receiver => {
                    __terrane_raised(
                        std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| __terrane_receiver.mark()),
                            )
                            .map_err(|payload| crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::MutableState::mark",
                            )),
                        52 /* terrane-site: src/main.trn:143:9-143:20 */,
                    )
                }
            }
        };
    }
}
fn update_exact(state: &mut MutableState, message: i64) {
    if message == 1 {
        {
            match &mut *state {
                __terrane_receiver => {
                    __terrane_raised(
                        std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| __terrane_receiver.mark()),
                            )
                            .map_err(|payload| crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::MutableState::mark",
                            )),
                        53 /* terrane-site: src/main.trn:147:9-147:20 */,
                    )
                }
            }
        };
    }
}
fn application_view<'view>(state: &'view MutableState) -> witness::BorrowedLabel<'view> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::mutable_state_label(&*state)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-invocation-scoped-witness",
                                "witness::mutable_state_label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        54 /* terrane-site: src/main.trn:150:12-150:38 */,
    );
}
fn application_title(state: &MutableState) -> String {
    let _ = &state;
    return String::from("ui");
}
fn reset() {
    __terrane_raised(reset_trace(), 55 /* terrane-site: src/main.trn:156:5-156:17 */);
}
fn main() {
    let state: i64;
    let exact_state: String;
    let offset: i64;
    let captured: std::sync::Arc<dyn Fn(&i64) -> Label + Send + Sync>;
    let zero: i64;
    let application: DemoApplication;
    state = 40;
    exact_state = String::from("40");
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true; let
        __terrane_conversion_input_3 = std::sync::Arc::new(direct); __terrane_raised(| |
        -> Result < _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(witness::render_scoped:: < i64, String, bool >
        (&state, __terrane_conversion_input_1, __terrane_conversion_input_2, { let
        callback = __terrane_conversion_input_3; move | callback_argument_0 : &'_ i64 | {
        callback(callback_argument_0) } })) })) { Ok(result) => result ?, Err(payload) =>
        return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_scoped")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value)))
        } } (), 56 /* terrane-site: src/main.trn:161:13-161:58 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact)) })) { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-invocation-scoped-witness",
        "witness::render_exact")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (),
        57 /* terrane-site: src/main.trn:162:13-162:62 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_typed)) })) { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-invocation-scoped-witness",
        "witness::render_exact")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (),
        58 /* terrane-site: src/main.trn:163:13-163:68 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        std::sync::Arc::new(direct); __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(witness::render_default:: < i64, String, bool >
        (&state, { let callback = __terrane_conversion_input_1; move |
        callback_argument_0 : &'_ i64 | { callback(callback_argument_0) } })) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-invocation-scoped-witness",
        "witness::render_default")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (),
        59 /* terrane-site: src/main.trn:164:13-164:42 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_nested)) })) { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-invocation-scoped-witness",
        "witness::render_exact")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (),
        60 /* terrane-site: src/main.trn:165:13-165:69 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_branch)) })) { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-invocation-scoped-witness",
        "witness::render_exact")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (),
        61 /* terrane-site: src/main.trn:166:13-166:69 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_aggregate)) })) { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-invocation-scoped-witness",
        "witness::render_exact")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (),
        62 /* terrane-site: src/main.trn:167:13-167:72 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_recursive)) })) { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-invocation-scoped-witness",
        "witness::render_exact")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (),
        63 /* terrane-site: src/main.trn:168:13-168:72 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_wrapped_binding)) })) { Ok(result) => result ?, Err(payload) => return
        Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_exact")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 64 /* terrane-site: src/main.trn:169:13-169:78 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_ping)) })) { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-invocation-scoped-witness",
        "witness::render_exact")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (),
        65 /* terrane-site: src/main.trn:170:13-170:67 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_outer_group)) })) { Ok(result) => result ?, Err(payload) => return
        Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_exact")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 66 /* terrane-site: src/main.trn:171:13-171:74 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_forwarded_binding)) })) { Ok(result) => result ?, Err(payload) => return
        Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_exact")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 67 /* terrane-site: src/main.trn:172:13-172:80 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_bound_wrapped)) })) { Ok(result) => result ?, Err(payload) => return
        Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_exact")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 68 /* terrane-site: src/main.trn:173:13-173:76 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_mixed_branch)) })) { Ok(result) => result ?, Err(payload) => return
        Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_exact")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 69 /* terrane-site: src/main.trn:174:13-174:75 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_helper_aggregate)) })) { Ok(result) => result ?, Err(payload) => return
        Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_exact")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 70 /* terrane-site: src/main.trn:175:13-175:79 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_protected_aggregate)) })) { Ok(result) => result ?, Err(payload) => return
        Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_exact")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 71 /* terrane-site: src/main.trn:176:13-176:82 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_reassign_helper_then_producer)) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_exact")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 72 /* terrane-site: src/main.trn:177:13-177:92 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_reassign_reverse)) })) { Ok(result) => result ?, Err(payload) => return
        Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_exact")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 73 /* terrane-site: src/main.trn:178:13-178:79 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_reassign_conditional)) })) { Ok(result) => result ?, Err(payload) => return
        Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_exact")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 74 /* terrane-site: src/main.trn:179:13-179:83 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true;
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_exact:: < String, bool >
        (&exact_state, __terrane_conversion_input_1, __terrane_conversion_input_2,
        exact_reassign_alias)) })) { Ok(result) => result ?, Err(payload) => return
        Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_exact")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 75 /* terrane-site: src/main.trn:180:13-180:77 */) })
    );
    offset = 2;
    captured = {
        let offset = offset.clone();
        std::sync::Arc::new(move |state: &i64| -> Label {
            return {
                let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                    __terrane_raised(
                        terrane_int_support::fixed_addition(state.clone(), offset),
                        76 /* terrane-site: src/main.trn:183:23-183:37 */,
                    ) as i128,
                );
                __terrane_raised(
                    label(__terrane_conversion_input_0),
                    77 /* terrane-site: src/main.trn:183:16-183:37 */,
                )
            };
        })
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true; let
        __terrane_conversion_input_3 = captured.clone(); __terrane_raised(| | -> Result <
        _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(witness::render_scoped:: < i64, String, bool >
        (&state, __terrane_conversion_input_1, __terrane_conversion_input_2, { let
        callback = __terrane_conversion_input_3; move | callback_argument_0 : &'_ i64 | {
        callback(callback_argument_0) } })) })) { Ok(result) => result ?, Err(payload) =>
        return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_scoped")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value)))
        } } (), 78 /* terrane-site: src/main.trn:184:13-184:60 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true; let
        __terrane_conversion_input_3 = std::sync::Arc::new(through_helper);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(witness::render_scoped:: < i64, String, bool >
        (&state, __terrane_conversion_input_1, __terrane_conversion_input_2, { let
        callback = __terrane_conversion_input_3; move | callback_argument_0 : &'_ i64 | {
        callback(callback_argument_0) } })) })) { Ok(result) => result ?, Err(payload) =>
        return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_scoped")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value)))
        } } (), 79 /* terrane-site: src/main.trn:185:13-185:66 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true; let
        __terrane_conversion_input_3 = std::sync::Arc::new(nested); __terrane_raised(| |
        -> Result < _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(witness::render_scoped:: < i64, String, bool >
        (&state, __terrane_conversion_input_1, __terrane_conversion_input_2, { let
        callback = __terrane_conversion_input_3; move | callback_argument_0 : &'_ i64 | {
        callback(callback_argument_0) } })) })) { Ok(result) => result ?, Err(payload) =>
        return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_scoped")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value)))
        } } (), 80 /* terrane-site: src/main.trn:186:13-186:58 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true; let
        __terrane_conversion_input_3 = std::sync::Arc::new(branch); __terrane_raised(| |
        -> Result < _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(witness::render_scoped:: < i64, String, bool >
        (&state, __terrane_conversion_input_1, __terrane_conversion_input_2, { let
        callback = __terrane_conversion_input_3; move | callback_argument_0 : &'_ i64 | {
        callback(callback_argument_0) } })) })) { Ok(result) => result ?, Err(payload) =>
        return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_scoped")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value)))
        } } (), 81 /* terrane-site: src/main.trn:187:13-187:58 */) })
    );
    zero = 0;
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true; let
        __terrane_conversion_input_3 = std::sync::Arc::new(branch); __terrane_raised(| |
        -> Result < _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(witness::render_scoped:: < i64, String, bool >
        (&zero, __terrane_conversion_input_1, __terrane_conversion_input_2, { let
        callback = __terrane_conversion_input_3; move | callback_argument_0 : &'_ i64 | {
        callback(callback_argument_0) } })) })) { Ok(result) => result ?, Err(payload) =>
        return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_scoped")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value)))
        } } (), 82 /* terrane-site: src/main.trn:189:13-189:57 */) })
    );
    reset();
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        String::from("message"); let __terrane_conversion_input_2 = true; let
        __terrane_conversion_input_3 = std::sync::Arc::new(aggregate); __terrane_raised(|
        | -> Result < _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(witness::render_scoped:: < i64, String, bool >
        (&state, __terrane_conversion_input_1, __terrane_conversion_input_2, { let
        callback = __terrane_conversion_input_3; move | callback_argument_0 : &'_ i64 | {
        callback(callback_argument_0) } })) })) { Ok(result) => result ?, Err(payload) =>
        return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::render_scoped")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value)))
        } } (), 83 /* terrane-site: src/main.trn:191:13-191:61 */) })
    );
    application = DemoApplication::terrane_construct();
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        application; let __terrane_conversion_input_1 = borrowed_title;
        __terrane_raised(launch(__terrane_conversion_input_0,
        __terrane_conversion_input_1), 84 /* terrane-site: src/main.trn:193:13-193:48 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(witness::run_application:: < witness::MutableState,
        _, _, _, _ > (boot, { let callback = update; move | callback_argument_0 : &mut
        witness::MutableState, callback_argument_1 : i64 | {
        callback(callback_argument_0,
        terrane_int_support::Int::from(i128::from(callback_argument_1))) } },
        application_view, application_title)) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-invocation-scoped-witness", "witness::run_application")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value)))
        } } (), 85 /* terrane-site: src/main.trn:194:13-194:79 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(witness::run_application:: < witness::MutableState,
        _, _, _, _ > (boot, update_exact, application_view, application_title)) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-invocation-scoped-witness",
        "witness::run_application")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (),
        86 /* terrane-site: src/main.trn:195:13-195:116 */))
    );
}
