use std::collections::VecDeque;
use std::fmt::Debug;
use std::future::{IntoFuture, Ready, ready};

pub struct DebugGate<T>(T);

impl<T: Debug> IntoFuture for DebugGate<T> {
    type Output = T;
    type IntoFuture = Ready<T>;

    fn into_future(self) -> Self::IntoFuture {
        ready(self.0)
    }
}

pub fn debug_number() -> DebugGate<i64> {
    DebugGate(-17)
}

pub struct DequeGate<T>(T);

impl<T: Debug> IntoFuture for DequeGate<VecDeque<T>> {
    type Output = T;
    type IntoFuture = Ready<T>;

    fn into_future(mut self) -> Self::IntoFuture {
        ready(self.0.pop_front().unwrap())
    }
}

pub fn deque() -> DequeGate<VecDeque<i64>> {
    DequeGate(VecDeque::from([-73]))
}

pub struct NoDebug(pub u32);

pub fn no_debug() -> DebugGate<NoDebug> {
    DebugGate(NoDebug(43))
}

pub fn read_no_debug(value: DebugGate<NoDebug>) -> u32 {
    let DebugGate(NoDebug(number)) = value;
    number
}

pub struct SharedGate<T>(u32, T);

impl<T: Send + Sync + 'static> IntoFuture for SharedGate<T> {
    type Output = u32;
    type IntoFuture = Ready<u32>;

    fn into_future(self) -> Self::IntoFuture {
        ready(self.0)
    }
}

pub fn shared_values() -> SharedGate<Vec<String>> {
    SharedGate(29, vec![String::from("shared")])
}

mod hidden {
    pub struct Key;
}

pub fn hidden_key() -> SharedGate<hidden::Key> {
    SharedGate(53, hidden::Key)
}

pub trait Service: Send {
    fn service_number(&self) -> DebugGate<i64> {
        DebugGate(61)
    }

    fn service_label(&self) -> String {
        String::from("default service")
    }
}

pub fn read_boxed_service(service: Box<dyn Service>) -> i64 {
    service.service_number().0
}

pub fn read_generic_service(service: impl Service) -> i64 {
    service.service_number().0
}

struct CallbackService;

impl Service for CallbackService {
    fn service_number(&self) -> DebugGate<i64> {
        DebugGate(97)
    }

    fn service_label(&self) -> String {
        String::from("native service")
    }
}

pub fn use_service(f: Box<dyn Fn(Box<dyn Service>)>) {
    f(Box::new(CallbackService));
}

pub fn use_borrowed_service<F: Fn(&str, Box<dyn Service>)>(f: F) {
    let label = String::from("borrowed text");
    f(&label, Box::new(CallbackService));
}

pub struct ServiceRunner(());

pub fn service_runner() -> ServiceRunner {
    ServiceRunner(())
}

impl ServiceRunner {
    pub fn run<F: Fn(&str, Box<dyn Service>)>(&self, f: F) {
        use_borrowed_service(f);
    }
}
