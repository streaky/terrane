use std::sync::Arc;

pub struct Event { pub value: i64 }

pub trait Sink: Send + Sync {
    fn accept(&self, event: &Event) -> i64;
}

pub fn invoke_sink(sink: Arc<dyn Sink + Send + Sync>, event: &Event) -> i64 {
    sink.accept(event)
}
