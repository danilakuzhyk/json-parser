use thiserror::Error;
/// Represents a key-value pair inside a JSON object.
#[derive(Debug)]
pub struct KeyPair {
    key: String,
    value: Value,
}
/// All possible data types supported by the JSON standard.
#[derive(Debug)]
pub enum Value {
    /// A string value, enclosed in double quotes, e.g. `"hello"`.
    String(String),
    /// A floating-point number, e.g., `3.14`, `-42` or `2E12`.
    Number(f64),
    /// A JSON object, which is an ordered collection of [KeyPair]s.
    Object(Vec<KeyPair>),
    /// A JSON array, which is an ordered list of [Value]s.
    Array(Vec<Value>),
    /// A boolean value: `true` or `false`.
    Bool(bool),
    /// A `null` value representing the absence of a value.
    Null,
}
/// Errors during `get_json` parsing
#[derive(Error, Debug)]
pub enum JsonError {
    /// The opening curly brace `{` is missing.
    #[error("Expected '{{'")]
    ExpectedObjectStart,
    /// The closing curly brace `}` is missing.
    #[error("Expected '}}'")]
    ExpectedObjectEnd,
    /// The opening square bracket `[` is missing.
    #[error("Expected '['")]
    ExpectedArrayStart,
    /// The opening square bracket `]` is missing
    #[error("Expected ']'")]
    ExpectedArrayEnd,
    /// A colon `:` separating a key and a value in an object is missing.
    #[error("Expected ':'")]
    ExpectedColon,
    /// A comma `,` separating elements in an array or pairs in an object is missing.
    #[error("Expected ','")]
    ExpectedComma,
    /// The object key is invalid (e.g., it is not a valid string or is ___missing quotes___).
    #[error("Invalid key")]
    InvalidKey,
    ///
    #[error("Invalid value")]
    InvalidValue,
}
/// Parses a string slice into a top-level JSON [Value::Object]).
///
/// Expects a string representing a valid JSON object wrapped in `{...}`.
///
/// ## Errors
/// Returns a [JsonError] if the string is empty, contains trailing data
/// after the main object, or violates JSON syntax rules.
///
/// ## Examples
/// ```rust
/// let json = r#"{ "status": "ok", "code": 200 }"#;
/// let result = get_json(json);
/// assert!(result.is_ok());
/// ```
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
    let (s, value) = match s.chars().next().ok_or(JsonError::InvalidValue)? {
        '"' => {
            let (new_s, string) = parse_string(s)?;
            (new_s, Value::String(string))
        },
        '1'..'9' => {
            let (new_s, number) = parse_number(s)?;
            (new_s, Value::Number(number))
        },
        '[' => {
            let (new_s, array) = parse_array(s)?;
            (new_s, Value::Array(array))
        },
        '{' => {
            let (new_s, obj) = parse_object(s)?;
            (new_s, Value::Object(obj))
        },
        't' | 'f' | 'n' => parse_bool_null(s)?,
        _ => return Err(JsonError::InvalidValue),
    };
    Ok((pair.0.trim_start(), pair.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smoke_valid_json_01() {
        let json_str = r#"
        {
            "name": "Rust",
            "year": 2015,
            "is_awesome": true,
            "features": ["borrow checker", "zero-cost abstractions", null],
            "meta": {
                "version": 1.80
            }
        }
        "#;
        let result = get_json(json_str);
        assert!(result.is_ok());
    }

    #[test]
    fn test_smoke_valid_json_02() {
        let json_str = r#"{
    "glossary": {
        "title": "example glossary",
        "GlossDiv": {
            "title": "S",
            "GlossList": {
                "GlossEntry": {
                    "ID": "SGML",
                    "SortAs": "SGML",
                    "GlossTerm": "Standard Generalized Markup Language",
                    "Acronym": "SGML",
                    "Abbrev": "ISO 8879:1986",
                    "GlossDef": {
                        "para": "A meta-markup language, used to create markup languages such as DocBook.",
                        "GlossSeeAlso": ["GML", "XML"]
                    },
                    "GlossSee": "markup"
                }
            }
        }
    }
}"#;
        let result = get_json(json_str);
        assert!(result.is_ok());
    }

    #[test]
    fn test_smoke_valid_json_03() {
        let json_str = r##"{
    "code_snippet": "Использование макроса: println!(r#\"Hello \"World\"\"#);",
    "regex": "Сложная регулярка: \\d{4}-\\d{2}-\\d{2} # это дата",
    "unicode_test": "Привет, мир! ",
    "escaped_quotes": "Здесь есть \"кавычки внутри кавычек\""
}"##;
        let result = get_json(json_str);
        assert!(result.is_ok());
    }

    #[test]
    fn test_smoke_valid_json_len() {
        let json_str = r#"
        {
            "name": "Rust",
            "year": 2015,
            "is_awesome": true,
            "features": ["borrow checker", "zero-cost abstractions", null],
            "meta": {
                "version": 1.80
            }
        }
        "#;
        let parsed = get_json(json_str).unwrap();
        assert_eq!(parsed.len(), 5);
    }

    #[test]
    fn test_empty_object() {
        let json_str = "{}";
        let result = get_json(json_str);
        assert!(result.is_ok());
    }

    #[test]
    fn test_empty_object_len() {
        let json_str = "{}";
        let result = get_json(json_str).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_object_with_empty_array() {
        let json_str = r#" { "data": [] } "#;
        let result = get_json(json_str);
        assert!(result.is_ok());
    }

    #[test]
    fn test_error_missing_brace() {
        let json_str = r#"{ "key": "value" "#;
        let result = get_json(json_str);
        assert!(matches!(result, Err(JsonError::ExpectedObjectEnd)));
    }

    #[test]
    fn test_error_trailing_comma() {
        let json_str = r#"{ "list": [1, 2, ] }"#;
        let result = get_json(json_str);
        assert!(result.is_err());
    }

    #[test]
    fn test_bad_string() {
        let json_str = r#"{ "list": "What\" }"#;
        let result = get_json(json_str);
        assert!(result.is_err());
    }

    #[test]
    fn test_error_bad_number() {
        let bad_num_01 = r#"{ "code": 0123 }"#;
        assert!(get_json(bad_num_01).is_err());
        let bad_num_02 = r#"{ "code": 123..12 }"#;
        assert!(get_json(bad_num_02).is_err());
        let bad_num_03 = r#"{ "code": 1E100.02 }"#;
        assert!(get_json(bad_num_03).is_err());
    }
}
