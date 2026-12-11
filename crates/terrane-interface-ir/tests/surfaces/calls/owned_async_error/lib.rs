#[derive(Debug)]
pub struct ValidationError;

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("rejected")
    }
}

impl std::error::Error for ValidationError {}

pub async fn checked_echo(value: String) -> Result<String, ValidationError> {
    if value == "reject" { Err(ValidationError) } else { Ok(value) }
}
