// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    __terrane_run(async move {
        let debug_result: i64;
        let shared_result: u32;
        debug_result = __terrane_raised(
            terrane_int_support::coerce::<
                i64,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = debug_number();
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    0 /* terrane-site: src/main.trn:6:32-6:45 */,
                                )
                            }
                        })
                        .await,
                    0 /* terrane-site: src/main.trn:6:32-6:45 */,
                ),
            ),
            1 /* terrane-site: src/main.trn:6:26-6:45 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&debug_result));
        shared_result = __terrane_raised(
            terrane_int_support::coerce::<
                u32,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = shared_values();
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    2 /* terrane-site: src/main.trn:8:34-8:48 */,
                                )
                            }
                        })
                        .await,
                    2 /* terrane-site: src/main.trn:8:34-8:48 */,
                ),
            ),
            3 /* terrane-site: src/main.trn:8:28-8:48 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&shared_result));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(no_debug(), 4 /* terrane-site: src/main.trn:10:29-10:38 */);
            __terrane_raised(read_no_debug(__terrane_conversion_input_0),
            5 /* terrane-site: src/main.trn:10:13-10:39 */) })
        );
    });
}
