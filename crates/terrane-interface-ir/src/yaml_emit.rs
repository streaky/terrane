use serde_json::{Map, Value};
use std::fmt::Write as _;

const INDENT: usize = 2;
const FLOW_WIDTH: usize = 96;
const SIMPLE_KEY_LIMIT: usize = 1024;

pub(crate) fn emit(value: &Value) -> Result<String, String> {
    let mut emitter = Emitter {
        text: String::new(),
    };
    emitter.node(value, 0, Place::Root)?;
    Ok(emitter.text)
}

#[derive(Clone, Copy)]
enum Place {
    Root,
    Key { column: usize, compact: bool },
    Item,
}

struct Emitter {
    text: String,
}

impl Emitter {
    fn node(&mut self, value: &Value, indent: usize, place: Place) -> Result<(), String> {
        check_depth(value, indent / INDENT)?;
        match value {
            Value::Object(map) if !map.is_empty() => {
                if !self.compact(value, indent, place)? {
                    let after_dash = matches!(place, Place::Item);
                    if after_dash {
                        self.text.push(' ');
                    } else if !matches!(place, Place::Root) {
                        self.text.push('\n');
                    }
                    self.mapping(map, indent, after_dash)?;
                }
            }
            Value::Array(items) if !items.is_empty() => {
                if !self.compact(value, indent, place)? {
                    if !matches!(place, Place::Root) {
                        self.text.push('\n');
                    }
                    for item in items {
                        self.indent(indent);
                        self.text.push('-');
                        self.node(item, indent + INDENT, Place::Item)?;
                    }
                }
            }
            Value::String(s) if s.contains('\n') && s.chars().all(|c| c == '\n' || raw(c)) => {
                self.space(place);
                self.literal(s, indent.max(INDENT));
            }
            _ => {
                self.space(place);
                self.scalar(value)?;
                self.text.push('\n');
            }
        }
        Ok(())
    }

    fn mapping(
        &mut self,
        map: &Map<String, Value>,
        indent: usize,
        mut after_dash: bool,
    ) -> Result<(), String> {
        for (key, value) in map {
            if !after_dash {
                self.indent(indent);
            }
            after_dash = false;

            let start = self.text.len();
            self.string(key);
            let width = self.text.len() - start;
            let column = if width <= SIMPLE_KEY_LIMIT {
                indent + width + 1
            } else {
                // YAML limits implicit keys to 1024 characters. Counting bytes
                // is conservative, including when escapes lengthen the key.
                self.text.insert_str(start, "? ");
                self.text.push('\n');
                self.indent(indent);
                indent + 1
            };
            self.text.push(':');
            self.node(
                value,
                indent + INDENT,
                Place::Key {
                    column,
                    compact: matches!(
                        key.as_str(),
                        "type" | "returns" | "throws" | "ref" | "mutable-ref" | "optional" | "list"
                    ),
                },
            )?;
        }
        Ok(())
    }

    fn compact(&mut self, value: &Value, indent: usize, place: Place) -> Result<bool, String> {
        let column = match place {
            Place::Item => indent,
            Place::Key {
                column,
                compact: true,
            } => column + 1,
            _ => return Ok(false),
        };
        if column >= FLOW_WIDTH {
            return Ok(false);
        }
        let start = self.text.len();
        self.text.push(' ');
        let limit = self.text.len() + FLOW_WIDTH - column;
        if self.flow(value, limit, indent / INDENT)? {
            self.text.push('\n');
            Ok(true)
        } else {
            self.text.truncate(start);
            Ok(false)
        }
    }

    // Attempt flow notation directly in the output buffer; stop exploring as
    // soon as the line is too wide and let the caller switch to block notation.
    fn flow(&mut self, value: &Value, limit: usize, depth: usize) -> Result<bool, String> {
        check_depth(value, depth)?;
        if self.text.len() >= limit {
            return Ok(false);
        }
        match value {
            Value::Object(map) => {
                self.text.push('{');
                for (i, (key, item)) in map.iter().enumerate() {
                    if i > 0 {
                        self.text.push_str(", ");
                    }
                    if !self.flow_string(key, limit) {
                        return Ok(false);
                    }
                    self.text.push_str(": ");
                    if !self.flow(item, limit, depth + 1)? {
                        return Ok(false);
                    }
                }
                self.text.push('}');
            }
            Value::Array(items) => {
                self.text.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        self.text.push_str(", ");
                    }
                    if !self.flow(item, limit, depth + 1)? {
                        return Ok(false);
                    }
                }
                self.text.push(']');
            }
            Value::String(s) => return Ok(self.flow_string(s, limit)),
            _ => self.scalar(value)?,
        }
        Ok(self.text.len() <= limit)
    }

    fn flow_string(&mut self, s: &str, limit: usize) -> bool {
        if s.len() > limit.saturating_sub(self.text.len()) || s.contains('\n') {
            return false;
        }
        self.string(s);
        self.text.len() <= limit
    }

    fn scalar(&mut self, value: &Value) -> Result<(), String> {
        match value {
            Value::Object(map) if map.is_empty() => self.text.push_str("{}"),
            Value::Array(items) if items.is_empty() => self.text.push_str("[]"),
            Value::String(s) => self.string(s),
            Value::Bool(true) => self.text.push_str("true"),
            Value::Bool(false) => self.text.push_str("false"),
            Value::Null => return Err("cannot emit null in interface YAML".into()),
            Value::Number(_) => return Err("cannot emit a number in interface YAML".into()),
            _ => unreachable!("nonempty collections use the block or flow emitter"),
        }
        Ok(())
    }

    fn string(&mut self, s: &str) {
        if plain(s) {
            self.text.push_str(s);
            return;
        }
        self.text.push('"');
        for c in s.chars() {
            match c {
                '"' => self.text.push_str("\\\""),
                '\\' => self.text.push_str("\\\\"),
                '\n' => self.text.push_str("\\n"),
                '\r' => self.text.push_str("\\r"),
                '\t' => self.text.push_str("\\t"),
                _ if raw(c) => self.text.push(c),
                _ => write!(self.text, "\\u{:04X}", u32::from(c)).unwrap(),
            }
        }
        self.text.push('"');
    }

    fn literal(&mut self, s: &str, indent: usize) {
        let lines = s.split_terminator('\n');
        let first = lines.clone().find(|line| !line.is_empty());
        self.text.push('|');
        // Inference would consume content spaces on the first nonempty line.
        if first.is_none_or(|line| line.starts_with(' ')) {
            self.text.push('2');
        }
        if !s.ends_with('\n') {
            self.text.push('-');
        } else if first.is_none() || s.ends_with("\n\n") {
            self.text.push('+');
        }
        self.text.push('\n');
        for line in lines {
            if !line.is_empty() {
                self.indent(indent);
                self.text.push_str(line);
            }
            self.text.push('\n');
        }
    }

    fn space(&mut self, place: Place) {
        if !matches!(place, Place::Root) {
            self.text.push(' ');
        }
    }

    fn indent(&mut self, indent: usize) {
        self.text.extend(std::iter::repeat_n(' ', indent));
    }
}

