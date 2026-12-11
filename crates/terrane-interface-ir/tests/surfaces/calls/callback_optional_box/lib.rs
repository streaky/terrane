pub struct MutableEvent { pub active: bool }

pub fn invoke_optional_box(callback: Option<Box<dyn FnMut(&mut MutableEvent) -> bool>>, event: &mut MutableEvent) -> bool {
    callback.is_some_and(|mut callback| callback(event))
}
