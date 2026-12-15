// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
async fn narrowed(mut value: Option<Builder>) -> Result<(), TerraneError> {
    if (&value).is_some() {
        println!(
            "{}{}", String::from("narrowed "), terrane_scalar_support::scalar_text(&{ let
            __terrane_native_input_0 = match &mut value { Some(value) => value, _ =>
            unreachable!("flow-proven storage refinement") };
            __terrane_traced_err(__terrane_await({ let __terrane_future = { let
            __terrane_call = __terrane_native_input_0.advance(); Box::pin(async move { {
            let value = __terrane_call. await; Ok:: < _, crate ::TerraneForeignError >
            (terrane_int_support::Int::from_u128(value as u128)) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 0 /* terrane-site: src/main.trn:7:36-7:50 */) } }). await, 0 /* terrane-site: src/main.trn:7:36-7:50 */) ? })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
            match &value { Some(value) => value, _ =>
            unreachable!("flow-proven storage refinement") };
            __terrane_traced_err(__terrane_await({ let __terrane_future = { let
            __terrane_call = __terrane_native_input_0.serve(); Box::pin(async move {
            match __terrane_call. await { Ok(value) =>
            Ok(terrane_int_support::Int::from_u128(value as u128)), Err(error) =>
            Err(crate ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
            ::TERRANE_DEPENDENCY_ERROR,
            format!("Rust dependency `{}` member `{}` failed: {error}",
            "terrane-borrowed-future-witness",
            "terrane_borrowed_future_witness::Builder::serve"), crate
            ::TERRANE_NO_SITE))) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 1 /* terrane-site: src/main.trn:8:22-8:34 */) } }). await, 1 /* terrane-site: src/main.trn:8:22-8:34 */) ? })
        );
    }
    Ok(())
}
fn main() {
    __terrane_run(async move {
        let mut counter: Builder;
        let gate: TerraneChannelPair<terrane_int_support::Int>;
        let result: terrane_int_support::Int;
        let mut local: Option<Builder> = None;
        let mut __terrane_select_cursor_372 = 0usize;
        counter = __terrane_raised(
            terrane_static_trn_4275696c646572_new(),
            2 /* terrane-site: src/main.trn:11:15-11:28 */,
        );
        gate = TerraneChannelPair::new(
            terrane_collection_support::index_from_int(
                    &terrane_int_support::Int::from(0_i128),
                )
                .expect("semantic channel capacity"),
            TerraneChannelOverflow::Block,
        );
        {
            let mut __terrane_select_guard_372 = __terrane_finally_guard();
            let __terrane_select_draining_372 = std::sync::atomic::AtomicBool::new(
                false,
            );
            let mut __terrane_select_cleanup_error_372: Option<TerraneError> = None;
            let mut __terrane_select_future_372_0 = std::pin::pin!(
                __terrane_select_operation(&__terrane_select_draining_372, { let
                __terrane_native_future_receiver = &mut counter; async move { let
                __terrane_future = { let __terrane_call =
                __terrane_native_future_receiver.advance(); Box::pin(async move { { let
                value = __terrane_call. await; Ok:: < _, crate ::TerraneForeignError >
                (terrane_int_support::Int::from_u128(value as u128)) } }) };
                __terrane_raised_err(__terrane_future. await, 3 /* terrane-site: src/main.trn:14:30-14:46 */) } })
            );
            let mut __terrane_select_result_372_0 = None;
            let mut __terrane_select_future_372_1 = std::pin::pin!(
                __terrane_select_operation(&__terrane_select_draining_372, gate.receiver
                .receive())
            );
            let mut __terrane_select_result_372_1 = None;
            let __terrane_select_winner_372 = std::future::poll_fn(|
                    __terrane_select_context|
                {
                    if __terrane_cancellation_is_requested() {
                        return std::task::Poll::Ready(usize::MAX);
                    }
                    for __terrane_select_offset in 0..2usize {
                        let __terrane_select_candidate = (__terrane_select_cursor_372
                            + __terrane_select_offset) % 2usize;
                        match __terrane_select_candidate {
                            0 => {
                                match Future::poll(
                                    __terrane_select_future_372_0.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_372_0 = Some(
                                            __terrane_select_value,
                                        );
                                        return std::task::Poll::Ready(0usize);
                                    }
                                    std::task::Poll::Ready(None) => {
                                        unreachable!(
                                            "case cancellation starts only after winner selection"
                                        )
                                    }
                                    std::task::Poll::Pending => {}
                                }
                            }
                            1 => {
                                match Future::poll(
                                    __terrane_select_future_372_1.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_372_1 = Some(
                                            __terrane_select_value,
                                        );
                                        return std::task::Poll::Ready(1usize);
                                    }
                                    std::task::Poll::Ready(None) => {
                                        unreachable!(
                                            "case cancellation starts only after winner selection"
                                        )
                                    }
                                    std::task::Poll::Pending => {}
                                }
                            }
                            _ => {
                                unreachable!("select candidate is within the case count")
                            }
                        }
                    }
                    std::task::Poll::Pending
                })
                .await;
            if __terrane_select_winner_372 != usize::MAX {
                __terrane_select_cursor_372 = (__terrane_select_winner_372 + 1usize)
                    % 2usize;
            }
            __terrane_select_draining_372
                .store(true, std::sync::atomic::Ordering::Relaxed);
            if __terrane_select_winner_372 != 1 {
                let _ = __terrane_select_future_372_1.as_mut().await;
            }
            if __terrane_select_winner_372 != 0 {
                if let Some(Err(__terrane_select_error)) = __terrane_select_future_372_0
                    .as_mut()
                    .await
                {
                    __terrane_select_cleanup_error_372 = Some(
                        __terrane_trace_error(
                            __terrane_select_error,
                            4 /* terrane-site: src/main.trn:14:29-14:47 */,
                        ),
                    );
                }
            }
            __terrane_select_guard_372.finish();
            if let Some(__terrane_select_cleanup_error) = __terrane_select_cleanup_error_372
                .take()
            {
                __terrane_uncaught(__terrane_select_cleanup_error);
            }
            if __terrane_select_winner_372 == usize::MAX {
                std::future::pending::<()>().await;
            }
            match __terrane_select_winner_372 {
                0 => {
                    result = __terrane_traced(
                        __terrane_select_result_372_0
                            .take()
                            .expect("selected case owns its ready result"),
                        4 /* terrane-site: src/main.trn:14:29-14:47 */,
                    );
                    println!("{}", terrane_scalar_support::scalar_text(&result));
                }
                1 => {
                    let _ = __terrane_select_result_372_1
                        .take()
                        .expect("selected case owns its ready result");
                    println!("{}", String::from("unexpected receive"));
                }
                _ => unreachable!("selected winner is within the case count"),
            }
        }
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
            &counter; __terrane_traced(__terrane_await({ let __terrane_future = { let
            __terrane_call = __terrane_native_input_0.serve(); Box::pin(async move {
            match __terrane_call. await { Ok(value) =>
            Ok(terrane_int_support::Int::from_u128(value as u128)), Err(error) =>
            Err(crate ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
            ::TERRANE_DEPENDENCY_ERROR,
            format!("Rust dependency `{}` member `{}` failed: {error}",
            "terrane-borrowed-future-witness",
            "terrane_borrowed_future_witness::Builder::serve"), crate
            ::TERRANE_NO_SITE))) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 5 /* terrane-site: src/main.trn:18:18-18:32 */) } }). await, 5 /* terrane-site: src/main.trn:18:18-18:32 */) })
        );
        let mut __terrane_finally_guard_0 = __terrane_finally_guard();
        let __terrane_maybe_completion_0: Option<TerraneCompletion<()>> = __terrane_cancel_operation(
                &__terrane_finally_guard_0,
                async {
                    let __terrane_try_0: TerraneCompletion<()> = async {
                        let _ = local
                            .insert(
                                __terrane_raised_completion!(
                                    terrane_static_trn_4275696c646572_new(),
                                    6 /* terrane-site: src/main.trn:20:17-20:30 */
                                ),
                            );
                        println!(
                            "{}{}", String::from("protected "),
                            terrane_scalar_support::scalar_text(&{ let
                            __terrane_native_input_0 = local.as_mut()
                            .expect("flow-proven available binding");
                            __terrane_traced_completion!(__terrane_await({ let
                            __terrane_future = { let __terrane_call =
                            __terrane_native_input_0.advance(); Box::pin(async move { {
                            let value = __terrane_call. await; Ok:: < _, crate
                            ::TerraneForeignError >
                            (terrane_int_support::Int::from_u128(value as u128)) } }) };
                            async move { __terrane_raised_err(__terrane_future. await,
                            7 /* terrane-site: src/main.trn:21:37-21:53 */) } }).
                            await, 7 /* terrane-site: src/main.trn:21:37-21:53 */) })
                        );
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_native_input_0 = local.as_ref()
                            .expect("flow-proven available binding");
                            __terrane_traced_completion!(__terrane_await({ let
                            __terrane_future = { let __terrane_call =
                            __terrane_native_input_0.serve(); Box::pin(async move { match
                            __terrane_call. await { Ok(value) =>
                            Ok(terrane_int_support::Int::from_u128(value as u128)),
                            Err(error) => Err(crate ::TerraneForeignError(crate
                            ::TerraneError::custom_raised(crate
                            ::TERRANE_DEPENDENCY_ERROR,
                            format!("Rust dependency `{}` member `{}` failed: {error}",
                            "terrane-borrowed-future-witness",
                            "terrane_borrowed_future_witness::Builder::serve"), crate
                            ::TERRANE_NO_SITE))) } }) }; async move {
                            __terrane_raised_err(__terrane_future. await,
                            8 /* terrane-site: src/main.trn:22:22-22:34 */) } }).
                            await, 8 /* terrane-site: src/main.trn:22:22-22:34 */) })
                        );
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&{ let
                            __terrane_native_input_0 = &mut
                            __terrane_raised_completion!(terrane_static_trn_4275696c646572_new(),
                            9 /* terrane-site: src/main.trn:23:23-23:36 */);
                            __terrane_traced_completion!(__terrane_await({ let
                            __terrane_future = { let __terrane_call =
                            __terrane_native_input_0.advance(); Box::pin(async move { {
                            let value = __terrane_call. await; Ok:: < _, crate
                            ::TerraneForeignError >
                            (terrane_int_support::Int::from_u128(value as u128)) } }) };
                            async move { __terrane_raised_err(__terrane_future. await,
                            10 /* terrane-site: src/main.trn:23:22-23:46 */) } }).
                            await, 10 /* terrane-site: src/main.trn:23:22-23:46 */) })
                        );
                        __terrane_traced_completion!(
                            __terrane_await(narrowed(Some(__terrane_raised_completion!(terrane_static_trn_4275696c646572_new(),
                            11 /* terrane-site: src/main.trn:24:26-24:39 */)))).
                            await, 12 /* terrane-site: src/main.trn:24:15-24:40 */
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
                                return TerraneCompletion::Error(__terrane_error_0);
                            }
                        }
                    }
                    TerraneCompletion::Normal
                },
            )
            .await;
        let __terrane_cancelled_0 = __terrane_maybe_completion_0.is_none();
        let mut __terrane_completion_0 = __terrane_maybe_completion_0
            .unwrap_or(TerraneCompletion::Normal);
        let __terrane_finally_0: TerraneCompletion<()> = (|| {
            println!("{}", String::from("finished"));
            TerraneCompletion::Normal
        })();
        match __terrane_finally_0 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_0 = replacement,
        }
        if __terrane_cancelled_0
            && matches!(&__terrane_completion_0, TerraneCompletion::Normal)
        {
            __terrane_finish_cancelled_finally(__terrane_finally_guard_0).await;
        }
        __terrane_finally_guard_0.finish();
        match __terrane_completion_0 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break | TerraneCompletion::Continue => {
                __terrane_generated_defect("loop control escaped a non-loop try")
            }
        }
    });
}
