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
    fn service_label(&self) -> String {
        <AppService as renamed_witness::Service>::service_label(&*self)
    }
    fn service_number(
        &self,
    ) -> std::pin::Pin<Box<dyn Future<Output = terrane_int_support::Int> + Send + '_>> {
        Box::pin(async move {
            async move {
                let __terrane_default = <AppService as renamed_witness::Service>::service_number(
                        &*self,
                    )
                    .await;
                Ok::<
                    terrane_int_support::Int,
                    crate::TerraneForeignError,
                >(terrane_int_support::Int::from(i128::from(__terrane_default)))
            }
                .await
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        })
    }
}
impl From<AppService> for Service {
    fn from(value: AppService) -> Self {
        Self(Box::new(value))
    }
}
impl renamed_witness::Service for AppService {}
#[allow(dead_code)]
async fn read_callback_service(incoming: Service) -> terrane_int_support::Int {
    return __terrane_await({
            let __terrane_native_input_0 = &incoming;
            __terrane_native_input_0.service_number()
        })
        .await;
}
fn report_service(label: &String, incoming: Service) {
    println!("{}", terrane_scalar_support::scalar_text(&* label));
    println!("{}", terrane_scalar_support::scalar_text(&(&incoming).service_label()));
}
fn main() {
    __terrane_run(async move {
        let deque_result: i64;
        let debug_result: i64;
        let shared_result: u32;
        let service: Service;
        let service_default: terrane_int_support::Int;
        let callback: std::sync::Arc<dyn Fn(Service) -> () + Send + Sync>;
        let runner: ServiceRunner;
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
                                    0 /* terrane-site: src/main.trn:16:32-16:38 */,
                                )
                            }
                        })
                        .await,
                    0 /* terrane-site: src/main.trn:16:32-16:38 */,
                ),
            ),
            1 /* terrane-site: src/main.trn:16:26-16:38 */,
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
                                    2 /* terrane-site: src/main.trn:18:32-18:45 */,
                                )
                            }
                        })
                        .await,
                    2 /* terrane-site: src/main.trn:18:32-18:45 */,
                ),
            ),
            3 /* terrane-site: src/main.trn:18:26-18:45 */,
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
                                    4 /* terrane-site: src/main.trn:20:34-20:48 */,
                                )
                            }
                        })
                        .await,
                    4 /* terrane-site: src/main.trn:20:34-20:48 */,
                ),
            ),
            5 /* terrane-site: src/main.trn:20:28-20:48 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&shared_result));
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(no_debug(), 6 /* terrane-site: src/main.trn:22:29-22:38 */);
            __terrane_raised(read_no_debug(__terrane_conversion_input_0),
            7 /* terrane-site: src/main.trn:22:13-22:39 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = AppService::terrane_construct();
            __terrane_raised(read_boxed_service(__terrane_conversion_input_0),
            8 /* terrane-site: src/main.trn:23:13-23:56 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = AppService::terrane_construct(); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(renamed_witness::read_generic_service(__terrane_conversion_input_0)) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-native-future-proof-witness",
            "renamed_witness::read_generic_service")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 9 /* terrane-site: src/main.trn:24:13-24:58 */) })
        );
        service = <Service>::from(AppService::terrane_construct());
        service_default = __terrane_await({
                let __terrane_native_input_0 = &service;
                __terrane_native_input_0.service_number()
            })
            .await;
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
                10 /* terrane-site: src/main.trn:47:5-47:26 */,
            )
        };
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = renamed_witness::use_borrowed_service({
                                    let callback = report_service;
                                    move |
                                        callback_argument_0: &str,
                                        callback_argument_1: std::boxed::Box<
                                            dyn renamed_witness::Service,
                                        >|
                                    {
                                        callback(
                                            &callback_argument_0.to_owned(),
                                            {
                                                struct Adapter(
                                                    std::sync::Arc<
                                                        std::sync::Mutex<
                                                            std::boxed::Box<dyn renamed_witness::Service>,
                                                        >,
                                                    >,
                                                );
                                                impl ServiceProtocol for Adapter {
                                                    fn clone_box(&self) -> Box<dyn ServiceProtocol> {
                                                        Box::new(Self(self.0.clone()))
                                                    }
                                                    fn separate_box(&self) -> Box<dyn ServiceProtocol> {
                                                        self.clone_box()
                                                    }
                                                    fn service_number(
                                                        &self,
                                                    ) -> std::pin::Pin<
                                                        Box<
                                                            dyn Future<Output = terrane_int_support::Int> + Send + '_,
                                                        >,
                                                    > {
                                                        let future = {
                                                            let receiver = self
                                                                .0
                                                                .lock()
                                                                .unwrap_or_else(std::sync::PoisonError::into_inner);
                                                            std::future::IntoFuture::into_future(
                                                                renamed_witness::Service::service_number(&**receiver),
                                                            )
                                                        };
                                                        Box::pin(async move {
                                                            let value = future.await;
                                                            terrane_int_support::Int::from(i128::from(value))
                                                        })
                                                    }
                                                    fn service_label(&self) -> String {
                                                        let receiver = self
                                                            .0
                                                            .lock()
                                                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                                                        let value = renamed_witness::Service::service_label(
                                                            &**receiver,
                                                        );
                                                        value
                                                    }
                                                }
                                                Service(
                                                    Box::new(
                                                        Adapter(
                                                            std::sync::Arc::new(
                                                                std::sync::Mutex::new(callback_argument_1),
                                                            ),
                                                        ),
                                                    ),
                                                )
                                            },
                                        )
                                    }
                                });
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-native-future-proof-witness",
                                    "renamed_witness::use_borrowed_service",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            11 /* terrane-site: src/main.trn:48:5-48:41 */,
        );
        runner = __terrane_raised(
            service_runner(),
            12 /* terrane-site: src/main.trn:49:14-49:29 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = (&runner)
                                    .run({
                                        let callback = report_service;
                                        move |
                                            callback_argument_0: &str,
                                            callback_argument_1: std::boxed::Box<
                                                dyn renamed_witness::Service,
                                            >|
                                        {
                                            callback(
                                                &callback_argument_0.to_owned(),
                                                {
                                                    struct Adapter(
                                                        std::sync::Arc<
                                                            std::sync::Mutex<
                                                                std::boxed::Box<dyn renamed_witness::Service>,
                                                            >,
                                                        >,
                                                    );
                                                    impl ServiceProtocol for Adapter {
                                                        fn clone_box(&self) -> Box<dyn ServiceProtocol> {
                                                            Box::new(Self(self.0.clone()))
                                                        }
                                                        fn separate_box(&self) -> Box<dyn ServiceProtocol> {
                                                            self.clone_box()
                                                        }
                                                        fn service_number(
                                                            &self,
                                                        ) -> std::pin::Pin<
                                                            Box<
                                                                dyn Future<Output = terrane_int_support::Int> + Send + '_,
                                                            >,
                                                        > {
                                                            let future = {
                                                                let receiver = self
                                                                    .0
                                                                    .lock()
                                                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                                                std::future::IntoFuture::into_future(
                                                                    renamed_witness::Service::service_number(&**receiver),
                                                                )
                                                            };
                                                            Box::pin(async move {
                                                                let value = future.await;
                                                                terrane_int_support::Int::from(i128::from(value))
                                                            })
                                                        }
                                                        fn service_label(&self) -> String {
                                                            let receiver = self
                                                                .0
                                                                .lock()
                                                                .unwrap_or_else(std::sync::PoisonError::into_inner);
                                                            let value = renamed_witness::Service::service_label(
                                                                &**receiver,
                                                            );
                                                            value
                                                        }
                                                    }
                                                    Service(
                                                        Box::new(
                                                            Adapter(
                                                                std::sync::Arc::new(
                                                                    std::sync::Mutex::new(callback_argument_1),
                                                                ),
                                                            ),
                                                        ),
                                                    )
                                                },
                                            )
                                        }
                                    });
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-native-future-proof-witness",
                                    "renamed_witness::ServiceRunner::run",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            13 /* terrane-site: src/main.trn:50:5-50:31 */,
        );
    });
}
