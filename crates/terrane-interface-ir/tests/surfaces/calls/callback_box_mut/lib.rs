pub struct MutableEvent { pub active: bool }
pub type MutableListener = Box<dyn FnMut(&mut MutableEvent)>;

pub fn invoke_mut(mut callback: MutableListener, event: &mut MutableEvent) {
    callback(event);
    callback(event);
}
