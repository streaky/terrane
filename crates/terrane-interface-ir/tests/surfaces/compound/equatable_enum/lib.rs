#[derive(PartialEq, Eq)]
pub enum Mode { First, Last }
pub fn mode(present: bool) -> Option<Mode> { present.then_some(Mode::First) }
