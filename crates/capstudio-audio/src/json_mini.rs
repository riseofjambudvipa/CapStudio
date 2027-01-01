// SPDX-License-Identifier: Apache-2.0

//! Minimal pure-Rust JSON parser and number/string formatter for FFI JSON entrypoints.
//!
//! Avoids adding external dependencies to `capstudio-audio` while providing strict,
//! panic-free RFC 8259 parsing and serialization helpers.

/// Parsed JSON value tree.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

const MAX_NESTING_DEPTH: usize = 32;
const MAX_JSON_BYTES: usize = 4 * 1024 * 1024;
const MAX_COLLECTION_LEN: usize = 262_144;
const MAX_JSON_NODES: usize = 524_288;

impl JsonValue {
    pub(crate) fn as_object(&self) -> Result<&[(String, JsonValue)], String> {
        match self {
            Self::Object(map) => Ok(map.as_slice()),
            _ => Err("expected JSON object".to_string()),
        }
    }

    pub(crate) fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            Self::Object(map) => map.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub(crate) fn get_f64(&self, key: &str) -> Result<Option<f64>, String> {
        match self.get(key) {
            None | Some(JsonValue::Null) => Ok(None),
            Some(JsonValue::Number(n)) if n.is_finite() => Ok(Some(*n)),
            _ => Err(format!("field '{key}' must be a finite number")),
        }
    }

    pub(crate) fn get_f32(&self, key: &str) -> Result<Option<f32>, String> {
        match self.get_f64(key)? {
            None => Ok(None),
            Some(v) => {
                let f = v as f32;
                if f.is_finite() { Ok(Some(f)) } else { Err(format!("field '{key}' overflows f32")) }
            }
        }
    }

    pub(crate) fn get_u32(&self, key: &str) -> Result<Option<u32>, String> {
        match self.get(key) {
            None | Some(JsonValue::Null) => Ok(None),
            Some(JsonValue::Number(n)) if n.is_finite() && *n >= 0.0 && *n <= u32::MAX as f64 => {
                Ok(Some(*n as u32))
            }
            _ => Err(format!("field '{key}' must be a non-negative integer")),
        }
    }

    pub(crate) fn get_usize(&self, key: &str) -> Result<Option<usize>, String> {
        match self.get(key) {
            None | Some(JsonValue::Null) => Ok(None),
            Some(JsonValue::Number(n)) if n.is_finite() && *n >= 0.0 => Ok(Some(*n as usize)),
            _ => Err(format!("field '{key}' must be a non-negative integer")),
        }
    }

    pub(crate) fn get_bool(&self, key: &str) -> Result<Option<bool>, String> {
        match self.get(key) {
            None | Some(JsonValue::Null) => Ok(None),
            Some(JsonValue::Bool(b)) => Ok(Some(*b)),
            _ => Err(format!("field '{key}' must be a boolean")),
        }
    }

    pub(crate) fn get_array(&self, key: &str) -> Result<Option<&[JsonValue]>, String> {
        match self.get(key) {
            None | Some(JsonValue::Null) => Ok(None),
            Some(JsonValue::Array(arr)) => Ok(Some(arr.as_slice())),
            _ => Err(format!("field '{key}' must be an array")),
        }
    }

    pub(crate) fn get_f32_vec(&self, key: &str) -> Result<Option<Vec<f32>>, String> {
        match self.get(key) {
            None | Some(JsonValue::Null) => Ok(None),
            Some(JsonValue::Array(arr)) => {
                let mut out = Vec::with_capacity(arr.len());
                for item in arr {
                    match item {
                        JsonValue::Number(n) if n.is_finite() && (*n as f32).is_finite() => out.push(*n as f32),
                        _ => return Err(format!("field '{key}' must contain only finite numbers")),
                    }
                }
                Ok(Some(out))
            }
            _ => Err(format!("field '{key}' must be an array of numbers")),
        }
    }
}

/// Parses a JSON string into a [`JsonValue`].
pub(crate) fn parse_json(input: &str) -> Result<JsonValue, String> {
    if input.len() > MAX_JSON_BYTES {
        return Err(format!("JSON input ({} bytes) exceeds {} byte limit", input.len(), MAX_JSON_BYTES));
    }
    let mut parser = Parser { bytes: input.as_bytes(), pos: 0, nodes: 0 };
    let val = parser.parse_value(0)?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(format!("unexpected trailing content at byte {}", parser.pos));
    }
    Ok(val)
}

/// Formats a floating-point value for JSON output (`null` if non-finite).
pub(crate) fn fmt_f64(v: f64) -> String {
    if !v.is_finite() {
        "null".to_string()
    } else if v == 0.0 {
        "0".to_string()
    } else {
        format!("{v}")
    }
}

