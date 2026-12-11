pub struct MetadataText { _text: String }
pub struct Records([MetadataText; 2]);
pub struct RecordPairs<'a>(std::array::IntoIter<(&'a MetadataText, &'a MetadataText), 2>);

impl Records {
    pub fn pairs(&self) -> RecordPairs<'_> {
        RecordPairs([(&self.0[0], &self.0[1]), (&self.0[1], &self.0[0])].into_iter())
    }
}

impl<'a> Iterator for RecordPairs<'a> {
    type Item = (&'a MetadataText, &'a MetadataText);

    fn next(&mut self) -> Option<Self::Item> { self.0.next() }
}
