pub trait Ordinal<R> { fn index(self) -> usize; }
impl Ordinal<OrdinalRow> for usize { fn index(self) -> usize { self } }
pub struct OrdinalRow([String; 2]);
impl OrdinalRow {
    pub fn sample() -> Self { Self([String::from("first"), String::from("second")]) }
    pub fn cell<I: Ordinal<Self>>(&self, index: I) -> Result<&str, std::io::Error> {
        self.0.get(index.index()).map(String::as_str)
            .ok_or_else(|| std::io::Error::other("missing cell"))
    }
}
