mod basic;
use std::collections::HashMap;

#[derive(Debug)]
pub enum Value {
    Int(i64),
    Float(f64),
    Date(String),
    DateTime(String),
    Str(String),
    Id(String),
    Null,
    Object(HashMap<String, Value>),
}

pub fn parse_val(raw: &str) -> Result<Value, String> {
    let trimmed = raw.trim();
    let Some(sigil) = trimmed.chars().next() else {
        return Err("Empty Value".to_string());
    };

    let content = &trimmed[1..];
    if content.len() == 0 {
        return Err("Empty Value".to_string());
    }

    match sigil {
        '#' => { 
            let Ok(r) = content.parse() else {
                return Err("Malformed Integer".to_string());
            };
            Ok(Value::Int(r))
        }
        '%' => {
            let Ok(r) = content.parse() else {
                return Err("Malformed Float".to_string());
            };
            Ok(Value::Float(r))
        }
        '@' => {
            Ok(Value::Date(content.to_string()))
        }
        '&' => {
            Ok(Value::DateTime(content.to_string()))
        }
        '"' => {
            let mut output = String::new();

            let mut escaped: bool = false;
            for c in content.chars() {
                match c {
                    '\\' => {
                        if escaped {
                            output.push('\\');
                            escaped = false;
                        } else { 
                            escaped = true;
                        }
                    }
                    '"' => {
                        if escaped {
                            output.push('"');
                            escaped = false;
                        } else {
                            return Ok(Value::Str(output));
                        }
                    }
                    _ => {
                        if escaped {
                            return Err("Malformed String".to_string());
                        } else {
                            output.push(c);
                        }
                    }
                }
            }
            if escaped {
                Err("Malformed String".to_string())
            } else {
                Err("Malformed String - No Closing Quote".to_string())
            }

        }
        '!' => {
            if content == "null" {
                Ok(Value::Null)
            } else {
                Err("Invalid Null Literal".to_string())
            }
        }
        _ => { Err("Invalid Sigil".to_string())}
    }
}

