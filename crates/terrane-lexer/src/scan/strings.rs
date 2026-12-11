use super::line::{LineContext, attachment, lex_line, push_token};
use super::{Diagnostics, LexDiagnostic, Source};
use crate::Span;
use crate::tokens::{Attachment, Token, TokenKind, Trivia};

pub(super) fn lex_single_quoted(
    source: &Source<'_>,
    context: LineContext<'_>,
    start: usize,
    body_start: usize,
    tokens: &mut Vec<Token>,
    diagnostics: &mut Diagnostics,
) -> usize {
    let LineContext {
        text: line, base, ..
    } = context;
    let bytes = line.as_bytes();
    let bytes_literal = body_start - start == 2;
    let mut index = body_start;
    while index < bytes.len() {
        match bytes[index] {
            b'\'' => {
                let end = index + 1;
                if bytes_literal
                    && source.capture
                    && let Err((escape_start, escape_end)) =
                        unescape_bytes(&line[body_start..index])
                {
                    diagnostics.push(|| {
                        LexDiagnostic::error(
                            "L0012",
                            "invalid bytes escape; use `\\\\`, `\\'`, `\\n`, `\\r`, `\\t`, `\\0`, or `\\xHH`",
                            Span::new(source.id, base + body_start + escape_start, base + body_start + escape_end),
                        )
                    });
                }
                push_token(
                    source,
                    tokens,
                    TokenKind::String,
                    base + start,
                    base + end,
                    attachment(line, start, end),
                );
                return end;
            }
            b'\\' => index += 2,
            _ => index += 1,
        }
    }
    diagnostics.push(|| {
        LexDiagnostic::error(
            "L0007",
            if bytes_literal {
                "unterminated bytes literal"
            } else {
                "unterminated string literal"
            },
            Span::new(source.id, base + start, base + bytes.len()),
        )
    });
    bytes.len()
}

#[expect(
    clippy::too_many_lines,
    reason = "keep the interpolation emission loop together"
)]
pub(super) fn lex_double_quoted(
    source: &Source<'_>,
    context: LineContext<'_>,
    start: usize,
    tokens: &mut Vec<Token>,
    trivia: &mut Vec<Trivia>,
    diagnostics: &mut Diagnostics,
) -> usize {
    let LineContext {
        text: line,
        base,
        interpolation_depth,
        ..
    } = context;
    let bytes = line.as_bytes();
    let (end, has_interpolation) = match scan_double_quoted(bytes, start, interpolation_depth) {
        Ok(boundary) => boundary,
        Err(error) => {
            diagnostics.push(|| {
                LexDiagnostic::error(
                    error.code,
                    error.message,
                    Span::new(
                        source.id,
                        base + error.at,
                        base + (error.at + 1).min(bytes.len()),
                    ),
                )
            });
            return error.recovery.unwrap_or(bytes.len());
        }
    };
    if !has_interpolation {
        push_token(
            source,
            tokens,
            TokenKind::String,
            base + start,
            base + end,
            attachment(line, start, end),
        );
        if let Err((relative_start, relative_end)) = validate_double_string(&line[start..end]) {
            diagnostics.push(|| {
                LexDiagnostic::error(
                    "L0013",
                    "invalid escape in double-quoted string",
                    Span::new(
                        source.id,
                        base + start + relative_start,
                        base + start + relative_end,
                    ),
                )
            });
        }
        return end;
    }
    push_token(
        source,
        tokens,
        TokenKind::StringStart,
        base + start,
        base + start + 1,
        Attachment::Right,
    );
    let content_end = end - 1;
    let mut part = start + 1;
    let mut scan = part;
    while scan < content_end {
        if bytes[scan] == b'\\' {
            scan = skip_double_escape(bytes, scan);
            continue;
        }
        if matches!(bytes[scan], b'{' | b'}') && bytes.get(scan + 1) == Some(&bytes[scan]) {
            scan += 2;
            continue;
        }
        if bytes[scan] != b'{' {
            scan += 1;
            continue;
        }
        if part < scan {
            push_double_fragment(source, line, base, part, scan, tokens, diagnostics);
        }
        push_token(
            source,
            tokens,
            TokenKind::InterpolationOpen,
            base + scan,
            base + scan + 1,
            Attachment::Right,
        );
        let expr_start = scan + 1;
        let close = scan_interpolation_close(bytes, expr_start, interpolation_depth + 1)
            .expect("the quote boundary scan validated this interpolation");
        let before = tokens.len();
        let mut nested_comment = None;
        lex_line(
            source,
            LineContext {
                text: &line[expr_start..close],
                base: base + expr_start,
                argument: false,
                argument_boundary: false,
                interpolation_depth: interpolation_depth + 1,
            },
            tokens,
            trivia,
            diagnostics,
            &mut nested_comment,
        );
        for selector_index in before..tokens.len().saturating_sub(1) {
            if source.spelling(&tokens[selector_index]) == "!"
                && source.spelling(&tokens[selector_index + 1]) == ":"
                && tokens[selector_index].span.end == tokens[selector_index + 1].span.start
            {
                tokens[selector_index].kind = TokenKind::RenderingSelector;
            }
        }
        push_token(
            source,
            tokens,
            TokenKind::InterpolationClose,
            base + close,
            base + close + 1,
            Attachment::Left,
        );
        scan = close + 1;
        part = scan;
    }
    if part < content_end {
        push_double_fragment(source, line, base, part, content_end, tokens, diagnostics);
    }
    push_token(
        source,
        tokens,
        TokenKind::StringEnd,
        base + content_end,
        base + end,
        Attachment::Left,
    );
    end
}

