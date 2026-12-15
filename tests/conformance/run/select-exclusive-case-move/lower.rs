// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: select-exclusive-case-move
async fn one() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(1_i128);
}
async fn two() -> String {
    return String::from("two");
}
fn main() {
    __terrane_run(async move {
        let pending;
        let value: terrane_int_support::Int;
        let text: String;
        let mut __terrane_select_cursor_157 = 0usize;
        pending = one();
        {
            let __terrane_select_draining_157 = std::sync::atomic::AtomicBool::new(
                false,
            );
            let mut __terrane_select_future_157_0 = std::pin::pin!(
                __terrane_select_operation(&__terrane_select_draining_157, one())
            );
            let mut __terrane_select_result_157_0 = None;
            let mut __terrane_select_future_157_1 = std::pin::pin!(
                __terrane_select_operation(&__terrane_select_draining_157, two())
            );
            let mut __terrane_select_result_157_1 = None;
            let __terrane_select_winner_157 = std::future::poll_fn(|
                    __terrane_select_context|
                {
                    for __terrane_select_offset in 0..2usize {
                        let __terrane_select_candidate = (__terrane_select_cursor_157
                            + __terrane_select_offset) % 2usize;
                        match __terrane_select_candidate {
                            0 => {
                                match Future::poll(
                                    __terrane_select_future_157_0.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_157_0 = Some(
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
                                    __terrane_select_future_157_1.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_157_1 = Some(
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
            __terrane_select_cursor_157 = (__terrane_select_winner_157 + 1usize)
                % 2usize;
            __terrane_select_draining_157
                .store(true, std::sync::atomic::Ordering::Relaxed);
            if __terrane_select_winner_157 != 1 {
                let _ = __terrane_select_future_157_1.as_mut().await;
            }
            if __terrane_select_winner_157 != 0 {
                let _ = __terrane_select_future_157_0.as_mut().await;
            }
            match __terrane_select_winner_157 {
                0 => {
                    value = __terrane_select_result_157_0
                        .take()
                        .expect("selected case owns its ready result");
                    println!(
                        "{}{}", terrane_scalar_support::scalar_text(&value),
                        terrane_scalar_support::scalar_text(&__terrane_await(pending).
                        await)
                    );
                }
                1 => {
                    text = __terrane_select_result_157_1
                        .take()
                        .expect("selected case owns its ready result");
                    println!(
                        "{}{}", terrane_scalar_support::scalar_text(&text),
                        terrane_scalar_support::scalar_text(&__terrane_await(pending).
                        await)
                    );
                }
                _ => unreachable!("selected winner is within the case count"),
            }
        }
    });
}
