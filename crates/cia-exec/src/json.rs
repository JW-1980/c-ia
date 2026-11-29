//! Minimal JSON codec for `json.parse` / `json.dump` (§16.2).
//!
//! Deliberately small and total: it parses the subset the corpus uses (objects,
//! arrays, numbers, strings, booleans, null) and never panics. A parse failure is
//! an `Err` value, which is what `res<T,str>` requires — not a trap.

use crate::value::Value;

pub fn parse(src: &str) -> Result<Value, String> {
    let bytes: Vec<char> = src.chars().collect();
    let mut i = 0usize;
    let v = value(&bytes, &mut i)?;
    ws(&bytes, &mut i);
    if i != bytes.len() {
        return Err("trailing_input".to_string());
    }
    Ok(v)
}

fn ws(b: &[char], i: &mut usize) {
    while *i < b.len() && (b[*i] == ' ' || b[*i] == '\n' || b[*i] == '\r' || b[*i] == '\t') {
        *i += 1;
    }
}

fn value(b: &[char], i: &mut usize) -> Result<Value, String> {
    ws(b, i);
    match b.get(*i) {
        None => Err("eof".to_string()),
        Some('{') => object(b, i),
        Some('[') => array(b, i),
        Some('"') => Ok(Value::Str(string(b, i)?)),
        Some('t') => literal(b, i, "true", Value::Bool(true)),
        Some('f') => literal(b, i, "false", Value::Bool(false)),
        Some('n') => literal(b, i, "null", Value::Unit),
        Some(c) if *c == '-' || c.is_ascii_digit() => number(b, i),
        Some(other) => Err(format!("unexpected:{}", other)),
    }
}

fn literal(b: &[char], i: &mut usize, word: &str, v: Value) -> Result<Value, String> {
    for (k, ch) in word.chars().enumerate() {
        if b.get(*i + k) != Some(&ch) {
            return Err(format!("bad_literal:{}", word));
        }
    }
    *i += word.chars().count();
    Ok(v)
}

fn number(b: &[char], i: &mut usize) -> Result<Value, String> {
    let start = *i;
    if b.get(*i) == Some(&'-') {
        *i += 1;
    }
    while *i < b.len() && b[*i].is_ascii_digit() {
        *i += 1;
    }
    let mut is_float = false;
    if b.get(*i) == Some(&'.') {
        is_float = true;
        *i += 1;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
    }
    if matches!(b.get(*i), Some('e') | Some('E')) {
        is_float = true;
        *i += 1;
        if matches!(b.get(*i), Some('+') | Some('-')) {
            *i += 1;
        }
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
    }
    let text: String = b[start..*i].iter().collect();
    if is_float {
        text.parse::<f64>().map(Value::F64).map_err(|_| "bad_number".to_string())
    } else {
        text.parse::<i64>().map(Value::I64).map_err(|_| "bad_number".to_string())
    }
}

fn string(b: &[char], i: &mut usize) -> Result<String, String> {
    if b.get(*i) != Some(&'"') {
        return Err("expected_string".to_string());
    }
    *i += 1;
    let mut out = String::new();
    loop {
        match b.get(*i) {
            None => return Err("unterminated_string".to_string()),
            Some('"') => {
                *i += 1;
                return Ok(out);
            }
            Some('\\') => {
                *i += 1;
                match b.get(*i) {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some(c) => out.push(*c),
                    None => return Err("bad_escape".to_string()),
                }
                *i += 1;
            }
            Some(c) => {
                out.push(*c);
                *i += 1;
            }
        }
    }
}

fn object(b: &[char], i: &mut usize) -> Result<Value, String> {
    *i += 1; // {
    let mut fields = Vec::new();
    ws(b, i);
    if b.get(*i) == Some(&'}') {
        *i += 1;
        return Ok(Value::Map(fields));
    }
    loop {
        ws(b, i);
        let k = string(b, i)?;
        ws(b, i);
        if b.get(*i) != Some(&':') {
            return Err("expected_colon".to_string());
        }
        *i += 1;
        let v = value(b, i)?;
        fields.push((Value::Str(k), v));
        ws(b, i);
        match b.get(*i) {
            Some(',') => {
                *i += 1;
            }
            Some('}') => {
                *i += 1;
                return Ok(Value::Map(fields));
            }
            _ => return Err("expected_comma_or_brace".to_string()),
        }
    }
}

fn array(b: &[char], i: &mut usize) -> Result<Value, String> {
    *i += 1; // [
    let mut items = Vec::new();
    ws(b, i);
    if b.get(*i) == Some(&']') {
        *i += 1;
        return Ok(Value::Arr(items));
    }
    loop {
        items.push(value(b, i)?);
        ws(b, i);
        match b.get(*i) {
            Some(',') => {
                *i += 1;
            }
            Some(']') => {
                *i += 1;
                return Ok(Value::Arr(items));
            }
            _ => return Err("expected_comma_or_bracket".to_string()),
        }
    }
}

pub fn dump(v: &Value) -> String {
    match v {
        Value::Unit => "null".to_string(),
        Value::I64(n) => n.to_string(),
        Value::F64(x) => x.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Str(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
        Value::Arr(items) => {
            let parts: Vec<String> = items.iter().map(dump).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Map(fields) => {
            let parts: Vec<String> = fields
                .iter()
                .map(|(k, v)| format!("{}:{}", dump(k), dump(v)))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::ResOk(x) | Value::ResErr(x) | Value::OptSome(x) => dump(x),
        Value::OptNone => "null".to_string(),
        Value::Tainted(x) | Value::Secret(x) => dump(x),
        Value::Bytes(b) => format!("\"{}\"", String::from_utf8_lossy(b)),
        other => format!("\"{:?}\"", other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_an_array_of_objects() {
        let v = parse(r#"[{"price":20,"country":"NL"},{"price":80,"country":"NL"}]"#).unwrap();
        match v {
            Value::Arr(items) => {
                assert_eq!(items.len(), 2);
                match &items[0] {
                    Value::Map(f) => assert_eq!(f.len(), 2),
                    other => panic!("{:?}", other),
                }
            }
            other => panic!("{:?}", other),
        }
    }

    #[test]
    fn bad_json_is_an_error_not_a_panic() {
        assert!(parse("{").is_err());
        assert!(parse("[1,").is_err());
        assert!(parse("\"unterminated").is_err());
    }

    #[test]
    fn round_trips() {
        let src = r#"{"a":1,"b":[true,null,"x"]}"#;
        let v = parse(src).unwrap();
        assert_eq!(dump(&v), src);
    }
}
