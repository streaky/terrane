// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
#[derive(Clone)]
pub struct AppService {}
impl AppService {
    pub fn terrane_construct() -> Self {
        Self {}
    }
}
impl ServiceProtocol for AppService {
    fn clone_box(&self) -> Box<dyn ServiceProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn ServiceProtocol> {
        Box::new(self.clone())
    }
    fn service_number(
        &self,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = terrane_int_support::Int> + Send + '_>,
    > {
        Box::pin(async move {
            async move {
                let __terrane_default = <AppService as terrane_native_future_proof_witness::Service>::service_number(
                        &*self,
                    )
                    .await;
                Ok::<
                    terrane_int_support::Int,
                    crate::TerraneForeignError,
                >(terrane_int_support::Int::from(i128::from(__terrane_default)))
            }
                .await
                .unwrap_or_else(|error| panic!("{}", error.render()))
        })
    }
}
impl From<AppService> for Service {
    fn from(value: AppService) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_native_future_proof_witness::Service for AppService {}
fn main() {
    __terrane_run(async move {
        let debug_result: i64;
        let shared_result: u32;
        let service: Service;
        let service_default: terrane_int_support::Int;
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
                                    0 /* terrane-site: src/main.trn:9:32-9:45 */,
                                )
                            }
                        })
                        .await,
                    0 /* terrane-site: src/main.trn:9:32-9:45 */,
                ),
            ),
            1 /* terrane-site: src/main.trn:9:26-9:45 */,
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
                                    2 /* terrane-site: src/main.trn:11:34-11:48 */,
                                )
                            }
                        })
                        .await,
                    2 /* terrane-site: src/main.trn:11:34-11:48 */,
                ),
            ),
            3 /* terrane-site: src/main.trn:11:28-11:48 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&shared_result));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(no_debug(), 4 /* terrane-site: src/main.trn:13:29-13:38 */);
            __terrane_raised(read_no_debug(__terrane_conversion_input_0),
            5 /* terrane-site: src/main.trn:13:13-13:39 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = AppService::terrane_construct();
            __terrane_raised(read_boxed_service(__terrane_conversion_input_0),
            6 /* terrane-site: src/main.trn:14:13-14:56 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = AppService::terrane_construct(); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_native_future_proof_witness::read_generic_service(__terrane_conversion_input_0))
            })) { Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-native-future-proof-witness",
            "terrane_native_future_proof_witness::read_generic_service")) }; Ok:: < _,
            crate ::TerraneForeignError >
            (terrane_int_support::Int::from(i128::from(value))) } } (),
            7 /* terrane-site: src/main.trn:15:13-15:58 */) })
        );
        service = <Service>::from(AppService::terrane_construct());
        service_default = __terrane_await((&service).service_number()).await;
        println!("{}", terrane_scalar_support::scalar_text(&service_default));
    });
}
