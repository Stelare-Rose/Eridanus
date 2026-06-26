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

    #[test]
    fn test_valid_id(){
        let result = parse_val("*thisisanid:\"this-is-the-name\"");
        let Ok(Value::Id(id, label)) = result else {
            panic!("Expected Ok(Value::Id(..)), got {:?}", result);
        };
        assert_eq!(id, "thisisanid");
        assert_eq!(label, "this-is-the-name");
    }
    #[test]
    fn test_missing_label_id(){
        let result = parse_val("*thisisanid:");
        println!("{:?}", result);
        assert!(result.is_err());
    }
    #[test]
    fn test_empty_label_id(){
        let result = parse_val("*thisisanid:\"\"");
        println!("{:?}", result);
        assert!(result.is_ok());
    }
    #[test]
    fn test_missing_id_id(){
        let result = parse_val("*:\"this-is-the-name\"");
        println!("{:?}", result);
        assert!(result.is_err());
    }
    #[test]
    fn test_missing_quote_id(){
        let result = parse_val("*thisisanid:this-is-the-name");
        println!("{:?}", result);
        assert!(result.is_err());
    } 
    #[test]
    fn test_missing_closing_quote_id(){
        let result = parse_val("*thisisanid:\"this-is-the-name");
        println!("{:?}", result);
        assert!(result.is_err());
    }
    #[test]
    fn test_triple_colon_id(){
        // Note that whatever happens we simply assume the first : symbol is the delimiter between
        // the id and the string.
        //
        // Anything that happens after that will be a label-parse, and be caught by the string
        // parser if it's invalid
        let result = parse_val("*thisis:anid:\"this-is-the-name\"");
        println!("{:?}", result);
    }
}
