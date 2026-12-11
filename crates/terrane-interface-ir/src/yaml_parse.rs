use serde_json::{Map, Value};
use yaml_rust2::parser::{Event, Parser};
use yaml_rust2::scanner::{Marker, ScanError, Scanner, TScalarStyle, TokenType};

pub(crate) const MAX_DEPTH: usize = 128;

enum Frame {
    Sequence(Vec<Value>),
    Mapping {
        values: Map<String, Value>,
        key: Option<String>,
    },
}

pub(crate) fn parse(input: &str) -> Result<Value, String> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    // The scanner uses a NUL sentinel for end of input; a raw NUL must not hide trailing data.
    if input.contains('\0') {
        return Err(
            "YAML cannot contain a raw NUL character; use an escape inside a double-quoted string"
                .into(),
        );
    }
    // Directives are consumed by the parser, not emitted as events. Only a `%` at
    // the start of a line can be a directive; let the scanner distinguish those
    // tokens from text inside multiline scalars.
    if input.split(['\n', '\r']).any(|line| line.starts_with('%')) {
        let mut scanner = Scanner::new(input.chars());
        while let Some(token) = scanner.next_token().map_err(|error| error.to_string())? {
            if matches!(
                token.1,
                TokenType::VersionDirective(..) | TokenType::TagDirective(..)
            ) {
                return Err(at(token.0, "YAML directives are not supported"));
            }
        }
    }

    // Pull events directly: Parser::load recursively walks containers and would
    // keep parsing even after an event receiver has rejected the document.
    let mut parser = Parser::new_from_str(input);
    let mut frames = Vec::new();
    let mut root = None;
    loop {
        let (event, marker) = parser.next_token().map_err(|error| parser_error(&error))?;
        let value = match event {
            Event::StreamStart | Event::DocumentEnd => continue,
            Event::DocumentStart => {
                if root.is_some() {
                    return Err(at(marker, "expected a single YAML document, found another"));
                }
                continue;
            }
            Event::StreamEnd => {
                return root.ok_or_else(|| at(marker, "expected a YAML document"));
            }
            Event::Alias(_) => return Err(at(marker, "YAML aliases are not supported")),
            Event::Scalar(value, style, anchor, tag) => {
                check_properties(marker, anchor, tag.is_some())?;
                if style == TScalarStyle::Plain && value.is_empty() {
                    return Err(at(
                        marker,
                        "implicit empty YAML scalar; use quotes for an empty string",
                    ));
                }
                if style == TScalarStyle::Plain
                    && value == "<<"
                    && matches!(frames.last(), Some(Frame::Mapping { key: None, .. }))
                {
                    return Err(at(marker, "YAML merge keys are not supported"));
                }
                Value::String(value)
            }
            Event::SequenceStart(anchor, ref tag) | Event::MappingStart(anchor, ref tag) => {
                check_properties(marker, anchor, tag.is_some())?;
                if matches!(frames.last(), Some(Frame::Mapping { key: None, .. })) {
                    return Err(at(marker, "YAML map keys must be scalar strings"));
                }
                if frames.len() == MAX_DEPTH {
                    return Err(at(
                        marker,
                        format_args!("YAML depth limit of {MAX_DEPTH} exceeded"),
                    ));
                }
                frames.push(if matches!(event, Event::SequenceStart(..)) {
                    Frame::Sequence(Vec::new())
                } else {
                    Frame::Mapping {
                        values: Map::new(),
                        key: None,
                    }
                });
                continue;
            }
            Event::SequenceEnd | Event::MappingEnd => {
                match frames.pop().expect("container started") {
                    Frame::Sequence(values) => Value::Array(values),
                    Frame::Mapping { values, .. } => Value::Object(values),
                }
            }
            Event::Nothing => unreachable!("the parser never emits a Nothing event"),
        };
        match frames.last_mut() {
            Some(Frame::Sequence(values)) => values.push(value),
            Some(Frame::Mapping { values, key }) => {
                if let Some(name) = key.take() {
                    values.insert(name, value);
                } else {
                    let Value::String(name) = value else {
                        unreachable!("collections were rejected at key position");
                    };
                    if values.contains_key(&name) {
                        return Err(at(marker, format_args!("duplicate YAML map key {name:?}")));
                    }
                    *key = Some(name);
                }
            }
            None => root = Some(value),
        }
    }
}

