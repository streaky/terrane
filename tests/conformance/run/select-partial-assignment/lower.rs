// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: select-partial-assignment
async fn first() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(1_i128);
}
async fn second() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(2_i128);
}
fn main() {
    __terrane_run(async move {
        let mut selected: Option<terrane_int_support::Int> = None;
        let mut __terrane_select_cursor_152 = 0usize;
        {
            let __terrane_select_draining_152 = std::sync::atomic::AtomicBool::new(
                false,
            );
            let mut __terrane_select_future_152_0 = std::pin::pin!(
                __terrane_select_operation(&__terrane_select_draining_152, first())
            );
            let mut __terrane_select_result_152_0 = None;
            let mut __terrane_select_future_152_1 = std::pin::pin!(
                __terrane_select_operation(&__terrane_select_draining_152, second())
            );
            let mut __terrane_select_result_152_1 = None;
            let __terrane_select_winner_152 = std::future::poll_fn(|
                    __terrane_select_context|
                {
                    for __terrane_select_offset in 0..2usize {
                        let __terrane_select_candidate = (__terrane_select_cursor_152
                            + __terrane_select_offset) % 2usize;
                        match __terrane_select_candidate {
                            0 => {
                                match Future::poll(
                                    __terrane_select_future_152_0.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_152_0 = Some(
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
                                    __terrane_select_future_152_1.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_152_1 = Some(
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
            __terrane_select_cursor_152 = (__terrane_select_winner_152 + 1usize)
                % 2usize;
            __terrane_select_draining_152
                .store(true, std::sync::atomic::Ordering::Relaxed);
            if __terrane_select_winner_152 != 1 {
                let _ = __terrane_select_future_152_1.as_mut().await;
            }
            if __terrane_select_winner_152 != 0 {
                let _ = __terrane_select_future_152_0.as_mut().await;
            }
            match __terrane_select_winner_152 {
                0 => {
                    let _ = __terrane_select_result_152_0
                        .take()
                        .expect("selected case owns its ready result");
                    let _ = selected.insert(terrane_int_support::Int::from(1_i128));
                }
                1 => {
                    let _ = __terrane_select_result_152_1
                        .take()
                        .expect("selected case owns its ready result");
                    println!("{}", String::from("second"));
                }
                _ => unreachable!("selected winner is within the case count"),
            }
        }
        println!(
            "{}", terrane_scalar_support::scalar_text(&selected.as_ref().unwrap_or_else(|
            | __terrane_uninitialized_binding("selected", "case.trn", 16, 10)))
        );
    });
}