pub(crate) fn validate_depth(value: &Value) -> Result<(), String> {
    fn visit(value: &Value, depth: usize) -> Result<(), String> {
        check_depth(value, depth)?;
        match value {
            Value::Object(map) => map.values().try_for_each(|child| visit(child, depth + 1)),
            Value::Array(items) => items.iter().try_for_each(|child| visit(child, depth + 1)),
            _ => Ok(()),
        }
    }
    visit(value, 0)
}

fn check_depth(value: &Value, depth: usize) -> Result<(), String> {
    if depth >= crate::yaml_parse::MAX_DEPTH && (value.is_array() || value.is_object()) {
        return Err(format!(
            "YAML depth limit of {} exceeded",
            crate::yaml_parse::MAX_DEPTH
        ));
    }
    Ok(())
}

fn plain(s: &str) -> bool {
    // Use the same narrow alphabet for both block and flow keys/values. In
    // particular, numeric/date spellings cannot begin with these characters.
    s.as_bytes()
        .first()
        .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, b'_' | b'/'))
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b'/'))
        && ![
            "true", "false", "null", "y", "n", "yes", "no", "on", "off", "nan", "inf", "infinity",
        ]
        .iter()
        .any(|word| s.eq_ignore_ascii_case(word))
}

fn raw(c: char) -> bool {
    // Escape controls, Unicode line separators that older YAML readers fold,
    // and code points that YAML prohibits or treats as a byte order mark.
    !c.is_control()
        && !matches!(
            c,
            '\u{2028}' | '\u{2029}' | '\u{FEFF}' | '\u{FFFE}' | '\u{FFFF}'
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn short_signatures_are_compact_without_merging_parameter_lines() {
        let value = json!({
            "params": [
                {"name": "key", "type": {"ref": "Key"}},
                {"name": "values", "type": {"list": "Entry"}},
            ],
            "returns": {"apply": ["Result", {"optional": "Entry"}, "Error"]},
        });
        assert_eq!(
            emit(&value).unwrap(),
            concat!(
                "params:\n",
                "  - {name: key, type: {ref: Key}}\n",
                "  - {name: values, type: {list: Entry}}\n",
                "returns: {apply: [Result, {optional: Entry}, Error]}\n",
            ),
        );
    }

    #[test]
    fn wide_signatures_keep_compact_nested_pieces_on_separate_lines() {
        let long = "LongDescriptiveName".repeat(3);
        let value = json!({"params": [
            {"name": "item", "type": {"apply": ["Pair", {"ref": &long}, {"optional": &long}]}},
        ]});
        assert_eq!(
            emit(&value).unwrap(),
            format!(
                "params:\n  - name: item\n    type:\n      apply:\n        - Pair\n        - {{ref: {long}}}\n        - {{optional: {long}}}\n"
            ),
        );
    }

    #[test]
    fn scalars_preserve_type_indentation_and_chomping() {
        for word in [
            "true",
            "NULL",
            "On",
            "y",
            "n",
            "2026-12-10",
            "0xFF",
            ".inf",
            "a: b",
        ] {
            let mut map = Map::new();
            map.insert(word.into(), Value::String(word.into()));
            assert_eq!(
                emit(&Value::Object(map)).unwrap(),
                format!("\"{word}\": \"{word}\"\n")
            );
        }
        for (value, text) in [
            (json!(true), "true\n"),
            (json!(false), "false\n"),
            (json!({}), "{}\n"),
            (json!([]), "[]\n"),
            (json!("  a  "), "\"  a  \"\n"),
            (json!("a\nb"), "|-\n  a\n  b\n"),
            (json!({"docs": "a\nb\n"}), "docs: |\n  a\n  b\n"),
            (
                json!({"docs": "\n  café  \nline\n\n"}),
                "docs: |2+\n\n    café  \n  line\n\n",
            ),
            (json!({"docs": "\n"}), "docs: |2+\n\n"),
            (
                json!("a\r\nb\t\0\u{85}💡"),
                "\"a\\r\\nb\\t\\u0000\\u0085💡\"\n",
            ),
        ] {
            assert_eq!(emit(&value).unwrap(), text);
        }
        assert!(emit(&json!({"params": [{"type": null}]})).is_err());
        assert!(emit(&json!({"returns": {"apply": ["List", 5]}})).is_err());
    }
}
