use thiserror::Error;
#[derive(Debug)]
pub struct KeyPair(String, Value);
#[derive(Debug)]
pub enum Value {
    String(String),
    Number(f64),
    Object(Vec<KeyPair>),
    Array(Vec<Value>),
    Bool(bool),
    Null,
}
#[derive(Error, Debug)]
pub enum JsonError {
    #[error("Expected '{{'")]
    ExpectedObjectStart,
    #[error("Expected '}}'")]
    ExpectedObjectEnd,
    #[error("Expected '['")]
    ExpectedArrayStart,
    #[error("Expected ']'")]
    ExpectedArrayEnd,
    #[error("Expected ':'")]
    ExpectedColon,
    #[error("Expected ','")]
    ExpectedComma,
    #[error("Invalid key")]
    InvalidKey,
    #[error("Invalid value")]
    InvalidValue,
}

pub fn get_json(s: &str) -> Result<Vec<KeyPair>, JsonError> {
    let (remains, obj) = parse_object(s.trim())?; //Допущение что можно вначале и в конце пустое пространство, иначе - убираю trim
    if !remains.is_empty() {
        return Err(JsonError::ExpectedObjectStart);
    }
    Ok(obj)
}
fn parse_object(s: &str) -> Result<(&str, Vec<KeyPair>), JsonError> {
    if !s.starts_with('{') {
        return Err(JsonError::ExpectedObjectStart);
    }
    let mut obj = Vec::new();
    let mut s = s[1..].trim_start();
    if s.starts_with('}') {
        s = &s[1..].trim_start();
        return Ok((s, obj));
    }
    loop {
        let (new_s, key_pair) = parse_key_pair(s)?;
        obj.push(key_pair);
        s = new_s.trim_start();
        if s.starts_with(',') {
            s = s[1..].trim_start();
            if s.starts_with('}') {
                return Err(JsonError::InvalidKey);
            }
        } else if s.starts_with('}') {
            s = &s[1..];
            return Ok((s, obj));
        } else {
            return Err(JsonError::ExpectedObjectEnd);
        }
    }
}

fn parse_key_pair(s: &str) -> Result<(&str, KeyPair), JsonError> {
    let (s, key) = parse_string(s)?;
    let s = s.trim_start();
    if !s.starts_with(':') {
        return Err(JsonError::ExpectedColon);
    }
    let s = s[1..].trim_start();
    let (s, value) = parse_value(s)?;
    Ok((
        s,
        KeyPair {
            key: key,
            value: value,
        },
    ))
}

fn parse_string(s: &str) -> Result<(&str, String), JsonError> {
    if !s.starts_with('"') {
        return Err(JsonError::InvalidValue);
    }

    let mut chars = s[1..].char_indices();
    let mut result = String::new();

    while let Some((idx, c)) = chars.next() {
        match c {
            '"' => {
                let rest = &s[1 + idx + 1..];
                return Ok((rest, result));
            }
            '\\' => {
                if let Some((_, escaped)) = chars.next() {
                    match escaped {
                        '"' => result.push('"'),
                        '\\' => result.push('\\'),
                        '/' => result.push('/'),
                        'b' => result.push('\x08'),
                        'f' => result.push('\x0c'),
                        'n' => result.push('\n'),
                        'r' => result.push('\r'),
                        't' => result.push('\t'),
                        'u' => {
                            let mut code = 0u32;
                            for _ in 0..4 {
                                if let Some((_, hex_digit)) = chars.next() {
                                    let val =
                                        hex_digit.to_digit(16).ok_or(JsonError::InvalidValue)?;
                                    code = (code << 4) | val;
                                } else {
                                    return Err(JsonError::InvalidValue);
                                }
                            }
                            let decoded_char =
                                std::char::from_u32(code).ok_or(JsonError::InvalidValue)?;
                            result.push(decoded_char);
                        }
                        _ => return Err(JsonError::InvalidValue),
                    }
                } else {
                    return Err(JsonError::InvalidValue);
                }
            }
            '\x00'..='\x1F' => return Err(JsonError::InvalidValue),
            _ => result.push(c),
        }
    }
    Err(JsonError::InvalidValue)
}

