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
            Ok(parse_int(content)?)
        }
        '%' => {
            Ok(parse_float(content)?)
        }
        '"' => {
            Ok(parse_string(content)?)
        }
        '*' => {
            Ok(parse_id(content)?)
        }
        '@' => {
            Ok(Value::Date(content.to_string()))
        }
        '&' => {
            Ok(Value::DateTime(content.to_string()))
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


fn parse_raw_string(content: &str) -> Result<String, String>{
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

fn parse_string(content: &str) -> Result<Value, String> {
    let r = parse_raw_string(content)?;
    return Ok(Value::Str(r));
}
fn parse_int(content: &str) -> Result<Value, String>{
    let r = content.parse::<i64>().map_err(|_| "Malformed Integer".to_string())?;
    return Ok(Value::Int(r));
}

fn parse_float(content: &str) -> Result<Value, String>{
    let r = content.parse::<f64>().map_err(|_| "Malformed Float".to_string())?;
    return Ok(Value::Float(r));
}
fn parse_id(content: &str) -> Result<Value, String> {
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
    let label_parsed = parse_raw_string(&label[1..])?;
    return Ok(Value::Id(id.to_string(), label_parsed))
}
