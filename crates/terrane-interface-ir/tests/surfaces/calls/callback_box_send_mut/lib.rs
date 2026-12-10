pub struct MutableEvent { pub active: bool }

pub fn invoke_send_mut(mut callback: Box<dyn FnMut(&mut MutableEvent) + Send>, event: &mut MutableEvent) {
    callback(event);
    callback(event);
}
