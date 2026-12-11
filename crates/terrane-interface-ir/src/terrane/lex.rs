use terrane_lexer::scan_body;

use super::{DOC, identifier_end};

#[derive(Clone, Copy)]
pub(super) struct Location {
    pub line: usize,
    pub column: usize,
}

impl Location {
    pub fn error(self, message: impl std::fmt::Display) -> String {
        format!("line {}, column {}: {message}", self.line, self.column)
    }
}

pub(super) enum Kind<'a> {
    Text(&'a str),
    Doc(String),
    Newline,
    Eof,
}

pub(super) struct Token<'a> {
    pub kind: Kind<'a>,
    pub at: Location,
    pub indent: &'a str,
}

fn indent(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

fn location(line: usize, offset: usize) -> Location {
    Location {
        line: line + 1,
        column: offset + 1,
    }
}

// Stop at the first code byte, leaving block-comment state ready for the next
// line. Body discovery calls this only on the prefix, never inside expressions.
fn code_offset(
    index: usize,
    line: &str,
    mut offset: usize,
    comment: &mut Option<Location>,
) -> usize {
    loop {
        let rest = &line[offset..];
        if comment.is_some() {
            let Some(close) = rest.find("*/") else {
                return line.len();
            };
            offset += close + 2;
            *comment = None;
            continue;
        }
        let rest = rest.trim_start_matches([' ', '\t']);
        offset = line.len() - rest.len();
        if rest.starts_with('#') || rest.starts_with("//") {
            return line.len();
        }
        if rest.starts_with("/*") {
            *comment = Some(location(index, offset));
            offset += 2;
        } else {
            return offset;
        }
    }
}

pub(super) fn first_code<'a>(
    mut lines: impl Iterator<Item = (usize, &'a str)>,
    mut comment: Option<Location>,
) -> Option<(usize, &'a str, usize)> {
    lines.find_map(|(index, line)| {
        let offset = code_offset(index, line, indent(line).len(), &mut comment);
        (!blank(line) && offset < line.len()).then_some((index, line, offset))
    })
}

fn documentation<'a>(
    suffix: &'a str,
    prefix: &str,
    at: Location,
    lines: &mut impl Iterator<Item = (usize, &'a str)>,
) -> Result<(String, Location), String> {
    let trailing = suffix.trim_end_matches([' ', '\t']);
    if !trailing.is_empty() {
        let text = trailing
            .strip_suffix(']')
            .ok_or_else(|| at.error("inline documentation must end in `]`"))?;
        if text.contains('\r') {
            return Err(at.error("documentation must use LF or CRLF line endings"));
        }
        return Ok((
            text.strip_prefix(' ').unwrap_or(text).to_owned(),
            location(at.line - 1, at.column - 1 + DOC.len() + suffix.len()),
        ));
    }

    let mut text = String::new();
    let mut first = true;
    for (index, line) in lines {
        if line
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.trim_end_matches([' ', '\t']) == "]")
        {
            return Ok((text, location(index, line.len())));
        }
        let body = if line.trim_matches([' ', '\t']).is_empty() {
            line
        } else {
            let rest = line.strip_prefix(prefix);
            let body = if prefix.is_empty() {
                line.strip_prefix("    ")
                    .or_else(|| line.strip_prefix('\t'))
            } else if prefix.starts_with('\t') {
                rest.and_then(|rest| rest.strip_prefix('\t'))
            } else {
                rest.and_then(|rest| rest.strip_prefix("    "))
            };
            body.ok_or_else(|| {
                location(index, indent(line).len())
                    .error("invalid documentation body indentation or misaligned `]`")
            })?
        };
        if body.contains('\r') {
            return Err(location(index, 0).error("documentation must use LF or CRLF line endings"));
        }
        if !first {
            text.push('\n');
        }
        first = false;
        text.push_str(body);
    }
    Err(at.error("multiline documentation is missing its closing `]`"))
}

#[derive(Clone)]
struct Lines<'a> {
    remaining: &'a str,
    index: usize,
}

impl<'a> Iterator for Lines<'a> {
    type Item = (usize, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining.is_empty() {
            return None;
        }
        let line = if let Some((line, tail)) = self.remaining.split_once('\n') {
            self.remaining = tail;
            line.strip_suffix('\r').unwrap_or(line)
        } else {
            std::mem::take(&mut self.remaining)
        };
        let index = self.index;
        self.index += 1;
        Some((index, line))
    }
}

