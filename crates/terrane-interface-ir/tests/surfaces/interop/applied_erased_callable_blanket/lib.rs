use std::{fmt::Debug, sync::Arc};

pub struct Event { pub value: i64 }
pub struct Good;
pub struct Bad;

pub trait Handler<Tag> {
    fn handle(&self, value: &Event) -> i64;
}

impl<F: Fn(&Event) -> i64 + Debug> Handler<Bad> for F {
    fn handle(&self, value: &Event) -> i64 { self(value) }
}

impl<F: Fn(&Event) -> i64> Handler<Good> for F {
    fn handle(&self, value: &Event) -> i64 { self(value) }
}

pub fn invoke_good(callback: Arc<dyn Handler<Good>>, event: &Event) -> i64 {
    callback.handle(event)
}