/// Formats an `f32` value for JSON output (`null` if non-finite).
pub(crate) fn fmt_f32(v: f32) -> String {
    if !v.is_finite() {
        "null".to_string()
    } else if v == 0.0 {
        "0".to_string()
    } else {
        format!("{v}")
    }
}

/// Escapes a string as a JSON quoted string literal.
pub(crate) fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    nodes: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next_byte(&mut self) -> Option<u8> {
        let b = self.bytes.get(self.pos).copied()?;
        self.pos += 1;
        Some(b)
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.pos += 1;
        }
    }

    fn expect_bytes(&mut self, lit: &[u8]) -> Result<(), String> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(())
        } else {
            Err(format!("invalid JSON literal at byte {}", self.pos))
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<JsonValue, String> {
        if depth > MAX_NESTING_DEPTH {
            return Err("JSON nesting depth exceeded".to_string());
        }
        self.nodes += 1;
        if self.nodes > MAX_JSON_NODES {
            return Err(format!("JSON node count exceeds maximum ({MAX_JSON_NODES})"));
        }
        self.skip_ws();
        match self.peek() {
            Some(b'n') => {
                self.expect_bytes(b"null")?;
                Ok(JsonValue::Null)
            }
            Some(b't') => {
                self.expect_bytes(b"true")?;
                Ok(JsonValue::Bool(true))
            }
            Some(b'f') => {
                self.expect_bytes(b"false")?;
                Ok(JsonValue::Bool(false))
            }
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b'[') => self.parse_array(depth + 1),
            Some(b'{') => self.parse_object(depth + 1),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(c) => Err(format!(
                "unexpected character '{}' at byte {}",
                c as char, self.pos
            )),
            None => Err("unexpected end of JSON input".to_string()),
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.next_byte() != Some(b'"') {
            return Err(format!("expected '\"' at byte {}", self.pos));
        }
        let mut out = String::new();
        while let Some(b) = self.next_byte() {
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self
                        .next_byte()
                        .ok_or_else(|| "unterminated escape sequence".to_string())?;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code_bytes = self
                                .bytes
                                .get(self.pos..self.pos + 4)
                                .ok_or_else(|| "incomplete \\u escape".to_string())?;
                            let hex = std::str::from_utf8(code_bytes)
                                .map_err(|_| "invalid \\u escape".to_string())?;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| "invalid hex in \\u escape".to_string())?;
                            self.pos += 4;
                            let ch = char::from_u32(code)
                                .ok_or_else(|| "invalid unicode scalar".to_string())?;
                            out.push(ch);
                        }
                        _ => return Err(format!("unsupported escape '\\{}'", esc as char)),
                    }
                }
                b if b < 0x80 => out.push(b as char),
                _ => {
                    let start = self.pos - 1;
                    while self.peek().is_some_and(|nb| nb >= 0x80 && nb & 0xC0 == 0x80) {
                        self.pos += 1;
                    }
                    let chunk = self
                        .bytes
                        .get(start..self.pos)
                        .ok_or_else(|| "invalid UTF-8 sequence".to_string())?;
                    let s = std::str::from_utf8(chunk)
                        .map_err(|_| "invalid UTF-8 in JSON string".to_string())?;
                    out.push_str(s);
                }
            }
        }
        Err("unterminated JSON string".to_string())
    }

    fn parse_number(&mut self) -> Result<JsonValue, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let slice = self
            .bytes
            .get(start..self.pos)
            .ok_or_else(|| "invalid number slice".to_string())?;
        let text = std::str::from_utf8(slice).map_err(|_| "invalid number utf8".to_string())?;
        let num = text
            .parse::<f64>()
            .map_err(|_| format!("invalid JSON number '{text}'"))?;
        Ok(JsonValue::Number(num))
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            if items.len() >= MAX_COLLECTION_LEN {
                return Err(format!("JSON array length exceeds maximum ({MAX_COLLECTION_LEN})"));
            }
            items.push(self.parse_value(depth)?);
            self.skip_ws();
            match self.next_byte() {
                Some(b',') => continue,
                Some(b']') => return Ok(JsonValue::Array(items)),
                _ => return Err(format!("expected ',' or ']' at byte {}", self.pos)),
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue, String> {
        self.pos += 1; // '{'
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonValue::Object(entries));
        }
        loop {
            if entries.len() >= MAX_COLLECTION_LEN {
                return Err(format!("JSON object key count exceeds maximum ({MAX_COLLECTION_LEN})"));
            }
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.next_byte() != Some(b':') {
                return Err(format!("expected ':' at byte {}", self.pos));
            }
            let val = self.parse_value(depth)?;
            entries.push((key, val));
            self.skip_ws();
            match self.next_byte() {
                Some(b',') => continue,
                Some(b'}') => return Ok(JsonValue::Object(entries)),
                _ => return Err(format!("expected ',' or '}}' at byte {}", self.pos)),
            }
        }
    }
}
