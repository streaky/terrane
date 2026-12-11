pub trait Renderable: Send { fn render(&self, label: String) -> String; }
pub fn render_impl(value: &impl Renderable, label: String) -> String { value.render(label) }