/// Strips the common payload indentation from block-string text.
#[must_use]
pub fn block_string(text: &str) -> String {
    let mut lines = text.lines();
    let first = lines.next().unwrap_or_default();
    if !first.trim().is_empty() {
        return first.to_owned();
    }
    let indent = lines
        .clone()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    let mut output = String::with_capacity(text.len());
    for (index, line) in lines.enumerate() {
        if index != 0 {
            output.push('\n');
        }
        output.push_str(line.get(indent..).unwrap_or_default());
    }
    output
}

/// Decodes a complete valid single- or double-quoted string literal.
#[must_use]
pub fn string_literal_value(text: &str) -> String {
    if text.len() < 2 {
        return text.to_owned();
    }
    let quote = text.as_bytes()[0];
    if !matches!(quote, b'\'' | b'"') || text.as_bytes().last() != Some(&quote) {
        return text.to_owned();
    }
    let body = &text[1..text.len() - 1];
    if quote == b'\'' {
        let mut output = String::with_capacity(body.len());
        let mut chars = body.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some('\\') | None => output.push('\\'),
                    Some('\'') => output.push('\''),
                    Some(other) => {
                        output.push('\\');
                        output.push(other);
                    }
                }
            } else {
                output.push(ch);
            }
        }
        output
    } else {
        interpreted_text(body)
    }
}

/// Decodes double-string fragment escapes and doubled braces.
#[must_use]
pub fn interpreted_text(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '{' && chars.peek() == Some(&'{') {
            chars.next();
            output.push('{');
        } else if ch == '}' && chars.peek() == Some(&'}') {
            chars.next();
            output.push('}');
        } else if ch == '\\' {
            match chars.next() {
                Some('\\') | None => output.push('\\'),
                Some('\'') => output.push('\''),
                Some('"') => output.push('"'),
                Some('n') => output.push('\n'),
                Some('r') => output.push('\r'),
                Some('t') => output.push('\t'),
                Some('0') => output.push('\0'),
                Some('u') if chars.next() == Some('{') => {
                    let mut digits = 0usize;
                    let mut value = Some(0u32);
                    while let Some(next) = chars.next_if(|next| *next != '}') {
                        digits += 1;
                        value = value.and_then(|value| {
                            value.checked_mul(16)?.checked_add(next.to_digit(16)?)
                        });
                    }
                    if chars.next() == Some('}')
                        && (1..=6).contains(&digits)
                        && let Some(decoded) = value.and_then(char::from_u32)
                    {
                        output.push(decoded);
                    }
                }
                Some(other) => {
                    output.push('\\');
                    output.push(other);
                }
            }
        } else {
            output.push(ch);
        }
    }
    output
}

fn validate_double_string(text: &str) -> Result<(), (usize, usize)> {
    validate_double_fragment(&text[1..text.len() - 1]).map_err(|(start, end)| (start + 1, end + 1))
}

#[derive(Clone, Copy, Debug)]
struct QuotedScanFailure {
    code: &'static str,
    at: usize,
    message: &'static str,
    recovery: Option<usize>,
}

type QuotedScanError = QuotedScanFailure;

impl QuotedScanFailure {
    fn new(code: &'static str, at: usize, message: &'static str) -> Self {
        Self {
            code,
            at,
            message,
            recovery: None,
        }
    }

    fn at_interpolation(mut self, open: usize) -> Self {
        if self.code == "L0007" {
            self.recovery = Some(self.at + 1);
            self.code = "L0014";
            self.at = open;
            self.message = "unterminated string interpolation";
        }
        self
    }
}

