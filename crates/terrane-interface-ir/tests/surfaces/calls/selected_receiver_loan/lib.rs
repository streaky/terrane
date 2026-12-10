pub struct MetadataText(String);
pub struct TypedRecord(MetadataText);

impl TypedRecord {
    pub fn find(&self, label: &str) -> Option<&MetadataText> {
        (self.0.0 == label).then_some(&self.0)
    }
}
