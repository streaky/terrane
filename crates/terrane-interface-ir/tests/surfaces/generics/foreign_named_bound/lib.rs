use terrane_render_witness::Renderable;
pub fn render_many<T: Renderable>(values: Vec<T>) -> u64 { values.len() as u64 }
