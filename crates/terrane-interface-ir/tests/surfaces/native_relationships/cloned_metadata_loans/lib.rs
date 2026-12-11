#[derive(Clone)]
pub struct MetadataText(String);

pub trait Describe {
    fn raw_label(&self) -> &MetadataText;
}

pub struct TypedRecord(MetadataText);
impl Describe for TypedRecord {
    fn raw_label(&self) -> &MetadataText { &self.0 }
}

#[derive(Clone)]
pub struct MetadataTable<T = MetadataText>(T);
pub struct MetadataRequest(MetadataTable);

impl MetadataRequest {
    pub fn metadata(&self) -> &MetadataTable { &self.0 }
}

impl MetadataTable {
    pub fn snapshot_text(&self) -> &str { &self.0.0 }
}
