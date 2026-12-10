pub trait Renderable { fn render(&self, label: String) -> String; }
pub fn render_many<T: Renderable>(values: Vec<T>) -> u64 { values.len() as u64 }