fn check_properties(marker: Marker, anchor: usize, tagged: bool) -> Result<(), String> {
    if tagged {
        return Err(at(marker, "explicit YAML tags are not supported"));
    }
    if anchor != 0 {
        return Err(at(marker, "YAML anchors are not supported"));
    }
    Ok(())
}

fn parser_error(error: &ScanError) -> String {
    // The parser errors before emitting an Alias event when no anchor is defined.
    if error.info() == "while parsing node, found unknown anchor" {
        at(*error.marker(), "YAML aliases are not supported")
    } else {
        error.to_string()
    }
}

fn at(marker: Marker, message: impl std::fmt::Display) -> String {
    format!("YAML at {}:{}: {message}", marker.line(), marker.col() + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rejects(input: &str, reason: &str) {
        let error = parse(input).unwrap_err();
        assert!(
            error.contains(reason),
            "{input:?}: expected {reason:?}, got {error:?}"
        );
    }

    #[test]
    fn scalars_stay_strings_in_every_style() {
        let input = "\n# leading comment\n---\ntrue: [true, null, 42, ~, '', \"\", {}]\n\"\": keep\nsingle: 'one''s'\ndouble: \"a\\nb\"\nliteral: |+\n  first\n  second\n\nfolded: >-\n  first\n  second\n...\n\n";
        assert_eq!(
            parse(input).unwrap(),
            json!({"true": ["true", "null", "42", "~", "", "", {}], "": "keep", "single": "one's", "double": "a\nb", "literal": "first\nsecond\n\n", "folded": "first second"})
        );
        assert_eq!(
            parse("'first\n%not-a-directive second'\n").unwrap(),
            "first %not-a-directive second"
        );
        assert_eq!(parse("|-").unwrap(), "");
    }

    #[test]
    fn requires_one_document_without_missing_values() {
        rejects("  \n# comment\n", "expected a YAML document");
        rejects("---\n...\n", "implicit empty YAML scalar");
        rejects("a:\n", "implicit empty YAML scalar");
        rejects("-\n", "implicit empty YAML scalar");
        rejects("first\n---\nsecond\n", "single YAML document");
        rejects("first\n...\nsecond\n", "single YAML document");
        rejects("first\n\0---\nsecond\n", "raw NUL");
    }

    #[test]
    fn rejects_duplicate_merge_and_collection_keys() {
        rejects(
            "outer: {x: first, \"x\": second}\n",
            "duplicate YAML map key \"x\"",
        );
        rejects("outer: {<<: {x: value}}\n", "merge keys");
        rejects("? [one, two]\n: value\n", "keys must be scalar strings");
        rejects("? {one: two}\n: value\n", "keys must be scalar strings");
        assert_eq!(parse("'<<': <<\n").unwrap(), json!({"<<": "<<"}));
    }

    #[test]
    fn rejects_node_properties_and_directives() {
        rejects("value: !!str true\n", "explicit YAML tags");
        rejects("value: !!seq []\n", "explicit YAML tags");
        rejects("value: !!map {}\n", "explicit YAML tags");
        rejects("value: &a text\n", "anchors");
        rejects("value: &a []\n", "anchors");
        rejects("value: &a {}\n", "anchors");
        rejects("value: *a\n", "aliases");
        rejects("%YAML 1.2\n---\nvalue\n", "directives");
        rejects("%TAG !e! tag:example.com,2026:\n---\nvalue\n", "directives");
        rejects("%RESERVED payload\r---\rvalue\r", "directives");
    }

    #[test]
    fn bounds_nesting_before_constructing_deeper_values() {
        let nested = |depth| format!("{}value{}", "[".repeat(depth), "]".repeat(depth));
        assert!(parse(&nested(MAX_DEPTH)).is_ok());
        rejects(&nested(MAX_DEPTH + 1), "depth limit");
    }
}
