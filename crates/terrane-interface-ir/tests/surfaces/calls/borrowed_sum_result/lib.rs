pub struct MetadataText { _text: String }
pub struct Records([MetadataText; 2]);

pub enum Choice<L, R> {
    Left(L),
    Right(R),
}

impl Records {
    pub fn parameters(&self, mode: i64) -> Option<Choice<&[MetadataText], &str>> {
        match mode {
            0 => None,
            1 => Some(Choice::Left(&self.0)),
            _ => Some(Choice::Right("count only")),
        }
    }
}
