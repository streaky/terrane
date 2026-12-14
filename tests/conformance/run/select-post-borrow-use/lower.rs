// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: select-post-borrow-use
#[derive(Clone)]
pub struct Accumulator {
    pub total: terrane_int_support::Int,
}
impl Accumulator {
    pub fn terrane_construct() -> Self {
        Self {
            total: terrane_int_support::Int::from(0_i128),
        }
    }
    pub async fn add(
        &mut self,
        delta: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        {
            let __terrane_value: terrane_int_support::Int = &self.total.clone() + &delta;
            self.total = __terrane_value;
        }
        return self.total.clone();
    }
    pub async fn __terrane_shared_async_add(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        delta: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        {
            let __terrane_value: terrane_int_support::Int = &{
                let __terrane_snapshot = __terrane_shared_handle
                    .lock()
                    .expect("shared async receiver lock poisoned")
                    .total
                    .clone();
                __terrane_snapshot
            } + &delta;
            __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned")
                .total = __terrane_value;
        }
        return {
            let __terrane_snapshot = __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned")
                .total
                .clone();
            __terrane_snapshot
        };
    }
}
#[derive(Clone)]
pub struct Reader {
    pub total: terrane_int_support::Int,
}
impl Reader {
    pub fn terrane_construct() -> Self {
        Self {
            total: terrane_int_support::Int::from(5_i128),
        }
    }
    pub async fn peek(
        &self,
        delta: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        return &self.total.clone() + &delta;
    }
    pub async fn __terrane_shared_async_peek(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        delta: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        return &{
            let __terrane_snapshot = __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned")
                .total
                .clone();
            __terrane_snapshot
        } + &delta;
    }
}
async fn text() -> String {
    return String::from("text");
}
fn main() {
    __terrane_run(async move {
        let mut acc: Accumulator;
        let first: terrane_int_support::Int;
        let mut ignored: String;
        let mut r: Reader;
        let peeked: terrane_int_support::Int;
        let mut __terrane_select_cursor_368 = 0usize;
        let mut __terrane_select_cursor_562 = 0usize;
        acc = Accumulator::terrane_construct();
        {
            let mut __terrane_select_guard_368 = __terrane_finally_guard();
            let __terrane_select_control_368_0 = __terrane_select_control();
            let mut __terrane_select_future_368_0 = std::pin::pin!(
                __terrane_select_operation(__terrane_select_control_368_0.clone(), { let
                __terrane_shared_argument_0 = terrane_int_support::Int::from(1_i128); let
                __terrane_shared_argument_1 = __terrane_shared_argument_0; acc
                .add(__terrane_shared_argument_1) })
            );
            let mut __terrane_select_result_368_0 = None;
            let __terrane_select_control_368_1 = __terrane_select_control();
            let mut __terrane_select_future_368_1 = std::pin::pin!(
                __terrane_select_operation(__terrane_select_control_368_1.clone(),
                text())
            );
            let mut __terrane_select_result_368_1 = None;
            let __terrane_select_winner_368 = std::future::poll_fn(|
                    __terrane_select_context|
                {
                    if __terrane_cancellation_is_requested() {
                        return std::task::Poll::Ready(usize::MAX);
                    }
                    for __terrane_select_offset in 0..2usize {
                        let __terrane_select_candidate = (__terrane_select_cursor_368
                            + __terrane_select_offset) % 2usize;
                        match __terrane_select_candidate {
                            0 => {
                                match Future::poll(
                                    __terrane_select_future_368_0.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_368_0 = Some(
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
                                    __terrane_select_future_368_1.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_368_1 = Some(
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
            if __terrane_select_winner_368 == usize::MAX {
                __terrane_select_control_368_1.request_cancel();
                __terrane_select_control_368_0.request_cancel();
                let _ = __terrane_select_future_368_1.as_mut().await;
                let _ = __terrane_select_future_368_0.as_mut().await;
                __terrane_wait_projected_cleanups().await;
                __terrane_select_guard_368.finish();
                __terrane_finish_cancelled_select(__terrane_select_guard_368).await;
            }
            __terrane_select_cursor_368 = (__terrane_select_winner_368 + 1usize)
                % 2usize;
            match __terrane_select_winner_368 {
                0 => {
                    __terrane_select_control_368_1.request_cancel();
                    let _ = __terrane_select_future_368_1.as_mut().await;
                }
                1 => {
                    __terrane_select_control_368_0.request_cancel();
                    let _ = __terrane_select_future_368_0.as_mut().await;
                }
                _ => unreachable!("selected winner is within the case count"),
            }
            __terrane_wait_projected_cleanups().await;
            __terrane_select_guard_368.finish();
            match __terrane_select_winner_368 {
                0 => {
                    first = __terrane_select_result_368_0
                        .take()
                        .expect("selected case owns its ready result");
                    println!("{}", terrane_scalar_support::scalar_text(&first));
                }
                1 => {
                    ignored = __terrane_select_result_368_1
                        .take()
                        .expect("selected case owns its ready result");
                    println!("{}", terrane_scalar_support::scalar_text(&ignored));
                }
                _ => unreachable!("selected winner is within the case count"),
            }
        }
        println!("{}", terrane_scalar_support::scalar_text(&acc.total));
        {
            let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                9_i128,
            );
            acc.total = __terrane_value;
        }
        println!("{}", terrane_scalar_support::scalar_text(&acc.total));
        r = Reader::terrane_construct();
        {
            let mut __terrane_select_guard_562 = __terrane_finally_guard();
            let __terrane_select_control_562_0 = __terrane_select_control();
            let mut __terrane_select_future_562_0 = std::pin::pin!(
                __terrane_select_operation(__terrane_select_control_562_0.clone(), { let
                __terrane_shared_argument_0 = terrane_int_support::Int::from(1_i128); let
                __terrane_shared_argument_1 = __terrane_shared_argument_0; r
                .peek(__terrane_shared_argument_1) })
            );
            let mut __terrane_select_result_562_0 = None;
            let __terrane_select_control_562_1 = __terrane_select_control();
            let mut __terrane_select_future_562_1 = std::pin::pin!(
                __terrane_select_operation(__terrane_select_control_562_1.clone(),
                text())
            );
            let mut __terrane_select_result_562_1 = None;
            let __terrane_select_winner_562 = std::future::poll_fn(|
                    __terrane_select_context|
                {
                    if __terrane_cancellation_is_requested() {
                        return std::task::Poll::Ready(usize::MAX);
                    }
                    for __terrane_select_offset in 0..2usize {
                        let __terrane_select_candidate = (__terrane_select_cursor_562
                            + __terrane_select_offset) % 2usize;
                        match __terrane_select_candidate {
                            0 => {
                                match Future::poll(
                                    __terrane_select_future_562_0.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_562_0 = Some(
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
                                    __terrane_select_future_562_1.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_562_1 = Some(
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
            if __terrane_select_winner_562 == usize::MAX {
                __terrane_select_control_562_1.request_cancel();
                __terrane_select_control_562_0.request_cancel();
                let _ = __terrane_select_future_562_1.as_mut().await;
                let _ = __terrane_select_future_562_0.as_mut().await;
                __terrane_wait_projected_cleanups().await;
                __terrane_select_guard_562.finish();
                __terrane_finish_cancelled_select(__terrane_select_guard_562).await;
            }
            __terrane_select_cursor_562 = (__terrane_select_winner_562 + 1usize)
                % 2usize;
            match __terrane_select_winner_562 {
                0 => {
                    __terrane_select_control_562_1.request_cancel();
                    let _ = __terrane_select_future_562_1.as_mut().await;
                }
                1 => {
                    __terrane_select_control_562_0.request_cancel();
                    let _ = __terrane_select_future_562_0.as_mut().await;
                }
                _ => unreachable!("selected winner is within the case count"),
            }
            __terrane_wait_projected_cleanups().await;
            __terrane_select_guard_562.finish();
            match __terrane_select_winner_562 {
                0 => {
                    peeked = __terrane_select_result_562_0
                        .take()
                        .expect("selected case owns its ready result");
                    println!("{}", terrane_scalar_support::scalar_text(&peeked));
                }
                1 => {
                    ignored = __terrane_select_result_562_1
                        .take()
                        .expect("selected case owns its ready result");
                    println!("{}", terrane_scalar_support::scalar_text(&ignored));
                }
                _ => unreachable!("selected winner is within the case count"),
            }
        }
        {
            let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                8_i128,
            );
            r.total = __terrane_value;
        }
        println!("{}", terrane_scalar_support::scalar_text(&r.total));
    });
}
