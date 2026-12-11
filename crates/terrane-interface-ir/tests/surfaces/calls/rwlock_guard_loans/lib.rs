use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

pub struct Record(i64);
pub struct Locks { lock: RwLock<Record> }

impl Record {
    pub fn value(&self) -> i64 { self.0 }
    pub fn set(&mut self, value: i64) { self.0 = value; }
}

impl Locks {
    pub fn read(&self) -> RwLockReadGuard<'_, Record> { self.lock.read().unwrap() }
    pub fn write(&self) -> RwLockWriteGuard<'_, Record> { self.lock.write().unwrap() }
    pub fn writable(&self) -> bool { self.lock.try_write().is_ok() }
}
