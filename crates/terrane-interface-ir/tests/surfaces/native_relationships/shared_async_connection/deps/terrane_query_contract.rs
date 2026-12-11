#[derive(Debug)]
pub enum QueryError {
    MissingColumn(String),
    InvalidSelector(String),
    InvalidOperation(String),
    DecodeType,
}

impl std::fmt::Display for QueryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingColumn(column) => write!(formatter, "missing column: {column}"),
            Self::InvalidSelector(selector) => write!(formatter, "invalid selector: {selector}"),
            Self::InvalidOperation(operation) => write!(formatter, "invalid operation: {operation}"),
            Self::DecodeType => formatter.write_str("incompatible value type"),
        }
    }
}
impl std::error::Error for QueryError {}
