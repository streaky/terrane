pub trait Ordinal<R> {
    fn index(self) -> usize;
}

impl Ordinal<OrdinalRow> for usize {
    fn index(self) -> usize { self }
}

pub struct OrdinalRow([String; 2]);
pub struct View<'a>(&'a str);

impl OrdinalRow {
    pub fn sample() -> Self { Self(["first".to_owned(), "second".to_owned()]) }

    pub fn cell<I: Ordinal<Self>>(&self, index: I) -> Result<View<'_>, std::io::Error> {
        self.0.get(index.index()).map(|text| View(text))
            .ok_or_else(|| std::io::Error::other("missing cell"))
    }
}

impl View<'_> {
    pub fn size(&self) -> usize { self.0.len() }
}
