use super::layout::indentation_len;
use super::{Diagnostics, LexDiagnostic, Source};
use crate::Span;

pub const DOCUMENTATION_OPENER: &str = "@[doc;";

/// Structural indentation is independent of the Markdown whitespace it encloses.
pub struct DocumentationIndent<'source> {
    opener: &'source str,
    unit: Option<&'static str>,
}

impl<'source> DocumentationIndent<'source> {
    const SPACES: &str = "    ";
    const TAB: &str = "\t";

    #[must_use]
    pub fn new(opener: &'source str) -> Self {
        let unit = match opener.as_bytes().first() {
            Some(b'\t') => Some(Self::TAB),
            Some(_) => Some(Self::SPACES),
            None => None,
        };
        Self { opener, unit }
    }

    /// Strip the matching prefix; an unindented opener admits either unit.
    #[must_use]
    pub fn strip_body<'line>(&self, line: &'line str) -> Option<&'line str> {
        let rest = line.strip_prefix(self.opener)?;
        if let Some(unit) = self.unit {
            return rest.strip_prefix(unit);
        }
        rest.strip_prefix(Self::TAB)
            .or_else(|| rest.strip_prefix(Self::SPACES))
    }

    fn body_help(&self) -> &'static str {
        match self.unit {
            Some(Self::TAB) => {
                "Start each nonblank body line with the opener's indentation plus one tab."
            }
            Some(_) => {
                "Start each nonblank body line with the opener's indentation plus four ASCII spaces."
            }
            None => "Start each nonblank body line with one tab or four ASCII spaces.",
        }
    }
}

pub(super) struct DocumentationScan<'source> {
    /// Bytes from the opening line to the last consumed line.
    pub(super) consumed: usize,
    pub(super) last_line: &'source str,
    pub(super) valid: bool,
}

pub(super) fn scan_documentation<'source>(
    source: &Source<'_>,
    offset: usize,
    opener: &'source str,
    lines: &mut std::iter::Peekable<impl Iterator<Item = &'source str>>,
    logical_lines: &mut Vec<(usize, String)>,
    diagnostics: &mut Diagnostics,
) -> DocumentationScan<'source> {
    let indent = indentation_len(opener);
    let prefix = &opener[..indent];
    let start = offset + indent;
    let opener_end = start + DOCUMENTATION_OPENER.len();
    let suffix =
        opener[indent + DOCUMENTATION_OPENER.len()..].trim_end_matches(['\n', '\r', ' ', '\t']);
    let mut scan = DocumentationScan {
        consumed: 0,
        last_line: opener,
        valid: false,
    };
    if !suffix.is_empty() {
        if suffix.ends_with(']') {
            scan.valid = true;
        } else {
            diagnostics.push(|| {
                LexDiagnostic::error(
                    "L0016",
                    "inline documentation must end with `]`",
                    Span::new(source.id, start, opener_end),
                )
                .with_help("Add `]` as the last non-whitespace character on this line.")
            });
        }
        return scan;
    }

    let body_indent = DocumentationIndent::new(prefix);
    let mut valid = true;
    while let Some(&raw) = lines.peek() {
        let base = offset + scan.consumed + scan.last_line.len();
        let line = raw.trim_end_matches(['\n', '\r']);
        let width = indentation_len(line);
        let content = line[width..].trim_end_matches([' ', '\t']);
        let blank = content.is_empty();
        let body = !blank && body_indent.strip_body(line).is_some();
        let looks_like_closer = !body && content.starts_with(']');
        if !blank && !looks_like_closer && width <= indent {
            break;
        }
        lines.next();
        logical_lines.push((base, line.to_owned()));
        scan.consumed = base - offset;
        scan.last_line = raw;
        if looks_like_closer {
            if &line[..width] != prefix {
                diagnostics.push(|| {
                    LexDiagnostic::error(
                        "L0016",
                        "documentation closing `]` must align with its opener",
                        Span::new(source.id, base, base + width + 1),
                    )
                    .with_help("Put `]` alone at the same indentation as `@[doc;`.")
                });
            } else if content != "]" {
                diagnostics.push(|| {
                    LexDiagnostic::error(
                        "L0016",
                        "documentation closing `]` must be alone on its line",
                        Span::new(source.id, base + width + 1, base + width + content.len()),
                    )
                    .with_help("Move all other text to a body line or outside the documentation.")
                });
            } else {
                scan.valid = valid;
            }
            return scan;
        }
        if !blank && !body {
            valid = false;
            diagnostics.push(|| {
                LexDiagnostic::error(
                    "L0016",
                    "documentation body does not match its required indentation",
                    Span::new(source.id, base, base + width),
                )
                .with_help(body_indent.body_help())
            });
        }
    }
    diagnostics.push(|| {
        LexDiagnostic::error(
            "L0016",
            "multiline documentation is missing its closing `]`",
            Span::new(source.id, start, opener_end),
        )
        .with_help("Put `]` alone at the same indentation as `@[doc;`.")
    });
    scan
}
