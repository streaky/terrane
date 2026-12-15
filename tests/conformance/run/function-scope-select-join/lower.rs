// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: function-scope-select-join
#[allow(dead_code)]
#[derive(Clone)]
enum TerraneUnionF0S184 {
    Arm0(terrane_int_support::Int),
    Arm1(String),
}
impl terrane_scalar_support::ScalarDisplay for TerraneUnionF0S184 {
    fn write_scalar(&self, output: &mut String) {
        match self {
            Self::Arm0(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
            Self::Arm1(value) => {
                terrane_scalar_support::ScalarDisplay::write_scalar(value, output)
            }
        }
    }
}
async fn integer_result() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(3_i128);
}
async fn string_result() -> String {
    return String::from("cat");
}
fn main() {
    __terrane_run(async move {
        let result: TerraneUnionF0S184;
        let mut __terrane_select_cursor_164 = 0usize;
        {
            let __terrane_select_draining_164 = std::sync::atomic::AtomicBool::new(
                false,
            );
            let mut __terrane_select_future_164_0 = std::pin::pin!(
                __terrane_select_operation(&__terrane_select_draining_164,
                integer_result())
            );
            let mut __terrane_select_result_164_0 = None;
            let mut __terrane_select_future_164_1 = std::pin::pin!(
                __terrane_select_operation(&__terrane_select_draining_164,
                string_result())
            );
            let mut __terrane_select_result_164_1 = None;
            let __terrane_select_winner_164 = std::future::poll_fn(|
                    __terrane_select_context|
                {
                    for __terrane_select_offset in 0..2usize {
                        let __terrane_select_candidate = (__terrane_select_cursor_164
                            + __terrane_select_offset) % 2usize;
                        match __terrane_select_candidate {
                            0 => {
                                match Future::poll(
                                    __terrane_select_future_164_0.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_164_0 = Some(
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
                                    __terrane_select_future_164_1.as_mut(),
                                    __terrane_select_context,
                                ) {
                                    std::task::Poll::Ready(Some(__terrane_select_value)) => {
                                        __terrane_select_result_164_1 = Some(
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
            __terrane_select_cursor_164 = (__terrane_select_winner_164 + 1usize)
                % 2usize;
            __terrane_select_draining_164
                .store(true, std::sync::atomic::Ordering::Relaxed);
            if __terrane_select_winner_164 != 1 {
                let _ = __terrane_select_future_164_1.as_mut().await;
            }
            if __terrane_select_winner_164 != 0 {
                let _ = __terrane_select_future_164_0.as_mut().await;
            }
            match __terrane_select_winner_164 {
                0 => {
                    result = TerraneUnionF0S184::Arm0(
                        __terrane_select_result_164_0
                            .take()
                            .expect("selected case owns its ready result"),
                    );
                    println!("{}", String::from("integer"));
                }
                1 => {
                    result = TerraneUnionF0S184::Arm1(
                        __terrane_select_result_164_1
                            .take()
                            .expect("selected case owns its ready result"),
                    );
                    println!("{}", String::from("string"));
                }
                _ => unreachable!("selected winner is within the case count"),
            }
        }
        println!(
            "{}", { let mut __terrane_text = String::new(); match &result {
            TerraneUnionF0S184::Arm0(__terrane_arm) => {
            terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
            __terrane_text); }, TerraneUnionF0S184::Arm1(__terrane_arm) => {
            terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_arm, &mut
            __terrane_text); } } __terrane_text }
        );
    });
}
