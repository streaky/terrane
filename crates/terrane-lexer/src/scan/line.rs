use super::strings::{lex_double_quoted, lex_single_quoted};
use super::{Diagnostics, LexDiagnostic, Source};
use crate::Span;
use crate::tokens::{Attachment, Token, TokenKind, Trivia, TriviaKind};

#[derive(Clone, Copy)]
pub(super) struct LineContext<'a> {
    pub(super) text: &'a str,
    pub(super) base: usize,
    pub(super) argument: bool,
    pub(super) argument_boundary: bool,
    pub(super) interpolation_depth: usize,
}

pub(super) fn push_whitespace(
    source: &Source<'_>,
    trivia: &mut Vec<Trivia>,
    start: usize,
    end: usize,
) {
    if start < end {
        push_trivia(source, trivia, TriviaKind::Whitespace, start, end);
    }
}

fn push_trivia(
    source: &Source<'_>,
    trivia: &mut Vec<Trivia>,
    kind: TriviaKind,
    start: usize,
    end: usize,
) {
    if source.capture {
        trivia.push(Trivia {
            kind,
            span: Span::new(source.id, start, end),
            text: source.text[start..end].to_owned(),
        });
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "single scanner loop makes byte advancement auditable"
)]
pub(super) fn lex_line(
    source: &Source<'_>,
    context: LineContext<'_>,
    tokens: &mut Vec<Token>,
    trivia: &mut Vec<Trivia>,
    diagnostics: &mut Diagnostics,
    block_comment_start: &mut Option<usize>,
) {
    let LineContext {
        text: line,
        base,
        argument,
        argument_boundary,
        ..
    } = context;
    let initial_tokens = tokens.len();
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if block_comment_start.is_some() {
            if let Some(relative_end) = line[index..].find("*/") {
                let end = index + relative_end + 2;
                push_trivia(
                    source,
                    trivia,
                    TriviaKind::BlockComment,
                    base + index,
                    base + end,
                );
                *block_comment_start = None;
                index = end;
                continue;
            }
            push_trivia(
                source,
                trivia,
                TriviaKind::BlockComment,
                base + index,
                base + line.len(),
            );
            break;
        }
        let start = index;
        match bytes[index] {
            b'"' => {
                index = lex_double_quoted(source, context, start, tokens, trivia, diagnostics);
            }
            b' ' | b'\t' => {
                index += 1;
                while index < bytes.len() && matches!(bytes[index], b' ' | b'\t') {
                    index += 1;
                }
                push_whitespace(source, trivia, base + start, base + index);
            }
            b'#' => {
                push_trivia(
                    source,
                    trivia,
                    TriviaKind::LineComment,
                    base + start,
                    base + bytes.len(),
                );
                break;
            }
            b'/' if bytes.get(index + 1) == Some(&b'/') => {
                if namespace_path_line(source, tokens)
                    && start > 0
                    && !line[..start]
                        .chars()
                        .next_back()
                        .is_some_and(char::is_whitespace)
                {
                    diagnostics.push(|| {
                        LexDiagnostic::error(
                            "L0010",
                            "`//` cannot begin a comment inside a namespace path",
                            Span::new(source.id, base + start, base + start + 2),
                        )
                    });
                }
                push_trivia(
                    source,
                    trivia,
                    TriviaKind::LineComment,
                    base + start,
                    base + bytes.len(),
                );
                break;
            }
            b'/' if bytes.get(index + 1) == Some(&b'*') => {
                if let Some(relative_end) = line[index + 2..].find("*/") {
                    index += relative_end + 4;
                    push_trivia(
                        source,
                        trivia,
                        TriviaKind::BlockComment,
                        base + start,
                        base + index,
                    );
                } else {
                    push_trivia(
                        source,
                        trivia,
                        TriviaKind::BlockComment,
                        base + start,
                        base + line.len(),
                    );
                    *block_comment_start = Some(base + start);
                    break;
                }
            }
            b'b' if bytes.get(index + 1) == Some(&b'\'') => {
                index = lex_single_quoted(source, context, start, start + 2, tokens, diagnostics);
            }
            byte if byte.is_ascii_alphabetic() || byte == b'_' => {
                index += 1;
                while index < bytes.len() {
                    if bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_' {
                        index += 1;
                        continue;
                    }
                    if !is_joiner(bytes[index]) {
                        break;
                    }
                    let joiner_start = index;
                    while index < bytes.len() && is_joiner(bytes[index]) {
                        index += 1;
                    }
                    let unit_start = index;
                    while index < bytes.len()
                        && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_')
                    {
                        index += 1;
                    }
                    if unit_start == index {
                        index = joiner_start;
                        break;
                    }
                    if !bytes[unit_start..index].iter().any(u8::is_ascii_alphabetic) {
                        diagnostics.push(|| {
                            LexDiagnostic::error(
                                "L0005",
                                "identifier joiner cannot introduce a digits-only terminal unit; add spaces for an operator expression",
                                Span::new(source.id, base + joiner_start, base + index),
                            )
                        });
                        break;
                    }
                }
                push_token(
                    source,
                    tokens,
                    TokenKind::Identifier,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            byte if byte.is_ascii_digit() => {
                index = scan_number(bytes, index);
                let text = &line[start..index];
                if is_number(text) {
                    push_token(
                        source,
                        tokens,
                        TokenKind::Number,
                        base + start,
                        base + index,
                        attachment(line, start, index),
                    );
                } else {
                    diagnostics.push(|| {
                        LexDiagnostic::error(
                            "L0009",
                            format!(
                                "invalid numeric literal `{text}`; version one accepts decimal digits, one `.` fraction, `0x` hexadecimal, and `_` between digits"
                            ),
                            Span::new(source.id, base + start, base + index),
                        )
                    });
                }
            }
            b'.' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::Dot,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b';' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::Semicolon,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b',' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::Comma,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'=' => {
                index += 1;
                let kind = if bytes.get(index) == Some(&b'=') {
                    index += 1;
                    TokenKind::Operator
                } else {
                    TokenKind::Assign
                };
                push_token(
                    source,
                    tokens,
                    kind,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b':' => {
                index += 1;
                let kind = if bytes.get(index) == Some(&b':') {
                    index += 1;
                    TokenKind::DoubleColon
                } else {
                    TokenKind::Colon
                };
                push_token(
                    source,
                    tokens,
                    kind,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'|' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::Pipe,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'(' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::OpenParen,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b')' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::CloseParen,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'[' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::OpenBracket,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b']' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::CloseBracket,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'{' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::OpenBrace,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'}' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::CloseBrace,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'\'' => {
                index = lex_single_quoted(source, context, start, start + 1, tokens, diagnostics);
            }
            b'>' if argument_boundary && tokens.len() == initial_tokens
                || expression_start(source, tokens, argument) =>
            {
                if bytes.get(index + 1) == Some(&b'>') {
                    index += 2;
                    if index != bytes.len() {
                        diagnostics.push(|| {
                            LexDiagnostic::error(
                                "L0008",
                                "block string marker `>>` must be the final content on its line",
                                Span::new(source.id, base + start, base + line.len()),
                            )
                        });
                        break;
                    }
                    push_token(
                        source,
                        tokens,
                        TokenKind::BlockString,
                        base + start,
                        base + index,
                        attachment(line, start, index),
                    );
                    break;
                }
                index = bytes.len();
                push_token(
                    source,
                    tokens,
                    TokenKind::TailString,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
                break;
            }
            byte if is_joiner(byte)
                || matches!(
                    byte,
                    b'!' | b'/' | b'<' | b'>' | b'%' | b'&' | b'^' | b'~' | b'@'
                ) =>
            {
                index += 1;
                if index < bytes.len()
                    && ((bytes[index] == byte && matches!(byte, b'+' | b'-' | b'<' | b'>'))
                        || bytes[index] == b'=')
                {
                    index += 1;
                }
                let text = &line[start..index];
                let kind = match text {
                    "++" => TokenKind::Increment,
                    "--" => TokenKind::Decrement,
                    _ => TokenKind::Operator,
                };
                let attached = attachment(line, start, index);
                if text == "/" && namespace_path_line(source, tokens) {
                    let leading_anchor = tokens
                        .last()
                        .is_some_and(|token| matches!(source.spelling(token), "from" | "import"));
                    let compact = if leading_anchor {
                        matches!(attached, Attachment::Right)
                    } else {
                        matches!(attached, Attachment::Both)
                    };
                    if !compact {
                        diagnostics.push(|| {
                            LexDiagnostic::error(
                                "L0011",
                                "namespace path separators must not have surrounding whitespace",
                                Span::new(source.id, base + start, base + index),
                            )
                        });
                    }
                }
                let allowed_left_attachment =
                    matches!(kind, TokenKind::Increment | TokenKind::Decrement)
                        || matches!(text, ">" | ">=")
                        || (text == "/" && namespace_path_line(source, tokens))
                        || text == "@";
                if matches!(attached, Attachment::Left | Attachment::Both)
                    && !allowed_left_attachment
                {
                    diagnostics.push(|| {
                        LexDiagnostic::error(
                            "L0006",
                            format!(
                                "operator `{text}` cannot be left-attached; add a space before it"
                            ),
                            Span::new(source.id, base + start, base + index),
                        )
                    });
                }
                push_token(source, tokens, kind, base + start, base + index, attached);
            }
            _ => {
                let character = line[start..].chars().next().expect("index is in bounds");
                let width = character.len_utf8();
                diagnostics.push(|| {
                    LexDiagnostic::error(
                        "L0001",
                        format!("invalid source character `{character}`"),
                        Span::new(source.id, base + start, base + start + width),
                    )
                });
                index += width;
            }
        }
    }
}

pub(super) fn code_after_comments(
    line: &str,
    indent: usize,
    in_block_comment: bool,
) -> Option<&str> {
    let mut rest = if in_block_comment {
        line
    } else {
        &line[indent..]
    };
    if in_block_comment {
        let end = rest.find("*/")?;
        rest = &rest[end + 2..];
    }
    loop {
        rest = rest.trim_start();
        if rest.is_empty() || rest.starts_with('#') || rest.starts_with("//") {
            return None;
        }
        let Some(after) = rest.strip_prefix("/*") else {
            return Some(rest);
        };
        let end = after.find("*/")?;
        rest = &after[end + 2..];
    }
}

/// Consumes the maximal run a numeric literal could occupy, so a malformed
/// spelling is reported as one literal instead of splitting into a name.
fn scan_number(bytes: &[u8], start: usize) -> usize {
    let index = digit_run(bytes, start);
    if bytes.get(index) == Some(&b'.') && bytes.get(index + 1).is_some_and(u8::is_ascii_digit) {
        return digit_run(bytes, index + 1);
    }
    index
}

fn digit_run(bytes: &[u8], start: usize) -> usize {
    let mut index = start;
    while index < bytes.len() && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_') {
        index += 1;
    }
    index
}

fn is_number(text: &str) -> bool {
    if let Some(digits) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        return is_digit_run(digits, u8::is_ascii_hexdigit);
    }
    match text.split_once('.') {
        Some((whole, fraction)) => {
            is_digit_run(whole, u8::is_ascii_digit) && is_digit_run(fraction, u8::is_ascii_digit)
        }
        None => is_digit_run(text, u8::is_ascii_digit),
    }
}

fn is_digit_run(text: &str, admitted: fn(&u8) -> bool) -> bool {
    !text.is_empty()
        && !text.starts_with('_')
        && !text.ends_with('_')
        && !text.contains("__")
        && text.bytes().all(|byte| admitted(&byte) || byte == b'_')
}

fn is_joiner(byte: u8) -> bool {
    matches!(byte, b'+' | b'-' | b'*' | b'%' | b'<' | b'>')
}

fn expression_start(source: &Source<'_>, tokens: &[Token], argument: bool) -> bool {
    let end = if argument {
        tokens.iter().rposition(|token| {
            !matches!(
                token.kind,
                TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent
            )
        })
    } else {
        tokens.len().checked_sub(1)
    };
    end.is_none_or(|index| {
        let token = &tokens[index];
        matches!(
            token.kind,
            TokenKind::Newline
                | TokenKind::Indent
                | TokenKind::Dedent
                | TokenKind::Assign
                | TokenKind::Semicolon
                | TokenKind::Comma
                | TokenKind::OpenParen
                | TokenKind::OpenBracket
                | TokenKind::OpenBrace
                | TokenKind::Operator
        ) || token.kind == TokenKind::Identifier
            && source.spelling(token) == "return"
            && tokens[..index].last().is_none_or(|previous| {
                matches!(
                    previous.kind,
                    TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent
                )
            })
    })
}

fn namespace_path_line(source: &Source<'_>, tokens: &[Token]) -> bool {
    tokens
        .iter()
        .rev()
        .take_while(|token| token.kind != TokenKind::Newline)
        .filter(|token| !matches!(token.kind, TokenKind::Indent | TokenKind::Dedent))
        .last()
        .is_some_and(|token| matches!(source.spelling(token), "namespace" | "from" | "import"))
}

pub(super) fn push_token(
    source: &Source<'_>,
    tokens: &mut Vec<Token>,
    kind: TokenKind,
    start: usize,
    end: usize,
    attachment: Attachment,
) {
    tokens.push(Token {
        kind,
        span: Span::new(source.id, start, end),
        text: if source.capture {
            source.text[start..end].to_owned()
        } else {
            String::new()
        },
        attachment,
    });
}

pub(super) fn attachment(line: &str, start: usize, end: usize) -> Attachment {
    let left = start > 0 && !line.as_bytes()[start - 1].is_ascii_whitespace();
    let right = end < line.len() && !line.as_bytes()[end].is_ascii_whitespace();
    match (left, right) {
        (false, false) => Attachment::Detached,
        (true, false) => Attachment::Left,
        (false, true) => Attachment::Right,
        (true, true) => Attachment::Both,
    }
}

pub(super) fn extend_token(source: &Source<'_>, token: &mut Token, end: usize) {
    if source.capture {
        token.text.push_str(&source.text[token.span.end..end]);
    }
    token.span.end = end;
}
