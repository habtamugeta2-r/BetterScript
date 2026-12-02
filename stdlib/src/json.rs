use crate::value::{format_float, Value};
use std::cell::RefCell;
use std::rc::Rc;

pub fn to_json(v: &Value) -> String {
    match v {
        Value::UnitLit | Value::Option(None) => "null".into(),
        Value::Option(Some(x)) => to_json(x),
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Float(f) => format_float(*f),
        Value::Quantity { val, unit } => format!("\"{}{}\"", format_float(*val), unit),
        Value::Str(s) => format!("{:?}", s),
        Value::Uid { id, .. } => format!("{:?}", id),
        Value::Char(c) => format!("{:?}", c.to_string()),
        Value::List(l) => {
            let items: Vec<String> = l.borrow().iter().map(to_json).collect();
            format!("[{}]", items.join(", "))
        }
        Value::Map(m) => {
            let items: Vec<String> = m
                .borrow()
                .iter()
                .map(|(k, v)| format!("{:?}: {}", k.display_str(), to_json(v)))
                .collect();
            format!("{{{}}}", items.join(", "))
        }
        Value::Struct { fields, .. } => {
            let f = fields.borrow();
            let mut keys: Vec<_> = f.keys().cloned().collect();
            keys.sort();
            let items: Vec<String> = keys
                .into_iter()
                .map(|k| format!("{:?}: {}", k, to_json(&f[&k])))
                .collect();
            format!("{{{}}}", items.join(", "))
        }
        other => format!("{:?}", other.display_str()),
    }
}

pub fn parse_json(s: &str) -> Result<Value, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut pos = 0usize;
    let val = parse_json_val(&chars, &mut pos)?;
    skip_ws(&chars, &mut pos);
    if pos != chars.len() {
        return Err("unexpected trailing characters in JSON".into());
    }
    Ok(val)
}

fn skip_ws(chars: &[char], pos: &mut usize) {
    while *pos < chars.len() && chars[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn parse_json_val(chars: &[char], pos: &mut usize) -> Result<Value, String> {
    skip_ws(chars, pos);
    if *pos >= chars.len() {
        return Err("unexpected end of JSON".into());
    }
    match chars[*pos] {
        '{' => {
            *pos += 1;
            let mut entries = Vec::new();
            skip_ws(chars, pos);
            if *pos < chars.len() && chars[*pos] == '}' {
                *pos += 1;
                return Ok(Value::Map(Rc::new(RefCell::new(entries))));
            }
            loop {
                skip_ws(chars, pos);
                let key = parse_json_str(chars, pos)?;
                skip_ws(chars, pos);
                if *pos >= chars.len() || chars[*pos] != ':' {
                    return Err("expected ':' in JSON object".into());
                }
                *pos += 1;
                let val = parse_json_val(chars, pos)?;
                entries.push((Value::Str(key), val));
                skip_ws(chars, pos);
                if *pos < chars.len() && chars[*pos] == ',' {
                    *pos += 1;
                } else if *pos < chars.len() && chars[*pos] == '}' {
                    *pos += 1;
                    break;
                } else {
                    return Err("expected ',' or '}' in JSON object".into());
                }
            }
            Ok(Value::Map(Rc::new(RefCell::new(entries))))
        }
        '[' => {
            *pos += 1;
            let mut items = Vec::new();
            skip_ws(chars, pos);
            if *pos < chars.len() && chars[*pos] == ']' {
                *pos += 1;
                return Ok(Value::List(Rc::new(RefCell::new(items))));
            }
            loop {
                items.push(parse_json_val(chars, pos)?);
                skip_ws(chars, pos);
                if *pos < chars.len() && chars[*pos] == ',' {
                    *pos += 1;
                } else if *pos < chars.len() && chars[*pos] == ']' {
                    *pos += 1;
                    break;
                } else {
                    return Err("expected ',' or ']' in JSON array".into());
                }
            }
            Ok(Value::List(Rc::new(RefCell::new(items))))
        }
        '"' => Ok(Value::Str(parse_json_str(chars, pos)?)),
        't' if chars[*pos..].starts_with(&['t', 'r', 'u', 'e']) => {
            *pos += 4;
            Ok(Value::Bool(true))
        }
        'f' if chars[*pos..].starts_with(&['f', 'a', 'l', 's', 'e']) => {
            *pos += 5;
            Ok(Value::Bool(false))
        }
        'n' if chars[*pos..].starts_with(&['n', 'u', 'l', 'l']) => {
            *pos += 4;
            Ok(Value::Option(None))
        }
        c if c == '-' || c.is_ascii_digit() => {
            let start = *pos;
            if chars[*pos] == '-' {
                *pos += 1;
            }
            while *pos < chars.len()
                && (chars[*pos].is_ascii_digit()
                    || matches!(chars[*pos], '.' | 'e' | 'E' | '+' | '-'))
            {
                *pos += 1;
            }
            let num: String = chars[start..*pos].iter().collect();
            if num.contains('.') || num.contains('e') || num.contains('E') {
                num.parse::<f64>()
                    .map(Value::Float)
                    .map_err(|_| format!("invalid JSON number '{}'", num))
            } else {
                num.parse::<i64>()
                    .map(Value::Int)
                    .map_err(|_| format!("invalid JSON int '{}'", num))
            }
        }
        other => Err(format!("unexpected JSON token '{}'", other)),
    }
}

fn parse_json_str(chars: &[char], pos: &mut usize) -> Result<String, String> {
    if *pos >= chars.len() || chars[*pos] != '"' {
        return Err("expected JSON string".into());
    }
    *pos += 1;
    let mut out = String::new();
    while *pos < chars.len() {
        let c = chars[*pos];
        *pos += 1;
        if c == '"' {
            return Ok(out);
        }
        if c == '\\' {
            if *pos >= chars.len() {
                return Err("unterminated JSON escape".into());
            }
            let esc = chars[*pos];
            *pos += 1;
            match esc {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                other => out.push(other),
            }
        } else {
            out.push(c);
        }
    }
    Err("unterminated JSON string".into())
}
