pub struct MetadataText { _text: String }
pub struct Records([MetadataText; 2]);
pub struct RecordValues<'a, T>(&'a [T]);
pub struct RecordIter<'a, T>(std::slice::Iter<'a, T>);

impl Records {
    pub fn values(&self) -> RecordValues<'_, MetadataText> {
        RecordValues(&self.0)
    }
}

impl<T> RecordValues<'_, T> {
    pub fn iter(&self) -> RecordIter<'_, T> {
        RecordIter(self.0.iter())
    }
}

impl<'a, T> Iterator for RecordIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}
