// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    let address: Address;
    let mut envelope: witness::Envelope<witness::Address>;
    let text: witness::Envelope<String>;
    let frame: witness::Frame<witness::Address>;
    let restored: Address;
    let pair: witness::Pair<String, witness::Address>;
    let maybe: witness::Maybe<witness::Address>;
    let printable: witness::Printable<String>;
    let raw: String;
    let seed: i64;
    let mut numeric: witness::Envelope<i64>;
    let flag: witness::Envelope<bool>;
    let explicit: witness::Envelope<witness::Address>;
    let selected: witness::Frame<witness::Address>;
    address = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(8080_i128);
        let __terrane_checked_native_input_0 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                Ok(
                    terrane_int_support::coerce::<i64>(&__terrane_conversion_input_0)
                        .map_err(|error| crate::TerraneForeignError(
                            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                        ))?,
                )
            }(),
            0 /* terrane-site: src/main.trn:7:40-7:44 */,
        );
        witness::Address {
            port: __terrane_checked_native_input_0,
        }
    };
    envelope = {
        let __terrane_conversion_input_0 = address.clone();
        witness::Envelope::<witness::Address> {
            payload: __terrane_conversion_input_0,
        }
    };
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(address_port(&envelope),
        1 /* terrane-site: src/main.trn:9:13-9:35 */))
    );
    println!("{}", terrane_scalar_support::scalar_text(&envelope.payload.port));
    {
        let __terrane_value: witness::Address = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(8081_i128);
            let __terrane_checked_native_input_0 = __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    Ok(
                        terrane_int_support::coerce::<i64>(&__terrane_conversion_input_0)
                            .map_err(|error| crate::TerraneForeignError(
                                crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                            ))?,
                    )
                }(),
                2 /* terrane-site: src/main.trn:11:49-11:53 */,
            );
            witness::Address {
                port: __terrane_checked_native_input_0,
            }
        };
        envelope.payload = __terrane_value;
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(address_port(&envelope),
        3 /* terrane-site: src/main.trn:12:13-12:35 */))
    );
    text = {
        let __terrane_conversion_input_0 = String::from("hello");
        witness::Envelope::<String> {
            payload: __terrane_conversion_input_0,
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(text_length(&text),
        4 /* terrane-site: src/main.trn:14:13-14:30 */))
    );
    frame = {
        let __terrane_conversion_input_0 = address.clone();
        witness::Frame::<witness::Address> {
            0: __terrane_conversion_input_0,
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(frame_port(&frame),
        5 /* terrane-site: src/main.trn:16:13-16:30 */))
    );
    restored = {
        let __terrane_conversion_input_0 = envelope;
        __terrane_raised(
            into_address(__terrane_conversion_input_0),
            6 /* terrane-site: src/main.trn:17:16-17:43 */,
        )
    };
    println!("{}", terrane_scalar_support::scalar_text(&restored.port));
    pair = {
        let __terrane_conversion_input_1 = address.clone();
        let __terrane_conversion_input_0 = String::from("selected");
        witness::Pair::<String, witness::Address> {
            first: __terrane_conversion_input_0,
            second: __terrane_conversion_input_1,
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(pair_summary(&pair),
        7 /* terrane-site: src/main.trn:20:13-20:31 */))
    );
    maybe = {
        let __terrane_conversion_input_0 = String::from("optional");
        let __terrane_conversion_input_1 = address.clone();
        witness::Maybe::<witness::Address> {
            label: __terrane_conversion_input_0,
            payload: Some(__terrane_conversion_input_1),
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(maybe_port(&maybe),
        8 /* terrane-site: src/main.trn:22:13-22:30 */))
    );
    printable = {
        let __terrane_conversion_input_0 = String::from("display");
        witness::Printable::<String> {
            payload: __terrane_conversion_input_0,
        }
    };
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(printable_text(&printable),
        9 /* terrane-site: src/main.trn:24:13-24:38 */))
    );
    raw = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(text.into_payload()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-constructor-selected-witness",
                                "witness::Envelope::into_payload",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        10 /* terrane-site: src/main.trn:25:11-25:29 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&raw));
    seed = 41;
    numeric = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(seed as i128);
        let __terrane_checked_native_input_0 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                Ok(
                    terrane_int_support::coerce::<i64>(&__terrane_conversion_input_0)
                        .map_err(|error| crate::TerraneForeignError(
                            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                        ))?,
                )
            }(),
            11 /* terrane-site: src/main.trn:28:44-28:48 */,
        );
        witness::Envelope::<i64> {
            payload: __terrane_checked_native_input_0,
        }
    };
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&(terrane_int_support::Int::from(i128::from(*
        &numeric.payload)) + terrane_int_support::Int::from(1_i128)))
    );
    {
        let __terrane_value: i64 = __terrane_raised(
            {
                let __terrane_field_value: terrane_int_support::Int = terrane_int_support::Int::from(
                    i128::from(*&numeric.payload),
                ) + terrane_int_support::Int::from(2_i128);
                || -> Result<_, crate::TerraneForeignError> {
                    Ok(
                        terrane_int_support::coerce::<i64>(&__terrane_field_value)
                            .map_err(|error| crate::TerraneForeignError(
                                crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                            ))?,
                    )
                }()
            },
            12 /* terrane-site: src/main.trn:30:5-30:42 */,
        );
        numeric.payload = __terrane_value;
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&(terrane_int_support::Int::from(i128::from(*
        &numeric.payload)) + terrane_int_support::Int::from(1_i128)))
    );
    flag = {
        let __terrane_conversion_input_0 = true;
        witness::Envelope::<bool> {
            payload: __terrane_conversion_input_0,
        }
    };
    println!("{}", terrane_scalar_support::scalar_text(&flag.payload));
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            {
                let __terrane_value: i64 = __terrane_raised_completion!(
                    { let __terrane_field_value : terrane_int_support::Int =
                    terrane_int_support::Int::from(9223372036854775808_i128); | | ->
                    Result < _, crate ::TerraneForeignError > {
                    Ok(terrane_int_support::coerce:: < i64 > (&__terrane_field_value)
                    .map_err(| error | crate ::TerraneForeignError(crate
                    ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?) } () },
                    13 /* terrane-site: src/main.trn:35:9-35:46 */
                );
                numeric.payload = __terrane_value;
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
                    && __terrane_error_0.kind
                        == TerraneErrorKind::IntegerConversionOverflow
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("native range rejected"));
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
    println!("{}", terrane_scalar_support::scalar_text(&numeric.payload));
    explicit = {
        let __terrane_conversion_input_0 = address.clone();
        witness::Envelope::<witness::Address> {
            payload: __terrane_conversion_input_0,
        }
    };
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(address_port(&explicit),
        14 /* terrane-site: src/main.trn:40:13-40:35 */))
    );
    selected = {
        let __terrane_conversion_input_0 = address;
        witness::Frame::<witness::Address> {
            0: __terrane_conversion_input_0,
        }
    };
    println!("{}", terrane_scalar_support::scalar_text(&selected.0.port));
}
