pub fn error_value() -> hidden::Error { hidden::Error::new() }
pub fn error_text(error: hidden::Error) -> String { error.to_string() }
