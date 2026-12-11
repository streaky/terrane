pub struct Record { value: i64 }

impl Record {
    pub fn boxed(self: Box<Self>) -> i64 { self.value }
}

pub fn boxed(value: i64) -> Box<Record> { Box::new(Record { value }) }
