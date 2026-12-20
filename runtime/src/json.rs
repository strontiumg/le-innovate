//! Minimal strict RFC 8259 JSON parser and deterministic serializer (stdlib only).

use std::collections::BTreeMap;

use crate::error::RuntimeError;

const MAX_DEPTH: usize = 64;

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    pub fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        match self {
            Self::Object(map) => Some(map),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            Self::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Self::Number(n) if n.is_finite() && *n >= 0.0 && n.fract() == 0.0 => Some(*n as u64),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn to_json_string(&self) -> String {
        let mut out = String::new();
        self.write_compact(&mut out);
        out
    }

    fn write_compact(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(true) => out.push_str("true"),
            Self::Bool(false) => out.push_str("false"),
            Self::Number(n) => {
                if n.is_finite() {
                    if n.fract() == 0.0 && n.abs() < 1e15 {
                        out.push_str(&format!("{n:.0}"));
                    } else {
                        out.push_str(&format!("{n}"));
                    }
                } else {
                    out.push_str("null");
                }
            }
            Self::String(s) => write_escaped_string(s, out),
            Self::Array(items) => {
                out.push('[');
                for (idx, item) in items.iter().enumerate() {
                    if idx > 0 {
                        out.push(',');
                    }
                    item.write_compact(out);
                }
                out.push(']');
            }
            Self::Object(map) => {
                out.push('{');
                for (idx, (key, val)) in map.iter().enumerate() {
                    if idx > 0 {
                        out.push(',');
                    }
                    write_escaped_string(key, out);
                    out.push(':');
                    val.write_compact(out);
                }
                out.push('}');
            }
        }
    }
}

pub fn write_escaped_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

