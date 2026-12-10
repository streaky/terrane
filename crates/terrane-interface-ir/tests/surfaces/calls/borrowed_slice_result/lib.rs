pub struct SliceEntry(String);
pub struct SliceCatalog([SliceEntry; 2]);

impl SliceEntry {
    pub fn title(&self) -> &str {
        &self.0
    }
}

impl SliceCatalog {
    pub fn entries(&self) -> &[SliceEntry] {
        &self.0
    }
}
