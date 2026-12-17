//! Source-oriented YAML, before schema resolution, map insertion or alias expansion.
//! The parser owns syntax and decoding. A forward-only cursor recovers token extents
//! it does not report (notably quotes, node properties and block scalar headers).

use yaml_rust2::parser::{Event, Parser};
use yaml_rust2::scanner::{Marker, TScalarStyle};

#[derive(Debug)]
pub struct Source<'a> {
    pub source: &'a str,
    pub lines: Vec<usize>,
}

#[derive(Debug, Default)]
pub struct PositionedEvent<'a> {
    pub kind: &'static str,
    pub style: &'static str,
    pub text: String,
    pub tag: &'a str,
    pub anchor: usize,
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug)]
pub struct Failure {
    pub problem: &'static str,
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl Failure {
    fn at(problem: &'static str, message: &str, line: usize, column: usize) -> Self {
        Self {
            problem,
            message: message.into(),
            line,
            column,
        }
    }
}

fn location(lines: &[usize], offset: usize) -> (usize, usize) {
    let line = lines.partition_point(|&start| start <= offset);
    (line, offset - lines[line - 1] + 1)
}

// Markers are character-based except that the scanner's block-scalar fast path
// advances its absolute index by UTF-8 bytes. Rebase each mark on its physical line.
fn offset(lines: &[usize], length: usize, mark: Marker) -> usize {
    lines
        .get(mark.line() - 1)
        .map_or(length, |start| (start + mark.col()).min(length))
}

//# SECURITY-BEGIN [documents.yaml-events]
/// Scan a UTF-8 stream into the caller's event buffer without first collecting
/// another copy of the events. Only a complete stream ends in `end-stream`.
///
/// # Errors
/// Events emitted before a failure are a diagnostic prefix, not a valid stream.
pub fn scan<'a>(
    input: &'a [u8],
    max_depth: usize,
    max_bytes: usize,
    max_events: usize,
    max_lines: usize,
    mut emit: impl FnMut(PositionedEvent<'a>),
) -> Result<Source<'a>, Failure> {
    if input.len() > max_bytes {
        return Err(Failure::at("limit", "YAML byte limit exceeded", 1, 1));
    }
    if max_depth > super::MAXIMUM_YAML_DEPTH || max_lines == 0 {
        return Err(Failure::at(
            "limit",
            "invalid YAML depth or line limit",
            1,
            1,
        ));
    }
    let input = input.strip_prefix(b"\xef\xbb\xbf").unwrap_or(input);
    let source = input.utf8_chunks().next().map_or("", |chunk| chunk.valid());
    let (lines, length) = index_lines(source, max_lines)?;
    if source.len() != input.len() {
        let (line, column) = location(&lines, length);
        return Err(Failure::at("encoding", "expected UTF-8", line, column));
    }

    let mut parser = Parser::new_from_str(source);
    let mut cursor = Cursor {
        rest: source,
        pos: 0,
    };
    let mut stack = Vec::new();
    let mut count = 0;
    let mut last_anchor = 0;
    let mut previous_document = 0;
    loop {
        let (event, mark) = parser.next_token().map_err(|error| {
            let (line, column) = location(&lines, offset(&lines, length, *error.marker()));
            // yaml-rust2 0.10.4 exposes no error kinds. Recheck both messages on upgrades.
            let problem = match error.info() {
                "recursion limit exceeded" => "limit",
                "while parsing node, found unknown anchor" => "unknown-alias",
                _ => "syntax",
            };
            Failure::at(problem, error.info(), line, column)
        })?;
        let marked = offset(&lines, length, mark);
        if count == max_events {
            let (line, column) = location(&lines, marked);
            return Err(Failure::at(
                "limit",
                "YAML event limit exceeded",
                line,
                column,
            ));
        }
        let mut item = cursor.position(event, marked, &mut stack);
        (item.line, item.column) = location(&lines, item.start);
        if stack.len() > max_depth {
            return Err(Failure::at(
                "limit",
                "YAML nesting limit exceeded",
                item.line,
                item.column,
            ));
        }
        // The pull parser assigns successive IDs but, unlike its recursive loader,
        // does not discard named anchors at document boundaries.
        if item.kind == "document" {
            previous_document = last_anchor;
        } else if item.kind == "alias" && item.anchor <= previous_document {
            return Err(Failure::at(
                "unknown-alias",
                "alias refers to another document",
                item.line,
                item.column,
            ));
        }
        last_anchor = last_anchor.max(item.anchor);
        let done = item.kind == "end-stream";
        emit(item);
        count += 1;
        if done {
            return Ok(Source { source, lines });
        }
    }
}

