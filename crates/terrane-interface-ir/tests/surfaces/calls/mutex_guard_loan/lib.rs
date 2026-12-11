use std::sync::{Mutex, MutexGuard};

pub struct Record(i64);
pub struct Locks { mutex: Mutex<Record> }

impl Record {
    pub fn set(&mut self, value: i64) { self.0 = value; }
}

impl Locks {
    pub fn locked(&self) -> MutexGuard<'_, Record> { self.mutex.lock().unwrap() }

    pub fn available(&self) -> bool { self.mutex.try_lock().is_ok() }
}
