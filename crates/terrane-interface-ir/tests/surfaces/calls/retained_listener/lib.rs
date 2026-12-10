use std::sync::{Arc, Mutex, Weak};

pub struct Event { pub value: i64 }

pub trait EventListener<E>: Send + Sync {
    fn on_event(&self, event: &E);
}

impl<E, F: Fn(&E) + Send + Sync> EventListener<E> for F {
    fn on_event(&self, event: &E) { self(event); }
}

type Listener = dyn EventListener<Event> + Send + Sync;

pub struct Registry(Mutex<Vec<Arc<Listener>>>);

impl Registry {
    pub fn new() -> Self { Self(Mutex::new(Vec::new())) }

    pub fn register(&self, listener: Arc<Listener>) -> Weak<Listener> {
        let token = Arc::downgrade(&listener);
        self.0.lock().unwrap().push(listener);
        token
    }

    pub fn remove(&self, token: &Weak<Listener>) -> bool {
        let mut listeners = self.0.lock().unwrap();
        let length = listeners.len();
        listeners.retain(|listener| !Weak::ptr_eq(token, &Arc::downgrade(listener)));
        listeners.len() != length
    }

    pub fn emit(&self, event: &Event) {
        let listeners = self.0.lock().unwrap().clone();
        for listener in listeners { listener.on_event(event); }
    }
}