fn index_lines(source: &str, max_lines: usize) -> Result<(Vec<usize>, usize), Failure> {
    let mut lines = vec![0];
    let mut chars = source.chars().peekable();
    let mut length = 0;
    while let Some(ch) = chars.next() {
        length += 1;
        if ch == '\r' || ch == '\n' {
            if ch == '\r' && chars.next_if_eq(&'\n').is_some() {
                length += 1;
            }
            if lines.len() == max_lines {
                return Err(Failure::at(
                    "limit",
                    "YAML line limit exceeded",
                    lines.len() + 1,
                    1,
                ));
            }
            lines.push(length);
        } else if matches!(ch, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{7f}'..='\u{84}' | '\u{86}'..='\u{9f}' | '\u{fffe}' | '\u{ffff}')
        {
            // In particular a raw NUL must not silently terminate the parser.
            return Err(Failure::at(
                "syntax",
                "invalid YAML character",
                lines.len(),
                length - lines[lines.len() - 1],
            ));
        }
    }
    Ok((lines, length))
}
//# SECURITY-END [documents.yaml-events]

struct Collection {
    flow: bool,
    mapping: bool,
    value: bool,
}

struct Cursor<'a> {
    rest: &'a str,
    pos: usize,
}

fn space(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\r' | '\n')
}

impl<'a> Cursor<'a> {
    fn bump(&mut self) -> Option<char> {
        let mut chars = self.rest.chars();
        let ch = chars.next()?;
        self.rest = chars.as_str();
        self.pos += 1;
        Some(ch)
    }

    fn eat(&mut self, ch: char) -> bool {
        self.rest.starts_with(ch) && self.bump().is_some()
    }

    fn skip(&mut self, matches: impl Fn(char) -> bool) {
        while self.rest.starts_with(&matches) {
            self.bump();
        }
    }

    fn trivia(&mut self) {
        self.skip(space);
        while self.eat('#') {
            self.skip(|ch| !matches!(ch, '\r' | '\n'));
            self.skip(space);
        }
    }

    fn indicator(&mut self, text: &str) -> bool {
        if let Some(tail) = self.rest.strip_prefix(text)
            && (tail.is_empty() || tail.starts_with(space))
        {
            self.rest = tail;
            self.pos += text.len();
            return true;
        }
        false
    }