fn recover_double_quote(bytes: &[u8], start: usize) -> Option<usize> {
    // Recovery ignores the semantic depth limit, but remains iterative. Do not
    // mistake an inner literal's delimiter for the outer string's boundary.
    let mut modes = vec![None::<usize>];
    let mut cursor = start + 1;
    while cursor < bytes.len() {
        let string = modes.last().is_some_and(Option::is_none);
        match bytes[cursor] {
            b'\\' if string => cursor = skip_double_escape(bytes, cursor),
            b'"' if string => {
                modes.pop();
                cursor += 1;
                if modes.is_empty() {
                    return Some(cursor);
                }
            }
            b'{' | b'}' if string && bytes.get(cursor + 1) == Some(&bytes[cursor]) => cursor += 2,
            b'{' if string => {
                modes.push(Some(0));
                cursor += 1;
            }
            b'/' if !string && bytes.get(cursor + 1) == Some(&b'*') => {
                cursor += 2;
                while cursor + 1 < bytes.len() && &bytes[cursor..cursor + 2] != b"*/" {
                    cursor += 1;
                }
                if cursor + 1 >= bytes.len() {
                    return None;
                }
                cursor += 2;
            }
            b'#' if !string => return None,
            b'/' if !string && bytes.get(cursor + 1) == Some(&b'/') => return None,
            b'"' => {
                modes.push(None);
                cursor += 1;
            }
            b'\'' if !string => {
                cursor += 1;
                while cursor < bytes.len() && bytes[cursor] != b'\'' {
                    cursor += if bytes[cursor] == b'\\' { 2 } else { 1 };
                }
                cursor = (cursor + 1).min(bytes.len());
            }
            b'{' if !string => {
                *modes.last_mut()?.as_mut()? += 1;
                cursor += 1;
            }
            b'}' if !string => {
                let braces = modes.last_mut()?.as_mut()?;
                if *braces == 0 {
                    modes.pop();
                } else {
                    *braces -= 1;
                }
                cursor += 1;
            }
            _ => cursor += 1,
        }
    }
    None
}

fn skip_double_escape(bytes: &[u8], start: usize) -> usize {
    if bytes.get(start + 1) == Some(&b'u') && bytes.get(start + 2) == Some(&b'{') {
        let mut end = start + 3;
        while end < bytes.len() && !matches!(bytes[end], b'}' | b'"') {
            end += 1;
        }
        end + usize::from(bytes.get(end) == Some(&b'}'))
    } else {
        (start + 2).min(bytes.len())
    }
}

/// Boundary discovery and token emission use the same scanner. Recursion is
/// bounded by the two-interpolating-level contract, not by the native stack.
fn scan_double_quoted(
    bytes: &[u8],
    start: usize,
    depth: usize,
) -> Result<(usize, bool), QuotedScanError> {
    let mut cursor = start + 1;
    let mut interpolated = false;
    while cursor < bytes.len() {
        match bytes[cursor] {
            b'\\' => cursor = skip_double_escape(bytes, cursor),
            b'"' => return Ok((cursor + 1, interpolated)),
            b'{' | b'}' if bytes.get(cursor + 1) == Some(&bytes[cursor]) => cursor += 2,
            b'{' => {
                if depth >= 2 {
                    let mut error = QuotedScanFailure::new(
                        "L0015",
                        cursor,
                        "string interpolation may nest at most two levels",
                    );
                    error.recovery = recover_double_quote(bytes, start);
                    return Err(error);
                }
                interpolated = true;
                cursor = match scan_interpolation_close(bytes, cursor + 1, depth + 1) {
                    Ok(close) => close + 1,
                    Err(mut error) => {
                        error.recovery = recover_double_quote(bytes, start).or(error.recovery);
                        return Err(error);
                    }
                };
            }
            b'}' => {
                let mut error = QuotedScanFailure::new(
                    "L0014",
                    cursor,
                    "literal `}` in a double-quoted string must be doubled",
                );
                error.recovery = recover_double_quote(bytes, start);
                return Err(error);
            }
            _ => cursor += 1,
        }
    }
    Err(QuotedScanFailure::new(
        "L0007",
        start,
        "unterminated string literal",
    ))
}

