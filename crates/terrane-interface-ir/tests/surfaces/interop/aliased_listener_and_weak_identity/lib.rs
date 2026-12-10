use std::sync::{Arc, Weak};

pub struct Event { pub value: i64 }

pub trait EventListener<E>: Send + Sync {
    fn on_event(&self, event: &E);
}

impl<E, F: Fn(&E) + Send + Sync> EventListener<E> for F {
    fn on_event(&self, event: &E) { self(event) }
}

pub type ObjectListener<E> = dyn EventListener<E> + Send + Sync;
pub type ObjectCarrier<E> = Arc<ObjectListener<E>>;
pub type WeakListener<E> = Weak<ObjectListener<E>>;

pub fn invoke_object_alias(callback: ObjectCarrier<Event>, event: &Event) {
    callback.on_event(event);
}

pub fn clone_token(token: &WeakListener<Event>) -> WeakListener<Event> { token.clone() }
pub fn same_token(left: &WeakListener<Event>, right: &WeakListener<Event>) -> bool {
    Weak::ptr_eq(left, right)
}
pub fn token_alive(token: &WeakListener<Event>) -> bool { token.upgrade().is_some() }

pub trait LocalListener {
    fn on_event(&self, event: &Event);
}
pub type LocalToken = Weak<dyn LocalListener + Send>;
pub fn clone_local_token(token: &LocalToken) -> LocalToken { token.clone() }
