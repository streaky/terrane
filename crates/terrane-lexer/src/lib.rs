//! Terrane lexical scanning, independent of the compiler and declaration IR.

mod scan;
pub mod tokens;

pub use scan::{
    BodyLine, DOCUMENTATION_OPENER, DocumentationIndent, LexDiagnostic, LexOutput, block_string,
    interpreted_text, lex_recovering, scan_body, string_literal_value, unescape_bytes,
};

#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
pub struct Span {
    pub file: u32,
    pub start: usize,
    pub end: usize,
}

impl Span {
    #[must_use]
    pub const fn new(file: u32, start: usize, end: usize) -> Self {
        Self { file, start, end }
    }
}

#[cfg(test)]
mod tests {
    use super::unescape_bytes;

    #[test]
    fn hex_byte_escapes_decode_or_report_their_range() {
        assert_eq!(unescape_bytes(r"\x0F\xA0\xff"), Ok(vec![15, 160, 255]));
        assert_eq!(unescape_bytes(r".\xA"), Err((1, 4)));
        assert_eq!(unescape_bytes(r".\xAGtail"), Err((1, 5)));
    }
}
