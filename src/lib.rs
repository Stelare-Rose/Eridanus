use std::collections::HashMap;

#[allow(dead_code)]
#[derive(Debug)]
enum Value {
    Int(i64),
    Float(f64),
    Date(String),
    DateTime(String),
    Str(String),
    Id(String),
    Null,
    Object(HashMap<String, Value>),
}

fn parse_val(raw: &str) -> Result<Value, String> {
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

#[cfg(test)]
mod tests {
    use super::*; 

    #[test]
    fn test_empty() { 
        let result = parse_val("");
        println!("{:?}", result);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_sigil() { 
        let result = parse_val("]");
        println!("{:?}", result);
        assert!(result.is_err());
    }

    #[test]
    fn test_basic_int() {
        let result = parse_val("#29");
        println!("{:?}", result);
        assert!(result.is_ok());
    }

    #[test]
    fn test_fail_int() {
        let result = parse_val("#abc");
        println!("{:?}", result);
        assert!(result.is_err());
    }

    #[test]
    fn test_float_int() {
        let result = parse_val("#4.2");
        println!("{:?}", result);
        assert!(result.is_err());
    }

    #[test]
    fn test_basic_float() {
        let result = parse_val("%1.2");
        println!("{:?}", result);
        assert!(result.is_ok());
    }

    #[test]
    fn test_fail_float() {
        let result = parse_val("%abc");
        println!("{:?}", result);
        assert!(result.is_err());
    }

    #[test]
    fn test_int_float() {
        let result = parse_val("#29");
        println!("{:?}", result);
        assert!(result.is_ok());
    }

    #[test]
    fn test_date() {
        let result = parse_val("@2026-05-22");
        println!("{:?}", result);
        assert!(result.is_ok());
    }

    #[test]
    fn test_datetime() {
        let result = parse_val("&2026-06-20T09:00:00Z");
        println!("{:?}", result);
        assert!(result.is_ok());
    }

    #[test]
    fn test_string(){
        let result = parse_val("\"Hello World!\"");
        println!("{:?}", result);
        assert!(result.is_ok());
    }

    #[test]
    fn test_empty_string(){
        let result = parse_val("\"\"");
        println!("{:?}", result);
        assert!(result.is_ok());
    }

    #[test]
    fn test_malformed_string(){
        let result = parse_val("\"Hello World!");
        println!("{:?}", result);
        assert!(result.is_err());
    }

    #[test]
    fn test_escaped_string(){
        let result = parse_val("\"Hello \\\"World!\\\"\"");
        if let Ok(Value::Str(ref s)) = result {
            println!("{}", s);
        }
        assert!(result.is_ok());
    }
}
