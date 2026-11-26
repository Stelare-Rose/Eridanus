mod basic;
mod arrays;
use core::str;

use crate::Value;

pub fn parse_val(raw: &str) -> Result<Value, String> {
    let trimmed = raw.trim();
    let Some(sigil) = trimmed.chars().next() else {
        return Err("Empty Value".to_string());
    };

    if trimmed.starts_with('[') {
        return parse_typed(trimmed, parse_string)
    }

    let content = &trimmed[1..];
    if content.len() == 0 {
        return Err("Empty Value".to_string());
    }

    match sigil {
        '#' => parse_typed(content, parse_int),
        '%' => parse_typed(content, parse_float),
        '"' => parse_typed(trimmed, parse_string),
        '*' => parse_typed(content, parse_id),
        '@' => parse_typed(content, parse_date),
        '&' => parse_typed(content, parse_datetime),
        '?' => parse_typed(content, parse_bool),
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

fn parse_typed(content: &str, parse_scalar: impl Fn(&str) -> Result<Value, String>) -> Result<Value, String>{
    if content.starts_with('[') && content.ends_with(']') {
        let inner = &content[1..content.len() - 1];
        let elements = parse_array(inner, &parse_scalar)?;
        Ok(Value::Array(elements))
    } else {
        parse_scalar(content)
    }
}

fn parse_array(content: &str, parse_fn: impl Fn(&str) -> Result<Value, String>) -> Result<Vec<Value>, String> {
    let mut split: Vec<String> = Vec::new();
    let mut buf = String::new();
    let mut in_str = false;
    let mut escaped = false;

    for c in content.chars() {
        match c {
            // Manual trimming
            ' ' => {
                if in_str {
                    buf.push(c);
                }
            }
            '"' => {
                buf.push('"');
                if escaped {
                    escaped = false;
                } else {
                    in_str = !in_str;
                }
            }
            '\\' => {
                if escaped {
                    buf.push('\\');
                    escaped = false;
                } else {
                    buf.push('\\');
                    escaped = true;
                }
            }
            ',' => {
                if in_str {
                    buf.push(',');
                } else {
                    split.push(buf);
                    buf = "".to_string();
                }
            }
            _ => buf.push(c)
        }
    }

    if !buf.is_empty() {
        split.push(buf);
    }

    let mut vals: Vec<Value> = Vec::new();

    for s in split {
        vals.push(parse_fn(&s)?);
    }

    return Ok(vals);
}

fn parse_raw_string(content: &str) -> Result<String, String>{
    let mut output = String::new();
    let mut escaped: bool = false;
    for c in content[1..].chars() {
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

fn parse_date(content: &str) -> Result<Value, String> {
    Ok(Value::Date(content.to_string()))
}

fn parse_datetime(content: &str) -> Result<Value, String> {
    Ok(Value::DateTime(content.to_string()))
}

fn parse_bool(content: &str) -> Result<Value, String> {
    match content {
        "true" => Ok(Value::Bool(true)),
        "false" => Ok(Value::Bool(false)),
        _ => Err("Boolean is not true or false".to_string())
    }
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
    let label_parsed = parse_raw_string(&label)?;
    return Ok(Value::Id(id.to_string(), label_parsed))
}
