pub struct Holder(String);
pub struct View<'a>(&'a str);

impl Holder {
    pub fn view(&self) -> View<'_> { View(&self.0) }
}

impl View<'_> {
    pub fn chain(self) -> Self { self }
    pub fn into_size(self) -> usize { self.0.len() }
    pub fn size(&self) -> usize { self.0.len() }
}
