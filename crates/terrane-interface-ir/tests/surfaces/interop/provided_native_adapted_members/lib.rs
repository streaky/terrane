pub trait Renderable: Send {
    fn render(&self, label: String) -> String;

    fn borrowed(&self, label: &str) -> String { self.render(label.to_owned()) }

    fn parsed(&self, text: String) -> Result<i64, std::num::ParseIntError> {
        text.parse()
    }
}

pub fn render_value<T: Renderable>(value: &T, label: String) -> String {
    value.render(label)
}
