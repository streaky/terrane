pub struct Cell<T>(T);
impl<T> Cell<T> {
    pub fn get(&self) -> Option<&T> { Some(&self.0) }
}
