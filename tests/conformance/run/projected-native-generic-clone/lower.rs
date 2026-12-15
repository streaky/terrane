// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn copy(source: &witness::CloneBox<u8>) -> witness::CloneBox<u8> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            <witness::CloneBox<
                                u8,
                            > as core::clone::Clone>::clone(&*source),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-generic-clone-witness",
                                "witness::CloneBox::clone",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        0 /* terrane-site: src/main.trn:7:12-7:25 */,
    );
}
fn main() {
    __terrane_run(async move {
        let value: u8;
        let original: witness::CloneBox<u8>;
        let copied: witness::CloneBox<u8>;
        let mut local: Option<witness::CloneBox<u8>> = None;
        let mut failure: Option<TerraneError> = None;
        value = 42;
        original = {
            let __terrane_conversion_input_0 = value;
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok(witness::make(__terrane_conversion_input_0)) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-generic-clone-witness",
                                        "witness::make",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                1 /* terrane-site: src/main.trn:11:34-11:56 */,
            )
        };
        copied = copy(&original);
        println!("{}", terrane_scalar_support::scalar_text(&copied.value));
        let __terrane_completion_0: TerraneCompletion<()> = async {
            let __terrane_try_0: TerraneCompletion<()> = async {
                let _ = local
                    .insert({
                        let __terrane_conversion_input_0 = value;
                        __terrane_raised_completion!(
                            | | -> Result < _, crate ::TerraneForeignError > { { let
                            value = match
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                            Result < _, crate ::TerraneForeignError > {
                            Ok(witness::make(__terrane_conversion_input_0)) })) {
                            Ok(result) => result ?, Err(payload) => return Err(crate
                            ::__terrane_dependency_panic(payload,
                            "terrane-generic-clone-witness", "witness::make")) }; Ok:: <
                            _, crate ::TerraneForeignError > (value) } } (),
                            2 /* terrane-site: src/main.trn:15:35-15:57 */
                        )
                    });
                println!(
                    "{}",
                    terrane_scalar_support::scalar_text(&__terrane_traced_completion!(__terrane_await({
                    let __terrane_native_input_0 = &local.as_ref()
                    .expect("flow-proven available binding"); let
                    __terrane_shared_argument_0 = true; { let __terrane_future = { let
                    __terrane_call = crate ::__terrane_dependency_unwind(| |
                    __terrane_native_input_0.read(__terrane_shared_argument_0));
                    Box::pin(async move { match crate
                    ::__terrane_dependency_await_unwind(__terrane_call,
                    std::convert::identity). await .map_err(| payload | crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-generic-clone-witness", "witness::CloneBox::read")) ? {
                    Ok(value) => Ok(value), Err(error) => Err(crate
                    ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
                    ::TERRANE_DEPENDENCY_ERROR,
                    format!("Rust dependency `{}` member `{}` failed: {error}",
                    "terrane-generic-clone-witness", "witness::CloneBox::read"), crate
                    ::TERRANE_NO_SITE))) } }) }; async move {
                    __terrane_raised_err(__terrane_future. await, 3 /* terrane-site: src/main.trn:16:22-16:48 */) } } }). await, 3 /* terrane-site: src/main.trn:16:22-16:48 */))
                );
                TerraneCompletion::Normal
            }
                .await;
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
                        println!("{}", String::from("unexpected native failure"));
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
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break | TerraneCompletion::Continue => {
                __terrane_generated_defect("loop control escaped a non-loop try")
            }
        }
        let __terrane_completion_1: TerraneCompletion<()> = (|| {
            let __terrane_try_1: TerraneCompletion<()> = (|| {
                {
                    let __terrane_conversion_input_0 = true;
                    __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { match match
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                        Result < _, crate ::TerraneForeignError > { Ok((&original)
                        .reject(__terrane_conversion_input_0)) })) { Ok(result) => result
                        ?, Err(payload) => return Err(crate
                        ::__terrane_dependency_panic(payload,
                        "terrane-generic-clone-witness", "witness::CloneBox::reject")) }
                        { Ok(value) => Ok(value), Err(error) => Err(crate
                        ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
                        ::TERRANE_DEPENDENCY_ERROR,
                        format!("Rust dependency `{}` member `{}` failed: {error}",
                        "terrane-generic-clone-witness", "witness::CloneBox::reject"),
                        crate ::TERRANE_NO_SITE))) } } (), 4 /* terrane-site: src/main.trn:20:9-20:40 */
                    )
                };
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
                            == TerraneErrorKind::Custom(DescriptorId(0))
                    {
                        __terrane_handled_1 = true;
                        let _ = failure.insert(__terrane_error_1.clone());
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_error_text_0 = failure.as_ref()
                            .expect("flow-proven available binding").message(); let
                            __terrane_string_argument_0 = "CloneBox::reject";
                            __terrane_error_text_0.contains(std::convert::AsRef:: < str >
                            ::as_ref(&__terrane_string_argument_0)) })
                        );
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_error_text_1 = failure.as_ref()
                            .expect("flow-proven available binding").message(); let
                            __terrane_string_argument_0 = "<"; __terrane_error_text_1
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
        match __terrane_completion_1 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break | TerraneCompletion::Continue => {
                __terrane_generated_defect("loop control escaped a non-loop try")
            }
        }
    });
}
