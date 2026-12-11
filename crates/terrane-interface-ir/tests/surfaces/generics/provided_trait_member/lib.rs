pub trait Renderable: Send {
    fn render(&self, label: String) -> String;
    fn decorated(&self, label: String) -> String { format!("[{}]", self.render(label)) }
}