fn parse_number(s: &str) -> Result<(&str, f64), JsonError> {
    let mut len = 0;
    let bytes = s.as_bytes();
    if bytes.get(len) == Some(&b'-') {
        len += 1;
    }
    if bytes.get(len) == Some(&b'0') {
        len += 1;
        if bytes.get(len).map_or(false, |b| b.is_ascii_digit()) {
            return Err(JsonError::InvalidValue);
        }
    } else if bytes.get(len).map_or(false, |b| b.is_ascii_digit()) {
        while bytes.get(len).map_or(false, |b| b.is_ascii_digit()) {
            len += 1;
        }
    } else {
        return Err(JsonError::InvalidValue);
    }
    if bytes.get(len) == Some(&b'.') {
        len += 1;
        if !bytes.get(len).map_or(false, |b| b.is_ascii_digit()) {
            return Err(JsonError::InvalidValue);
        }
        while bytes.get(len).map_or(false, |b| b.is_ascii_digit()) {
            len += 1;
        }
    }
    if bytes.get(len) == Some(&b'e') || bytes.get(len) == Some(&b'E') {
        len += 1;
        if bytes.get(len) == Some(&b'+') || bytes.get(len) == Some(&b'-') {
            len += 1;
        }
        if !bytes.get(len).map_or(false, |b| b.is_ascii_digit()) {
            return Err(JsonError::InvalidValue);
        }
        while bytes.get(len).map_or(false, |b| b.is_ascii_digit()) {
            len += 1;
        }
    }
    let num_str = &s[..len];
    let val = num_str
        .parse::<f64>()
        .map_err(|_| JsonError::InvalidValue)?;
    Ok((&s[len..], val))
}

fn parse_array(s: &str) -> Result<(&str, Vec<Value>), JsonError> {
    if !s.starts_with('[') {
        return Err(JsonError::ExpectedArrayStart);
    }
    let mut s = s[1..].trim_start();
    let mut array = Vec::new();
    if s.starts_with(']') {
        s = &s[1..].trim_start();
        return Ok((s, array));
    }
    while !s.is_empty() {
        let (new_s, value) = parse_value(s)?;
        array.push(value);
        s = new_s;
        if s.starts_with(',') {
            s = s[1..].trim_start();
            if s.starts_with(']') {
                return Err(JsonError::InvalidValue);
            }
        } else if s.starts_with(']') {
            return Ok((&s[1..].trim_start(), array));
        } else {
            return Err(JsonError::ExpectedComma);
        }
    }
    Err(JsonError::ExpectedArrayEnd)
}

fn parse_bool_null(s: &str) -> Result<(&str, Value), JsonError> {
    if let Some(s) = s.strip_prefix("true") {
        Ok((s, Value::Bool(true)))
    } else if let Some(s) = s.strip_prefix("false") {
        Ok((s, Value::Bool(false)))
    } else if let Some(s) = s.strip_prefix("null") {
        Ok((s, Value::Null))
    } else {
        Err(JsonError::InvalidValue)
    }
}

fn parse_value(s: &str) -> Result<(&str, Value), JsonError> {
    let s = s.trim_start();
    let pair = if s.starts_with('"') {
        let (new_s, string) = parse_string(s)?;
        (new_s, Value::String(string))
    } else if s.starts_with(&['1', '2', '3', '4', '5', '6', '7', '8', '9']) {
        let (new_s, number) = parse_number(s)?;
        (new_s, Value::Number(number))
    } else if s.starts_with('[') {
        let (new_s, array) = parse_array(s)?;
        (new_s, Value::Array(array))
    } else if s.starts_with('{') {
        let (new_s, obj) = parse_object(s)?;
        (new_s, Value::Object(obj))
    } else if s.starts_with(&['t', 'f', 'n']) {
        parse_bool_null(s)?
    } else {
        return Err(JsonError::InvalidValue);
    };
    Ok((pair.0.trim_start(), pair.1))
}
