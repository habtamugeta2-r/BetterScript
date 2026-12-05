//! Deterministic, dependency-free JSON parser and serializer.

use std::collections::BTreeMap;

/// Generic JSON value representation with deterministic object key ordering (`BTreeMap`).
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            JsonValue::Int(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            JsonValue::Float(f) => Some(*f),
            JsonValue::Int(n) => Some(*n as f64),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JsonValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            JsonValue::Array(xs) => Some(xs),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        match self {
            JsonValue::Object(m) => Some(m),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        self.as_object().and_then(|m| m.get(key))
    }

    pub fn to_json(&self) -> String {
        match self {
            JsonValue::Null => "null".to_string(),
            JsonValue::Bool(b) => b.to_string(),
            JsonValue::Int(n) => n.to_string(),
            JsonValue::Float(f) => {
                if f.is_nan() || f.is_infinite() {
                    "null".to_string()
                } else {
                    format!("{f}")
                }
            }
            JsonValue::Str(s) => format!("\"{}\"", escape_str(s)),
            JsonValue::Array(items) => {
                let ps: Vec<String> = items.iter().map(JsonValue::to_json).collect();
                format!("[{}]", ps.join(", "))
            }
            JsonValue::Object(map) => {
                let ps: Vec<String> = map
                    .iter()
                    .map(|(k, v)| format!("\"{}\": {}", escape_str(k), v.to_json()))
                    .collect();
                format!("{{{}}}", ps.join(", "))
            }
        }
    }

    pub fn to_json_pretty(&self) -> String {
        self.fmt_pretty(0)
    }

    fn fmt_pretty(&self, indent: usize) -> String {
        let pad = "  ".repeat(indent);
        let inner = "  ".repeat(indent + 1);
        match self {
            JsonValue::Array(items) if !items.is_empty() => {
                let ps: Vec<String> = items
                    .iter()
                    .map(|v| format!("{inner}{}", v.fmt_pretty(indent + 1)))
                    .collect();
                format!("[\n{}\n{pad}]", ps.join(",\n"))
            }
            JsonValue::Object(map) if !map.is_empty() => {
                let ps: Vec<String> = map
                    .iter()
                    .map(|(k, v)| {
                        format!("{inner}\"{}\": {}", escape_str(k), v.fmt_pretty(indent + 1))
                    })
                    .collect();
                format!("{{\n{}\n{pad}}}", ps.join(",\n"))
            }
            _ => self.to_json(),
        }
    }
}

pub fn escape_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn parse(s: &str) -> Result<JsonValue, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut pos = 0;
    skip_ws(&chars, &mut pos);
    let val = parse_val(&chars, &mut pos)?;
    skip_ws(&chars, &mut pos);
    if pos < chars.len() {
        return Err(format!("unexpected trailing character at position {pos}"));
    }
    Ok(val)
}

fn parse_val(chars: &[char], pos: &mut usize) -> Result<JsonValue, String> {
    skip_ws(chars, pos);
    if *pos >= chars.len() {
        return Err("unexpected end of JSON input".to_string());
    }
    match chars[*pos] {
        '{' => parse_object(chars, pos),
        '[' => parse_array(chars, pos),
        '"' => parse_string(chars, pos).map(JsonValue::Str),
        't' => {
            if chars[*pos..].starts_with(&['t', 'r', 'u', 'e']) {
                *pos += 4;
                Ok(JsonValue::Bool(true))
            } else {
                Err("invalid literal".to_string())
            }
        }
        'f' => {
            if chars[*pos..].starts_with(&['f', 'a', 'l', 's', 'e']) {
                *pos += 5;
                Ok(JsonValue::Bool(false))
            } else {
                Err("invalid literal".to_string())
            }
        }
        'n' => {
            if chars[*pos..].starts_with(&['n', 'u', 'l', 'l']) {
                *pos += 4;
                Ok(JsonValue::Null)
            } else {
                Err("invalid literal".to_string())
            }
        }
        '-' | '0'..='9' => parse_number(chars, pos),
        c => Err(format!("unexpected character '{c}' at position {pos}")),
    }
}

fn parse_object(chars: &[char], pos: &mut usize) -> Result<JsonValue, String> {
    *pos += 1;
    skip_ws(chars, pos);
    let mut map = BTreeMap::new();
    if *pos < chars.len() && chars[*pos] == '}' {
        *pos += 1;
        return Ok(JsonValue::Object(map));
    }
    loop {
        skip_ws(chars, pos);
        if *pos >= chars.len() || chars[*pos] != '"' {
            return Err(format!("expected object key string at position {pos}"));
        }
        let key = parse_string(chars, pos)?;
        skip_ws(chars, pos);
        if *pos >= chars.len() || chars[*pos] != ':' {
            return Err(format!("expected ':' at position {pos}"));
        }
        *pos += 1;
        let val = parse_val(chars, pos)?;
        map.insert(key, val);
        skip_ws(chars, pos);
        if *pos < chars.len() && chars[*pos] == ',' {
            *pos += 1;
            continue;
        }
        if *pos < chars.len() && chars[*pos] == '}' {
            *pos += 1;
            break;
        }
        return Err(format!("expected ',' or '}}' at position {pos}"));
    }
    Ok(JsonValue::Object(map))
}

