pub struct HeaderMap<T>(Vec<T>);

impl<T> HeaderMap<T> {
    pub fn len(&self) -> usize { self.0.len() }
    pub fn reserve(&mut self, additional: usize) { self.0.reserve(additional); }
    pub fn clear(&mut self) { self.0.clear(); }
}