    fn word(&mut self) -> &'a str {
        let start = self.rest;
        if self.rest.starts_with("!<") {
            self.skip(|ch| ch != '>');
            self.eat('>');
        } else {
            self.skip(|ch| !space(ch) && !",[]{}\u{feff}".contains(ch));
        }
        &start[..start.len() - self.rest.len()]
    }

    // Skip only punctuation already accounted for by the enclosing parser event.
    fn separator(&mut self, parent: Option<&mut Collection>) {
        self.trivia();
        let Some(parent) = parent else { return };
        if parent.flow && !parent.value && self.eat(',') {
            self.trivia();
        }
        if parent.mapping {
            if parent.value {
                self.eat(':');
            } else {
                self.indicator("?");
            }
            parent.value = !parent.value;
        } else if !parent.flow {
            self.indicator("-");
        }
    }

    fn position(
        &mut self,
        event: Event,
        marked: usize,
        stack: &mut Vec<Collection>,
    ) -> PositionedEvent<'a> {
        let mut item = PositionedEvent::default();
        match event {
            Event::StreamStart => item.kind = "stream",
            Event::StreamEnd => {
                item.kind = "end-stream";
                item.start = marked;
                item.end = marked;
                return item;
            }
            Event::DocumentStart => {
                self.trivia();
                while self.indicator("...") || self.rest.starts_with('%') {
                    self.skip(|ch| !matches!(ch, '\r' | '\n'));
                    self.trivia();
                }
                item.kind = "document";
                item.start = self.pos;
                self.indicator("---");
            }
            Event::DocumentEnd => {
                self.trivia();
                item.kind = "end-document";
                item.start = self.pos;
                self.indicator("...");
            }
            Event::MappingEnd | Event::SequenceEnd => {
                let frame = stack.pop().expect("parser pairs collection events");
                item.kind = if frame.mapping { "end-map" } else { "end-list" };
                if frame.flow {
                    self.trivia();
                    if self.eat(',') {
                        self.trivia();
                    }
                }
                item.start = self.pos;
                if frame.flow {
                    self.bump();
                }
            }
            Event::Alias(id) => {
                self.separator(stack.last_mut());
                self.trivia();
                item.start = self.pos;
                item.kind = "alias";
                item.anchor = id;
                self.word();
            }
            Event::MappingStart(id, ref tag)
            | Event::SequenceStart(id, ref tag)
            | Event::Scalar(_, _, id, ref tag) => {
                self.separator(stack.last_mut());
                let empty = matches!(&event, Event::Scalar(text, TScalarStyle::Plain, ..) if text.is_empty());
                let properties = usize::from(id != 0) + usize::from(tag.is_some());
                if !empty || properties != 0 {
                    self.trivia();
                }
                item.start = self.pos;
                item.anchor = id;
                for _ in 0..properties {
                    self.trivia();
                    let property = self.word();
                    if property.starts_with('!') {
                        item.tag = property;
                    }
                }
                if properties != 0 && !empty {
                    self.trivia();
                }
                if let Event::Scalar(text, style, ..) = event {
                    item.kind = "scalar";
                    item.style = self.scalar(style, &text);
                    item.text = text;
                } else {
                    let mapping = matches!(event, Event::MappingStart(..));
                    item.kind = if mapping { "map" } else { "list" };
                    // Implicit maps can start with a collection as their first key.
                    // Their marker points at the colon, not the opening delimiter.
                    let flow = self.pos == marked && self.eat(if mapping { '{' } else { '[' });
                    stack.push(Collection {
                        flow,
                        mapping,
                        value: false,
                    });
                }
            }
            Event::Nothing => unreachable!("the pull parser emits concrete events"),
        }
        item.end = self.pos;
        item
    }

    fn scalar(&mut self, style: TScalarStyle, text: &str) -> &'static str {
        match style {
            TScalarStyle::SingleQuoted | TScalarStyle::DoubleQuoted => {
                let single = style == TScalarStyle::SingleQuoted;
                self.bump();
                while let Some(ch) = self.bump() {
                    match ch {
                        '\'' if single && !self.eat('\'') => break,
                        '"' if !single => break,
                        '\\' if !single => {
                            self.bump();
                        }
                        _ => {}
                    }
                }
                if single { "single" } else { "double" }
            }
            TScalarStyle::Plain => {
                self.content(text);
                "plain"
            }
            TScalarStyle::Literal | TScalarStyle::Folded => {
                self.skip(|ch| !matches!(ch, '\r' | '\n'));
                self.content(text);
                // Trailing breaks belong to the source even when chomping removed
                // them from the value. Leave the next line's indentation alone.
                loop {
                    let spaces = self
                        .rest
                        .bytes()
                        .take_while(|&b| b == b' ' || b == b'\t')
                        .count();
                    let tail = &self.rest[spaces..];
                    if !tail.is_empty() && !tail.starts_with(['\r', '\n']) {
                        break;
                    }
                    self.rest = tail;
                    self.pos += spaces;
                    if self.bump().is_none() {
                        break;
                    }
                }
                if style == TScalarStyle::Literal {
                    "literal"
                } else {
                    "folded"
                }
            }
        }
    }

    // Folding can change whitespace but never the sequence of non-space scalars.
    // Counting just those characters avoids guessing where a colon or '#' is data.
    fn content(&mut self, text: &str) {
        for ch in text.chars() {
            if !space(ch) {
                self.skip(space);
                self.bump();
            }
        }
    }
}