pub fn parse_json(input: &str) -> Result<JsonValue, RuntimeError> {
    let mut parser = Parser {
        bytes: input.as_bytes(),
        pos: 0,
    };
    let value = parser.parse_value(0)?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(RuntimeError::JsonParse(format!(
            "unexpected trailing token at byte offset {}",
            parser.pos
        )));
    }
    Ok(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next_byte(&mut self) -> Result<u8, RuntimeError> {
        let b = self
            .bytes
            .get(self.pos)
            .copied()
            .ok_or_else(|| RuntimeError::JsonParse("unexpected end of input".to_string()))?;
        self.pos += 1;
        Ok(b)
    }

    fn parse_value(&mut self, depth: usize) -> Result<JsonValue, RuntimeError> {
        if depth > MAX_DEPTH {
            return Err(RuntimeError::JsonParse(format!(
                "maximum nesting depth ({MAX_DEPTH}) exceeded"
            )));
        }
        self.skip_ws();
        match self.peek() {
            Some(b'n') => self.parse_literal(b"null", JsonValue::Null),
            Some(b't') => self.parse_literal(b"true", JsonValue::Bool(true)),
            Some(b'f') => self.parse_literal(b"false", JsonValue::Bool(false)),
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b'[') => self.parse_array(depth + 1),
            Some(b'{') => self.parse_object(depth + 1),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(other) => Err(RuntimeError::JsonParse(format!(
                "unexpected byte 0x{other:02x} at offset {}",
                self.pos
            ))),
            None => Err(RuntimeError::JsonParse(
                "unexpected end of input".to_string(),
            )),
        }
    }

    fn parse_literal(
        &mut self,
        expected: &[u8],
        value: JsonValue,
    ) -> Result<JsonValue, RuntimeError> {
        let end = self.pos + expected.len();
        if self.bytes.get(self.pos..end) == Some(expected) {
            self.pos = end;
            Ok(value)
        } else {
            Err(RuntimeError::JsonParse(format!(
                "invalid literal at byte offset {}",
                self.pos
            )))
        }
    }

    fn parse_hex4(&mut self) -> Result<u16, RuntimeError> {
        let slice = self
            .bytes
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| RuntimeError::JsonParse("incomplete \\u escape".to_string()))?;
        self.pos += 4;
        let text = std::str::from_utf8(slice)
            .map_err(|_| RuntimeError::JsonParse("invalid UTF-8 in \\u escape".to_string()))?;
        u16::from_str_radix(text, 16)
            .map_err(|_| RuntimeError::JsonParse(format!("invalid hex escape \\u{text}")))
    }

    fn parse_string(&mut self) -> Result<String, RuntimeError> {
        let quote = self.next_byte()?;
        if quote != b'"' {
            return Err(RuntimeError::JsonParse("expected '\"'".to_string()));
        }
        let mut out = String::new();
        loop {
            let start = self.pos;
            while let Some(&b) = self.bytes.get(self.pos) {
                if b == b'"' || b == b'\\' {
                    break;
                }
                if b < 0x20 {
                    return Err(RuntimeError::JsonParse(format!(
                        "unescaped control character 0x{b:02x} at offset {}",
                        self.pos
                    )));
                }
                self.pos += 1;
            }
            let chunk = self
                .bytes
                .get(start..self.pos)
                .ok_or_else(|| RuntimeError::JsonParse("unterminated string".to_string()))?;
            let text = std::str::from_utf8(chunk)
                .map_err(|_| RuntimeError::JsonParse("invalid UTF-8 sequence".to_string()))?;
            out.push_str(text);

            match self.next_byte()? {
                b'"' => return Ok(out),
                b'\\' => match self.next_byte()? {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{08}'),
                    b'f' => out.push('\u{0C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let code = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&code) {
                            if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                return Err(RuntimeError::JsonParse(
                                    "missing low surrogate after high surrogate".to_string(),
                                ));
                            }
                            self.pos += 2;
                            let low = self.parse_hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return Err(RuntimeError::JsonParse(
                                    "invalid low surrogate".to_string(),
                                ));
                            }
                            let combined =
                                0x10000 + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                            let ch = char::from_u32(combined).ok_or_else(|| {
                                RuntimeError::JsonParse("invalid unicode scalar".to_string())
                            })?;
                            out.push(ch);
                        } else if (0xDC00..=0xDFFF).contains(&code) {
                            return Err(RuntimeError::JsonParse(
                                "unexpected unpaired low surrogate".to_string(),
                            ));
                        } else {
                            let ch = char::from_u32(code as u32).ok_or_else(|| {
                                RuntimeError::JsonParse("invalid unicode code point".to_string())
                            })?;
                            out.push(ch);
                        }
                    }
                    other => {
                        return Err(RuntimeError::JsonParse(format!(
                            "invalid escape '\\{}'",
                            other as char
                        )));
                    }
                },
                _ => {
                    return Err(RuntimeError::JsonParse(
                        "unexpected string delimiter".to_string(),
                    ));
                }
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue, RuntimeError> {
        let _ = self.next_byte()?; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            items.push(self.parse_value(depth)?);
            self.skip_ws();
            match self.next_byte()? {
                b',' => continue,
                b']' => return Ok(JsonValue::Array(items)),
                other => {
                    return Err(RuntimeError::JsonParse(format!(
                        "expected ',' or ']' in array, found 0x{other:02x}"
                    )));
                }
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue, RuntimeError> {
        let _ = self.next_byte()?; // '{'
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonValue::Object(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.next_byte()? != b':' {
                return Err(RuntimeError::JsonParse(
                    "expected ':' after object key".to_string(),
                ));
            }
            let val = self.parse_value(depth)?;
            map.insert(key, val);
            self.skip_ws();
            match self.next_byte()? {
                b',' => continue,
                b'}' => return Ok(JsonValue::Object(map)),
                other => {
                    return Err(RuntimeError::JsonParse(format!(
                        "expected ',' or '}}' in object, found 0x{other:02x}"
                    )));
                }
            }
        }
    }

    fn parse_number(&mut self) -> Result<JsonValue, RuntimeError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => {
                return Err(RuntimeError::JsonParse(format!(
                    "invalid number at offset {start}"
                )));
            }
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(RuntimeError::JsonParse(
                    "missing fraction digits".to_string(),
                ));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(RuntimeError::JsonParse(
                    "missing exponent digits".to_string(),
                ));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| RuntimeError::JsonParse("invalid UTF-8 in number".to_string()))?;
        let num = text
            .parse::<f64>()
            .map_err(|_| RuntimeError::JsonParse(format!("failed to parse number '{text}'")))?;
        if !num.is_finite() {
            return Err(RuntimeError::JsonParse(format!(
                "non-finite number '{text}'"
            )));
        }
        Ok(JsonValue::Number(num))
    }
}
