pub struct Marked { pub mark: char }
pub fn mark_text(value: &Marked) -> String { value.mark.to_string() }
