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
#[allow(dead_code)]
async fn read_callback_service(incoming: Service) -> terrane_int_support::Int {
    return __terrane_await((&incoming).service_number()).await;
}
fn main() {
    __terrane_run(async move {
        let deque_result: i64;
        let debug_result: i64;
        let shared_result: u32;
        let service: Service;
        let service_default: terrane_int_support::Int;
        let callback: std::sync::Arc<dyn Fn(Service) -> () + Send + Sync>;
        deque_result = __terrane_raised(
            terrane_int_support::coerce::<
                i64,
            >(
                &__terrane_traced(
                    __terrane_await({
                            let __terrane_future = deque();
                            async move {
                                __terrane_raised_err(
                                    __terrane_future.await,
                                    0 /* terrane-site: src/main.trn:12:32-12:38 */,
                                )
                            }
                        })
                        .await,
                    0 /* terrane-site: src/main.trn:12:32-12:38 */,
                ),
            ),
            1 /* terrane-site: src/main.trn:12:26-12:38 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&deque_result));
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
                                    2 /* terrane-site: src/main.trn:14:32-14:45 */,
                                )
                            }
                        })
                        .await,
                    2 /* terrane-site: src/main.trn:14:32-14:45 */,
                ),
            ),
            3 /* terrane-site: src/main.trn:14:26-14:45 */,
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
                                    4 /* terrane-site: src/main.trn:16:34-16:48 */,
                                )
                            }
                        })
                        .await,
                    4 /* terrane-site: src/main.trn:16:34-16:48 */,
                ),
            ),
            5 /* terrane-site: src/main.trn:16:28-16:48 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&shared_result));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(no_debug(), 6 /* terrane-site: src/main.trn:18:29-18:38 */);
            __terrane_raised(read_no_debug(__terrane_conversion_input_0),
            7 /* terrane-site: src/main.trn:18:13-18:39 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = AppService::terrane_construct();
            __terrane_raised(read_boxed_service(__terrane_conversion_input_0),
            8 /* terrane-site: src/main.trn:19:13-19:56 */) })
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
            9 /* terrane-site: src/main.trn:20:13-20:58 */) })
        );
        service = <Service>::from(AppService::terrane_construct());
        service_default = __terrane_await((&service).service_number()).await;
        println!("{}", terrane_scalar_support::scalar_text(&service_default));
        callback = {
            std::sync::Arc::new(move |incoming: Service| -> () {
                let value: terrane_int_support::Int;
                value = {
                    let mut future = std::pin::pin!(read_callback_service(incoming));
                    struct Wake(std::sync::atomic::AtomicBool);
                    impl std::task::Wake for Wake {
                        fn wake(self: std::sync::Arc<Self>) {
                            self.0.store(true, std::sync::atomic::Ordering::Relaxed);
                        }
                    }
                    let wake = std::sync::Arc::new(Wake(false.into()));
                    let waker = std::task::Waker::from(wake.clone());
                    let mut context = std::task::Context::from_waker(&waker);
                    loop {
                        if let std::task::Poll::Ready(value) = future
                            .as_mut()
                            .poll(&mut context)
                        {
                            break value;
                        }
                        assert!(
                            wake.0.swap(false, std::sync::atomic::Ordering::Relaxed),
                            "service witness should only yield to itself"
                        );
                    }
                };
                println!("{}", terrane_scalar_support::scalar_text(&value));
                ()
            })
        };
        {
            let __terrane_conversion_input_0 = callback.clone();
            __terrane_raised(
                use_service(__terrane_conversion_input_0),
                10 /* terrane-site: src/main.trn:43:5-43:26 */,
            )
        };
    });
}
