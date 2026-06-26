use super::*; 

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
        let result = parse_val("%29");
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
