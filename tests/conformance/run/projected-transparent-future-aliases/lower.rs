// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    __terrane_run(async move {
        let owner: Source;
        let completed: i64;
        owner = {
            let __terrane_conversion_input_0 = terrane_int_support::Int::from(40_i128);
            __terrane_raised(
                source(__terrane_conversion_input_0),
                0 /* terrane-site: src/main.trn:6:13-6:23 */,
            )
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_value_0 =
            &(&owner).by_identity_alias(); let __terrane_native_input_0 =
            &__terrane_receiver_value_0; __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(__terrane_native_input_0.read()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-transparent-future-witness",
            "terrane_transparent_future_witness::Pending::read")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 1 /* terrane-site: src/main.trn:7:13-7:45 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_value_1 =
            &(&owner).by_wrapper_alias(); let __terrane_native_input_0 =
            &__terrane_receiver_value_1; __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(__terrane_native_input_0.read()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-transparent-future-witness",
            "terrane_transparent_future_witness::Pending::read")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 2 /* terrane-site: src/main.trn:8:13-8:44 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_value_2 =
            &(&owner).by_direct_wrapper(); let __terrane_native_input_0 =
            &__terrane_receiver_value_2; __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(__terrane_native_input_0.read()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-transparent-future-witness",
            "terrane_transparent_future_witness::Pending::read")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 3 /* terrane-site: src/main.trn:9:13-9:45 */) })
        );
        completed = __terrane_raised(
            terrane_int_support::coerce::<
                i64,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = {
                                let __terrane_call = (&owner).by_matching_types();
                                Box::pin(async move {
                                    {
                                        let value = crate::__terrane_dependency_await_unwind(
                                                std::future::IntoFuture::into_future(__terrane_call),
                                            )
                                            .await
                                            .map_err(|payload| crate::__terrane_dependency_panic(
                                                payload,
                                                "terrane-transparent-future-witness",
                                                "terrane_transparent_future_witness::Source::by_matching_types",
                                            ))?;
                                        Ok::<
                                            _,
                                            crate::TerraneForeignError,
                                        >(terrane_int_support::Int::from(i128::from(value)))
                                    }
                                })
                            };
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    4 /* terrane-site: src/main.trn:10:29-10:53 */,
                                )
                            }
                        })
                        .await,
                    4 /* terrane-site: src/main.trn:10:29-10:53 */,
                ),
            ),
            5 /* terrane-site: src/main.trn:10:23-10:53 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&completed));
    });
}