pub(super) struct Lexer<'a> {
    lines: Lines<'a>,
    last_line: usize,
    comment: Option<Location>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            lines: Lines {
                remaining: input,
                index: 0,
            },
            last_line: 0,
            comment: None,
        }
    }

    // Inspect raw lines only after the parser has consumed a complete signature.
    // Declaration tokenization must never interpret docs or comments in a body.
    pub fn body(&mut self, header: &str, allowed: bool) -> Result<Option<String>, String> {
        let Some((index, first, offset)) = first_code(self.lines.clone(), self.comment) else {
            return Ok(None);
        };
        let base = indent(first);
        if base == header || !base.starts_with(header) {
            return Ok(None);
        }
        let at = location(index, offset);
        if !allowed {
            return Err(at.error("interface methods do not support source bodies"));
        }
        let mut text = String::new();
        let mut content_end = 0;
        let mut started = false;
        let mut outside_block = self.comment.is_some();
        let mut bad_dedent = None;
        scan_body(self.lines.remaining, self.comment.is_some(), |layout| {
            let mut next = self.lines.clone();
            let Some((index, line)) = next.next() else {
                return false;
            };
            let prefix = indent(line);
            let blank = blank(line);
            let keep_continuation =
                self.comment.is_some() && !outside_block && text.len() == content_end;
            let offset = if layout.verbatim {
                prefix.len()
            } else {
                let mut leading_comment = self.comment;
                code_offset(index, line, prefix.len(), &mut leading_comment)
            };
            let code = offset < line.len() && !blank;
            let stripped = line.strip_prefix(base);
            if code && stripped.is_none() {
                if header.starts_with(prefix) {
                    if keep_continuation && let Some(close) = line.find("*/") {
                        text.push('\n');
                        text.push_str(&line[..close + 2]);
                        content_end = text.len();
                    }
                } else {
                    bad_dedent = Some(location(index, prefix.len()));
                }
                return false;
            }
            let comment = if layout.in_comment {
                layout
                    .comment_start
                    .map(|column| location(index, column))
                    .or(self.comment)
            } else {
                None
            };
            let relative = if outside_block {
                // Text that continues a comment outside the body isn't body
                // text. Code after the closing delimiter can still start it.
                line.split_once("*/")
                    .map(|(_, tail)| tail.trim_start_matches([' ', '\t']))
                    .filter(|tail| !tail.is_empty() && (code || stripped.is_some()))
            } else if started || stripped.is_some() || (!blank && !header.starts_with(prefix)) {
                Some(stripped.unwrap_or(line))
            } else {
                None
            };
            outside_block = comment.is_some() && relative.is_none();
            self.comment = comment;
            if let Some(relative) = relative {
                if started {
                    text.push('\n');
                }
                started = true;
                text.push_str(relative);
                // Keep the closing delimiter of a retained block even when it
                // is outdented. Other outdented trivia is kept only between
                // lines of body text, not as a trailing declaration separator.
                if keep_continuation
                    || stripped.is_some_and(|_| !blank || !relative.is_empty())
                    || (!blank && !header.starts_with(prefix))
                {
                    content_end = text.len();
                }
            }
            self.lines = next;
            self.last_line = index + 1;
            true
        });
        if let Some(at) = bad_dedent {
            return Err(at.error("invalid function body dedent"));
        }
        text.truncate(content_end);
        crate::validate_body(&text).map_err(|error| at.error(error))?;
        Ok(Some(text))
    }

    pub fn read_line(&mut self, tokens: &mut Vec<Token<'a>>) -> Result<(), String> {
        tokens.clear();
        let Some((index, line)) = self.lines.next() else {
            if let Some(at) = self.comment {
                return Err(at.error("unterminated block comment"));
            }
            tokens.push(Token {
                kind: Kind::Eof,
                at: location(self.last_line, 0),
                indent: "",
            });
            return Ok(());
        };
        let indent = indent(line);
        let mut offset = indent.len();
        let mut end = location(index, line.len());
        if self.comment.is_none()
            && let Some(suffix) = line[offset..].strip_prefix(DOC)
        {
            let at = location(index, offset);
            let (text, doc_end) = documentation(suffix, indent, at, &mut self.lines)?;
            tokens.push(Token {
                kind: Kind::Doc(text),
                at,
                indent,
            });
            end = doc_end;
        } else {
            loop {
                offset = code_offset(index, line, offset, &mut self.comment);
                if offset == line.len() {
                    break;
                }
                let rest = &line[offset..];
                let at = location(index, offset);
                let word = identifier_end(rest.as_bytes());
                let len = if word != 0 {
                    word
                } else if rest.starts_with("...") {
                    3
                } else if rest.starts_with("..") {
                    2
                } else {
                    rest.chars().next().unwrap().len_utf8()
                };
                tokens.push(Token {
                    kind: Kind::Text(&rest[..len]),
                    at,
                    indent,
                });
                offset += len;
            }
        }
        tokens.push(Token {
            kind: Kind::Newline,
            at: end,
            indent,
        });
        self.last_line = end.line;
        Ok(())
    }
}

fn blank(line: &str) -> bool {
    line.trim().is_empty() && !crate::has_non_lf_line_breaks(line)
}
