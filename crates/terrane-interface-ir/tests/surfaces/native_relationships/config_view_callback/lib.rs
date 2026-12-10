pub struct Config { pub sql: String }
pub struct View<'a>(&'a str);

pub fn query(sql: &str) -> View<'_> { View(sql) }

pub fn render<'a, F>(state: &'a Config, draw: F) -> usize
where
    F: FnOnce(&'a Config) -> View<'a>,
{
    draw(state).0.len()
}
