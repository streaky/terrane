use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone)]
pub struct Record(i64);

impl Record {
    pub fn value(&self) -> i64 { self.0 }
    pub fn set(&mut self, value: i64) { self.0 = value; }
    pub fn take(self) -> i64 { self.0 }
}

pub fn arc(value: i64) -> Arc<Record> { Arc::new(Record(value)) }
pub fn same_arc(left: &Arc<Record>, right: &Arc<Record>) -> bool { Arc::ptr_eq(left, right) }
pub fn rc(value: i64) -> Rc<Record> { Rc::new(Record(value)) }
pub fn chain(value: i64) -> Arc<Rc<Record>> { Arc::new(Rc::new(Record(value))) }
pub fn boxed(value: i64) -> Box<Record> { Box::new(Record(value)) }
pub fn nested_box(value: i64) -> Box<Box<Record>> { Box::new(Box::new(Record(value))) }
