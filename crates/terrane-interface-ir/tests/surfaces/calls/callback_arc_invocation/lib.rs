use std::sync::Arc;

pub struct Event { pub value: i64 }

pub fn invoke_shared(callback: Arc<dyn Fn(&Event) + Send + Sync>, event: &Event) {
    callback(event);
}