fn parse_array(chars: &[char], pos: &mut usize) -> Result<JsonValue, String> {
    *pos += 1;
    skip_ws(chars, pos);
    let mut items = Vec::new();
    if *pos < chars.len() && chars[*pos] == ']' {
        *pos += 1;
        return Ok(JsonValue::Array(items));
    }
    loop {
        let val = parse_val(chars, pos)?;
        items.push(val);
        skip_ws(chars, pos);
        if *pos < chars.len() && chars[*pos] == ',' {
            *pos += 1;
            continue;
        }
        if *pos < chars.len() && chars[*pos] == ']' {
            *pos += 1;
            break;
        }
        return Err(format!("expected ',' or ']' at position {pos}"));
    }
    Ok(JsonValue::Array(items))
}

fn parse_string(chars: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1;
    let mut out = String::new();
    while *pos < chars.len() {
        let c = chars[*pos];
        if c == '"' {
            *pos += 1;
            return Ok(out);
        }
        if c == '\\' {
            *pos += 1;
            if *pos >= chars.len() {
                return Err("unterminated escape".to_string());
            }
            match chars[*pos] {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000c}'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    if *pos + 4 >= chars.len() {
                        return Err("truncated unicode escape".to_string());
                    }
                    let hex: String = chars[*pos + 1..*pos + 5].iter().collect();
                    let code = u32::from_str_radix(&hex, 16)
                        .map_err(|_| "invalid unicode escape".to_string())?;
                    *pos += 4;
                    if (0xD800..=0xDBFF).contains(&code)
                        && *pos + 6 < chars.len()
                        && chars[*pos + 1] == '\\'
                        && chars[*pos + 2] == 'u'
                    {
                        let lo_hex: String = chars[*pos + 3..*pos + 7].iter().collect();
                        let lo = u32::from_str_radix(&lo_hex, 16)
                            .map_err(|_| "invalid surrogate unicode escape".to_string())?;
                        if (0xDC00..=0xDFFF).contains(&lo) {
                            let combined = 0x10000 + (((code - 0xD800) << 10) | (lo - 0xDC00));
                            out.push(
                                char::from_u32(combined)
                                    .ok_or_else(|| "invalid unicode codepoint".to_string())?,
                            );
                            *pos += 6;
                            *pos += 1;
                            continue;
                        }
                    }
                    out.push(
                        char::from_u32(code)
                            .ok_or_else(|| "invalid unicode codepoint".to_string())?,
                    );
                }
                other => return Err(format!("unknown escape '\\{other}'")),
            }
            *pos += 1;
        } else {
            out.push(c);
            *pos += 1;
        }
    }
    Err("unterminated string".to_string())
}

fn parse_number(chars: &[char], pos: &mut usize) -> Result<JsonValue, String> {
    let start = *pos;
    if chars[*pos] == '-' {
        *pos += 1;
    }
    while *pos < chars.len() && chars[*pos].is_ascii_digit() {
        *pos += 1;
    }
    let is_float = *pos < chars.len() && chars[*pos] == '.';
    if is_float {
        *pos += 1;
        while *pos < chars.len() && chars[*pos].is_ascii_digit() {
            *pos += 1;
        }
    }
    let is_exp = *pos < chars.len() && (chars[*pos] == 'e' || chars[*pos] == 'E');
    if is_exp {
        *pos += 1;
        if *pos < chars.len() && (chars[*pos] == '+' || chars[*pos] == '-') {
            *pos += 1;
        }
        while *pos < chars.len() && chars[*pos].is_ascii_digit() {
            *pos += 1;
        }
    }
    let s: String = chars[start..*pos].iter().collect();
    if is_float || is_exp {
        s.parse::<f64>()
            .map(JsonValue::Float)
            .map_err(|_| format!("invalid number '{s}'"))
    } else {
        s.parse::<i64>()
            .map(JsonValue::Int)
            .map_err(|_| format!("invalid integer '{s}'"))
    }
}

fn skip_ws(chars: &[char], pos: &mut usize) {
    while *pos < chars.len() && chars[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_json_object() {
        let v = parse(r#"{"b": [1, true, null, "hi"], "a": 3.5}"#).unwrap();
        let s = v.to_json();
        assert_eq!(parse(&s).unwrap(), v);
    }

    #[test]
    fn rejects_truncated_unicode_escape_cleanly() {
        assert!(parse(r#""\u12""#).is_err());
    }
}
