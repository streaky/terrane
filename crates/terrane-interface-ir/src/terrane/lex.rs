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

pub(super) fn lex(input: &str) -> Result<Vec<Token<'_>>, String> {
    let mut tokens = Vec::new();
    let mut lines = input.lines().enumerate();
    let mut last_line = 0;
    let mut comment: Option<Location> = None;
    while let Some((index, line)) = lines.next() {
        let indent = indent(line);
        let mut offset = indent.len();
        let mut end = location(index, line.len());
        if comment.is_none()
            && let Some(suffix) = line[offset..].strip_prefix(DOC)
        {
            let at = location(index, offset);
            let (text, doc_end) = documentation(suffix, indent, at, &mut lines)?;
            tokens.push(Token {
                kind: Kind::Doc(text),
                at,
                indent,
            });
            end = doc_end;
        } else {
            while offset < line.len() {
                let rest = &line[offset..];
                if comment.is_some() {
                    let Some(close) = rest.find("*/") else { break };
                    offset += close + 2;
                    comment = None;
                    continue;
                }
                if rest.starts_with([' ', '\t']) {
                    offset += 1;
                    continue;
                }
                if rest.starts_with('#') || rest.starts_with("//") {
                    break;
                }
                let at = location(index, offset);
                if rest.starts_with("/*") {
                    comment = Some(at);
                    offset += 2;
                    continue;
                }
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
        last_line = end.line;
    }
    if let Some(at) = comment {
        return Err(at.error("unterminated block comment"));
    }
    tokens.push(Token {
        kind: Kind::Eof,
        at: location(last_line, 0),
        indent: "",
    });
    Ok(tokens)
}
