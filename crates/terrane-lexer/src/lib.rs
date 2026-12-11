//! Terrane lexical scanning, independent of the compiler and declaration IR.

mod scan;
pub mod tokens;

pub use scan::documentation::{DOCUMENTATION_OPENER, DocumentationIndent};
pub use scan::strings::{block_string, interpreted_text, string_literal_value, unescape_bytes};
pub use scan::{BodyLine, LexDiagnostic, LexOutput, lex_recovering, scan_body};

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
    use super::{scan_body, unescape_bytes};

    #[test]
    fn hex_byte_escapes_decode_or_report_their_range() {
        assert_eq!(unescape_bytes(r"\x0F\xA0\xff"), Ok(vec![15, 160, 255]));
        assert_eq!(unescape_bytes(r".\xA"), Err((1, 4)));
        assert_eq!(unescape_bytes(r".\xAGtail"), Err((1, 5)));
    }

    #[test]
    fn body_scan_distinguishes_payload_and_local_comment_openers() {
        let mut seen = Vec::new();
        scan_body(
            "  inherited\n*/ value = >>\r\n  /* literal\r\nfollowing /* open\nstill in comment\nnot visited\n",
            true,
            |line| {
                seen.push((line.verbatim, line.in_comment, line.comment_start));
                seen.len() < 5
            },
        );
        assert_eq!(
            seen,
            [
                (false, true, None),
                (false, false, None),
                (true, false, None),
                (false, true, Some(10)),
                (false, true, None),
            ]
        );
    }
}
