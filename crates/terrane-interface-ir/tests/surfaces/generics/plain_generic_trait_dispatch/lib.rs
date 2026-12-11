pub trait Renderable { fn render(&self, label: String) -> String; }
pub struct Widget;
impl Renderable for Widget { fn render(&self, label: String) -> String { label } }
pub fn render_many<T: Renderable>(values: Vec<T>) -> u64 { values.len() as u64 }
