pub struct Record(i64);
pub struct RecordHandle { inner: Record }

#[derive(Clone)]
pub struct RecordView<'a> { record: &'a Record }

impl RecordHandle {
    pub fn view(&self) -> RecordView<'_> { RecordView { record: &self.inner } }
}

impl RecordView<'_> {
    pub fn nested(&self) -> RecordView<'_> { RecordView { record: self.record } }
    pub fn value(&self) -> i64 { self.record.0 }
}
