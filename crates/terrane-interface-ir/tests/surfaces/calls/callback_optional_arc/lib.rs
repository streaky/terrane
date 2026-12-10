use std::sync::Arc;

pub struct Event { pub value: i64 }

pub fn invoke_optional_direct(callback: Option<Arc<dyn Fn(&Event) -> bool + Send + Sync>>, event: &Event) -> bool {
    callback.is_some_and(|callback| callback(event))
}