fn scan_interpolation_close(
    bytes: &[u8],
    start: usize,
    depth: usize,
) -> Result<usize, QuotedScanError> {
    let open = start.saturating_sub(1);
    let mut cursor = start;
    let mut braces = 0usize;
    let mut grouping = 0usize;
    while cursor < bytes.len() {
        match bytes[cursor] {
            b'"' => {
                cursor = scan_double_quoted(bytes, cursor, depth)
                    .map_err(|error| error.at_interpolation(open))?
                    .0;
            }
            b'\'' => {
                cursor += 1;
                while cursor < bytes.len() && bytes[cursor] != b'\'' {
                    cursor += if bytes[cursor] == b'\\' { 2 } else { 1 };
                }
                if cursor >= bytes.len() {
                    return Err(QuotedScanFailure::new(
                        "L0014",
                        open,
                        "unterminated string interpolation",
                    ));
                }
                cursor += 1;
            }
            b'/' if bytes.get(cursor + 1) == Some(&b'*') => {
                let mut comments = 1usize;
                cursor += 2;
                while cursor < bytes.len() && comments > 0 {
                    if bytes.get(cursor..cursor + 2) == Some(b"/*") {
                        comments += 1;
                        cursor += 2;
                    } else if bytes.get(cursor..cursor + 2) == Some(b"*/") {
                        comments -= 1;
                        cursor += 2;
                    } else {
                        cursor += 1;
                    }
                }
            }
            b'#' => break,
            b'/' if bytes.get(cursor + 1) == Some(&b'/') => break,
            b'{' => {
                braces += 1;
                cursor += 1;
            }
            b'}' if braces == 0 && grouping == 0 => return Ok(cursor),
            b'}' => {
                braces = braces.saturating_sub(1);
                cursor += 1;
            }
            b'(' | b'[' => {
                grouping += 1;
                cursor += 1;
            }
            b')' | b']' => {
                grouping = grouping.saturating_sub(1);
                cursor += 1;
            }
            _ => cursor += 1,
        }
    }
    Err(QuotedScanFailure::new(
        "L0014",
        open,
        "unterminated string interpolation",
    ))
}

fn push_double_fragment(
    source: &Source<'_>,
    line: &str,
    base: usize,
    start: usize,
    end: usize,
    tokens: &mut Vec<Token>,
    diagnostics: &mut Diagnostics,
) {
    if let Err((relative_start, relative_end)) = validate_double_fragment(&line[start..end]) {
        diagnostics.push(|| {
            LexDiagnostic::error(
                "L0013",
                "invalid escape in double-quoted string",
                Span::new(
                    source.id,
                    base + start + relative_start,
                    base + start + relative_end,
                ),
            )
        });
    }
    push_token(
        source,
        tokens,
        TokenKind::StringText,
        base + start,
        base + end,
        Attachment::Detached,
    );
}

fn validate_double_fragment(text: &str) -> Result<(), (usize, usize)> {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'\\' {
            index += 1;
            continue;
        }
        let start = index;
        index += 1;
        match bytes.get(index).copied() {
            Some(b'\\' | b'\'' | b'"' | b'n' | b'r' | b't' | b'0') => index += 1,
            Some(b'u') if bytes.get(index + 1) == Some(&b'{') => {
                index += 2;
                let digits = index;
                while bytes.get(index).is_some_and(u8::is_ascii_hexdigit) {
                    index += 1;
                }
                let valid = index > digits
                    && index - digits <= 6
                    && bytes.get(index) == Some(&b'}')
                    && std::str::from_utf8(&bytes[digits..index])
                        .ok()
                        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                        .and_then(char::from_u32)
                        .is_some();
                if !valid {
                    return Err((start, (index + 1).min(bytes.len())));
                }
                index += 1;
            }
            _ => return Err((start, (index + 1).min(bytes.len()))),
        }
    }
    Ok(())
}

/// Decodes the contents of a byte string literal.
///
/// # Errors
/// Returns the byte range of the first invalid escape.
pub fn unescape_bytes(value: &str) -> Result<Vec<u8>, (usize, usize)> {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'\\' {
            output.push(bytes[index]);
            index += 1;
            continue;
        }
        let start = index;
        index += 1;
        match bytes.get(index).copied() {
            Some(b'\\') => output.push(b'\\'),
            Some(b'\'') => output.push(b'\''),
            Some(b'n') => output.push(b'\n'),
            Some(b'r') => output.push(b'\r'),
            Some(b't') => output.push(b'\t'),
            Some(b'0') => output.push(0),
            Some(b'x') => {
                let end = (index + 3).min(bytes.len());
                let [high, low] = &bytes[index + 1..end] else {
                    return Err((start, end));
                };
                let (Some(high), Some(low)) = (hex_digit(*high), hex_digit(*low)) else {
                    return Err((start, end));
                };
                output.push((high << 4) | low);
                index += 2;
            }
            Some(_) => return Err((start, index + 1)),
            None => return Err((start, index)),
        }
        index += 1;
    }
    Ok(output)
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}
