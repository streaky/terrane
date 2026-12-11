use std::ops::{Deref, DerefMut};
pub struct Record(i64);
impl Record {
    pub fn value(&self) -> i64 { self.0 }
    pub fn set(&mut self, value: i64) { self.0 = value; }
    pub fn take(self) -> i64 { self.0 }
}
pub struct RecordHandle(Record);
impl Deref for RecordHandle {
    type Target = Record;
    fn deref(&self) -> &Record { &self.0 }
}
impl DerefMut for RecordHandle {
    fn deref_mut(&mut self) -> &mut Record { &mut self.0 }
}
