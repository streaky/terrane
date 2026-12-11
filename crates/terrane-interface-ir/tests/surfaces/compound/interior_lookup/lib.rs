use std::any::Any;
use std::sync::atomic::{AtomicI64, Ordering};

static CLONES: AtomicI64 = AtomicI64::new(0);
static ROOTS: AtomicI64 = AtomicI64::new(0);

pub struct Entry(i64);

impl Clone for Entry {
    fn clone(&self) -> Self {
        CLONES.fetch_add(1, Ordering::SeqCst);
        Self(self.0)
    }
}

impl Entry {
    pub fn value(&self) -> i64 { self.0 }
}

pub struct Extensions {
    value: Box<dyn Any + Send + Sync>,
}

impl Extensions {
    pub fn get<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.value.downcast_ref()
    }

    pub fn entry(&self) -> &Entry {
        self.value.downcast_ref().unwrap()
    }
}
