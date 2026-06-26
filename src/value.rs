mod basic;
use std::collections::HashMap;

#[allow(dead_code)]
#[derive(Debug)]
pub enum Value {
    Int(i64),
    Float(f64),
    Date(String),
    DateTime(String),
    Str(String),
    Id(String, String),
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
            let decoded = parse_string(content)?;
            Ok(Value::Str(decoded))
        }
        '!' => {
            if content == "null" {
                Ok(Value::Null)
            } else {
                Err("Invalid Null Literal".to_string())
            }
        }
        '*' => {
            let Some((id, label)) = content.split_once(':') else {
                return Err("Missing colon in id pair".to_string());
            };

            if id.is_empty() { 
                return Err("Id is empty".to_string());
            }
        
            let Some(first_char) = label.chars().next() else {
                return Err("Empty label".to_string());
            };
            if first_char != '"' {
                return Err("Label must be a quoted string".to_string());
            }
            let label_parsed = parse_string(&label[1..])?;
            return Ok(Value::Id(id.to_string(), label_parsed))
        }
        _ => { Err("Invalid Sigil".to_string())}
    }
}


fn parse_string(content: &str) -> Result<String, String>{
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
                    return Ok(output);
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

