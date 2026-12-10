pub struct Event { pub value: i64 }

pub fn invoke_borrowed_once(callback: Box<dyn FnOnce(&Event)>, event: &Event) {
    callback(event);
}
