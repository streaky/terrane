pub struct Row(String);
impl Row {
    pub fn decoded<T>(&self) -> T
    where T: for<'row> From<&'row str>,
    {
        T::from(self.0.as_str())
    }
}
