pub struct RecordHandle(i64);
pub struct RecordView<'a>(&'a i64);

impl RecordView<'_> {
    pub fn value(&self) -> i64 {
        *self.0
    }
}

pub fn view_from<'a>(ignored: &RecordHandle, owner: &'a RecordHandle) -> RecordView<'a> {
    let _ = ignored;
    RecordView(&owner.0)
}
