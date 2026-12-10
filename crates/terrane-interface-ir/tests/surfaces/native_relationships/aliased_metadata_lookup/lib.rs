pub struct MetadataText(String);
pub struct TypedRecord(MetadataText);
pub type Lookup<T> = Option<T>;

impl TypedRecord {
    pub fn find_aliased(&self, label: &str) -> Lookup<&MetadataText> {
        (self.0.0 == label).then_some(&self.0)
    }
}
