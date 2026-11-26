use crate::types::LeafValue;

pub fn serialize_val(raw: LeafValue) -> Result<String, String> {
    match raw {
        LeafValue::Int(n) => Ok(format!("#{}", n)),
        LeafValue::Float(n) => Ok(format!("%{}", n)),
        LeafValue::Date(n) => Ok(format!("@{}", n)),
        LeafValue::DateTime(n) => Ok(format!("&{}", n)),
        LeafValue::Null => Ok(format!("!null")),
        LeafValue::Id(a, b) => Ok(format!("*{}:{}", a, serialize_raw_string(&b))),
        LeafValue::Bool(b) => Ok(serialize_bool(b)),
        LeafValue::Str(n) => Ok(serialize_raw_string(&n)),
        LeafValue::Array(n) => Ok(serialize_array(n)?)
    }
}

fn serialize_array(content: Vec<LeafValue>) -> Result<String, String> {
    let output: String;
    if content.len() == 0 {
        output = "[]".to_string();
        return Ok(output);
    }
    match content[0] {
        LeafValue::Int(_) => {
            let mut parts: Vec<String> = Vec::new();
            for item in &content {
                match item {
                    LeafValue::Int(n) => parts.push(format!("{}", n)),
                    _ => return Err("Mixed types in Int array".to_string()),
                }
            }
            output = format!("#[{}]", parts.join(", "))
        }
        LeafValue::Float(_) => {
            let mut parts: Vec<String> = Vec::new();
            for item in &content {
                match item {
                    LeafValue::Float(n) => parts.push(format!("{}", n)),
                    _ => return Err("Mixed types in Float array".to_string()),
                }
            }
            output = format!("%[{}]", parts.join(", "))
        }
        LeafValue::Date(_) => {
            let mut parts: Vec<String> = Vec::new();
            for item in &content {
                match item {
                    LeafValue::Date(n) => parts.push(format!("{}", n)),
                    _ => return Err("Mixed types in Date array".to_string()),
                }
            }
            output = format!("@[{}]", parts.join(", "))
        }
        LeafValue::DateTime(_) => {
            let mut parts: Vec<String> = Vec::new();
            for item in &content {
                match item {
                    LeafValue::DateTime(n) => parts.push(format!("{}", n)),
                    _ => return Err("Mixed types in DateTime array".to_string()),
                }
            }
            output = format!("&[{}]", parts.join(", "))
        }
        LeafValue::Id(_, _) => {
            let mut parts: Vec<String> = Vec::new();
            for item in &content {
                match item {
                    LeafValue::Id(a, b) => parts.push(format!("{}:{}", a, serialize_raw_string(b))),
                    _ => return Err("Mixed types in Id array".to_string()),
                }
            }
            output = format!("*[{}]", parts.join(", "))
        } 
        LeafValue::Bool(_) => {
            let mut parts: Vec<String> = Vec::new();
            for item in &content {
                match item {
                    LeafValue::Bool(b) => parts.push(serialize_bool(*b)),
                    _ => return Err("Mixed types in bool array".to_string()),
                }
            }
            output = format!("*[{}]", parts.join(", "))
        }
        LeafValue::Str(_) => {
            let mut parts: Vec<String> = Vec::new();
            for item in &content {
                match item {
                    LeafValue::Str(n) => parts.push(format!("{}", serialize_raw_string(n))),
                    _ => return Err("Mixed types in String array".to_string()),
                }
            }
            output = format!("[{}]", parts.join(", "))
        }
        LeafValue::Null => {
            output = "!null".to_string();
        },
        LeafValue::Array(_) => {
            return Err("Array found in Array".to_string());
        }
    };
    Ok(output)
}
fn serialize_raw_string(content: &str) -> String {
    let mut output = String::new();
    output.push('"');

    for c in content.chars(){
        match c {
            '\\' => {
                output.push_str("\\\\");
            }
            '"' => {
                output.push_str("\\\"");
            }
            _ => output.push(c)
        }
    }

    output.push('"');
    output
}
fn serialize_bool(content: bool) -> String {
    match content {
        true => "true".to_string(),
        false => "false".to_string()
    }
}
mod basic;

