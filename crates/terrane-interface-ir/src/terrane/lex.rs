use std::{
    iter::{Enumerate, Peekable},
    str::Lines,
};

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

// Only inspect expression tokens on lines that can end in a block marker.
// In particular, an infix `>>`, a line comment, and a tail string can all
// end in the same bytes without starting a block string.
fn starts_block_string(mut rest: &str) -> bool {
    if !rest.ends_with(">>") {
        return false;
    }
    let mut first = true;
    let mut expression_start = true;
    loop {
        rest = rest.trim_start_matches([' ', '\t']);
        let bytes = rest.as_bytes();
        match bytes {
            b">>" => return expression_start,
            [] | [b'#', ..] | [b'/', b'/', ..] => return false,
            [b'>', ..] if expression_start => return false,
            [b'/', b'*', ..] => {
                let Some((_, tail)) = rest[2..].split_once("*/") else {
                    return false;
                };
                rest = tail;
                continue;
            }
            _ => {}
        }
        let word = identifier_end(bytes);
        let (len, starts_expression) = if word != 0 {
            (word, first && &rest[..word] == "return")
        } else {
            match bytes {
                [quote @ (b'\'' | b'"'), ..] => {
                    let Some(tail) = after_quote(bytes, *quote, 0) else {
                        return false;
                    };
                    (bytes.len() - tail.len(), false)
                }
                [b'+', b'+', ..] | [b'-', b'-', ..] => (2, false),
                [b'<', b'<', ..] | [b'>', b'>', ..] => (2, true),
                [
                    b'=' | b';' | b',' | b'(' | b'[' | b'{' | b'!' | b'/' | b'<' | b'>' | b'%'
                    | b'&' | b'^' | b'~' | b'@' | b'+' | b'-' | b'*',
                    ..,
                ] => (1, true),
                _ => (rest.chars().next().unwrap().len_utf8(), false),
            }
        };
        first = false;
        expression_start = starts_expression;
        rest = &rest[len..];
    }
}

fn after_quote(mut bytes: &[u8], quote: u8, depth: u8) -> Option<&[u8]> {
    bytes = &bytes[1..];
    loop {
        bytes = match bytes {
            [end, tail @ ..] if *end == quote => return Some(tail),
            [b'\\', b'u', b'{', tail @ ..] if quote == b'"' => {
                &tail[tail.iter().position(|&byte| byte == b'}')? + 1..]
            }
            [b'{', b'{', tail @ ..] if quote == b'"' => tail,
            [b'{', tail @ ..] if quote == b'"' && depth < 2 => {
                after_interpolation(tail, depth + 1)?
            }
            [b'{', ..] if quote == b'"' => return None,
            [b'\\', _, tail @ ..] | [_, tail @ ..] => tail,
            [] => return None,
        };
    }
}

fn after_interpolation(mut bytes: &[u8], depth: u8) -> Option<&[u8]> {
    let mut braces = 0;
    loop {
        bytes = match bytes {
            [quote @ (b'\'' | b'"'), ..] => after_quote(bytes, *quote, depth)?,
            [b'/', b'*', tail @ ..] => {
                let mut tail = tail;
                let mut comments = 1;
                while comments != 0 {
                    let boundary = tail
                        .windows(2)
                        .position(|pair| matches!(pair, b"/*" | b"*/"))?;
                    if tail[boundary] == b'/' {
                        comments += 1;
                    } else {
                        comments -= 1;
                    }
                    tail = &tail[boundary + 2..];
                }
                tail
            }
            [b'{', tail @ ..] => {
                braces += 1;
                tail
            }
            [b'}', tail @ ..] if braces == 0 => return Some(tail),
            [b'}', tail @ ..] => {
                braces -= 1;
                tail
            }
            [] | [b'#', ..] | [b'/', b'/', ..] => return None,
            [_, tail @ ..] => tail,
        };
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

enum BlockString<'a> {
    Marker(usize),
    Content(&'a str),
}

pub(super) struct Lexer<'a> {
    lines: Peekable<Enumerate<Lines<'a>>>,
    last_line: usize,
    comment: Option<Location>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            lines: input.lines().enumerate().peekable(),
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
        let mut block_string = None;
        while let Some(&(index, line)) = self.lines.peek() {
            let prefix = indent(line);
            let blank = blank(line);
            let keep_continuation =
                self.comment.is_some() && !outside_block && text.len() == content_end;
            let mut comment = self.comment;
            // The first nonblank payload line fixes the exact indentation
            // prefix. A shorter prefix ends the literal even when the line
            // is still deeper than the marker.
            let in_block_string = match block_string {
                Some(_) if blank => true,
                Some(BlockString::Marker(marker)) if prefix.len() > marker => {
                    block_string = Some(BlockString::Content(prefix));
                    true
                }
                Some(BlockString::Content(content)) if prefix.starts_with(content) => true,
                _ => {
                    block_string = None;
                    false
                }
            };
            let offset = if in_block_string {
                prefix.len()
            } else {
                code_offset(index, line, prefix.len(), &mut comment)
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
                    break;
                }
                return Err(location(index, prefix.len()).error("invalid function body dedent"));
            }
            if code && !in_block_string && starts_block_string(&line[offset..]) {
                block_string = Some(BlockString::Marker(prefix.len()));
            }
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
            self.lines.next();
            self.last_line = index + 1;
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
