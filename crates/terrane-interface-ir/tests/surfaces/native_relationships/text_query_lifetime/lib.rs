pub struct View<'a>(&'a str);

pub fn query(sql: &str) -> View<'_> { View(sql) }

impl View<'_> {
    pub fn size(&self) -> usize { self.0.len() }
}
