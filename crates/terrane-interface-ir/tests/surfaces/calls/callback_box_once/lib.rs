pub struct Event { pub value: i64 }
pub type OnceListener = Box<dyn FnOnce(Event)>;

pub fn invoke_once(callback: OnceListener, event: Event) {
    callback(event);
}
