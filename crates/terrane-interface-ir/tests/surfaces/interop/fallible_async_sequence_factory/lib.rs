#[derive(Debug)]
pub struct SequenceError(std::env::VarError);

impl std::fmt::Display for SequenceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.0, formatter)
    }
}

impl std::error::Error for SequenceError {}

pub struct TextSequence(Option<String>);

pub async fn make_sequence() -> Result<TextSequence, SequenceError> {
    let text = std::env::var("PATH").map_err(SequenceError)?;
    Ok(TextSequence(Some(text)))
}

impl TextSequence {
    pub async fn next(&mut self) -> Result<Option<String>, SequenceError> { Ok(self.0.take()) }
    pub async fn close(self) -> Result<bool, SequenceError> { Ok(self.0.is_none()) }
}
