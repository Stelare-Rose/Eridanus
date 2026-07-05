use super::*; 

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_array() { 
        let result = parse_val("[\"this\",\"is\",\"an\",\"array\"]");
        println!("{:?}", result);
        assert!(result.is_ok());
    }
    #[test]
    fn test_int_array() { 
        let result = parse_val("#[1,2,3,4]");
        println!("{:?}", result);
        assert!(result.is_ok());
    }
    #[test]
    fn test_float_array() {
        let result = parse_val("%[1.5, 2.0, 3.25]");
        println!("{:?}", result);
        assert!(result.is_ok());
    }

    #[test]
    fn test_comma_inside_string_element() {
        let result = parse_val("[\"hello, world\", \"second\"]");
        println!("{:?}", result);
        let Ok(Value::Array(elements)) = result else {
            panic!("Expected Ok(Value::Array(..))");
        };
        assert_eq!(elements.len(), 2);
    }

    #[test]
    fn test_escaped_quote_inside_array_string() {
        let result = parse_val("[\"a\\\"b\", \"c\"]");
        println!("{:?}", result);
        let Ok(Value::Array(elements)) = result else {
            panic!("Expected Ok(Value::Array(..))");
        };
        assert_eq!(elements.len(), 2);
        let Value::Str(first) = &elements[0] else {
            panic!("Expected first element to be Str");
        };
        assert_eq!(first, "a\"b");
    }

    #[test]
    fn test_single_element_array() {
        let result = parse_val("#[42]");
        println!("{:?}", result);
        let Ok(Value::Array(elements)) = result else {
            panic!("Expected Ok(Value::Array(..))");
        };
        assert_eq!(elements.len(), 1);
    }

    #[test]
    fn test_empty_array() {
        let result = parse_val("#[]");
        println!("{:?}", result);
        assert!(result.is_ok());
    }

    #[test]
    fn test_malformed_element_in_array() {
        let result = parse_val("#[1, abc, 3]");
        println!("{:?}", result);
        assert!(result.is_err());
    }

    #[test]
    fn test_array_values_match_expected() {
        let result = parse_val("#[1,2,3,4]");
        let Ok(Value::Array(elements)) = result else {
            panic!("Expected Ok(Value::Array(..))");
        };
        let expected = vec![1, 2, 3, 4];
        for (i, val) in elements.iter().enumerate() {
            let Value::Int(n) = val else {
                panic!("Expected Int at index {}", i);
            };
            assert_eq!(*n, expected[i]);
        }
    }

    #[test]
    fn test_id(){
        let result = parse_val("*[test-id1:\"test label 1\", test-id2:\"test label 2\"]");
        println!("{:?}", result);
        assert!(result.is_ok());
    }
}
