// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    __terrane_run(async move {
        let seed: u32;
        let ticket: terrane_conditional_factory_witness::Pending<u32>;
        let loan: &terrane_conditional_factory_witness::Pending<u32>;
        let bag: terrane_collection_support::List<
            &terrane_conditional_factory_witness::Pending<u32>,
        >;
        let count: terrane_int_support::Int;
        let result: u32;
        seed = 37;
        ticket = {
            let __terrane_conversion_input_0 = seed;
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    terrane_conditional_factory_witness::start(
                                        __terrane_conversion_input_0,
                                    ),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-conditional-factory-witness",
                                        "terrane_conditional_factory_witness::start",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                0 /* terrane-site: src/main.trn:8:14-8:25 */,
            )
        };
        loan = &ticket;
        bag = terrane_collection_support::List::<
            &terrane_conditional_factory_witness::Pending<u32>,
        >::new(vec![loan]);
        count = terrane_int_support::Int::from(bag.length());
        result = {
            let __terrane_await_owner = ticket;
            __terrane_raised(
                match __terrane_await(
                        crate::__terrane_dependency_into_future_unwind(
                            __terrane_await_owner,
                            Box::pin,
                        ),
                    )
                    .await
                {
                    Ok(output) => {
                        let value = output;
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                    Err(payload) => {
                        Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-conditional-factory-witness",
                                "terrane_conditional_factory_witness::Pending::into_future",
                            ),
                        )
                    }
                },
                1 /* terrane-site: src/main.trn:12:14-12:26 */,
            )
        };
        println!("{}", terrane_scalar_support::scalar_text(&count));
        println!("{}", terrane_scalar_support::scalar_text(&result));
    });
}
