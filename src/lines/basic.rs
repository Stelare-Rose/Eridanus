use super::*; 

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() { 
        let result = parse_line("");
        println!("{:?}", result);
        assert!(result.is_err());
    }
    #[test]
    fn test_key_only() { 
        let result = parse_line("key");
        println!("{:?}", result);
        assert!(result.is_err());
    }
    #[test]
    fn test_valid() { 
        let result = parse_line("key=#2");
        println!("{:?}", result);
        assert!(result.is_ok());
    }
    #[test]
    fn test_array_valid(){
        let result = parse_line("key=#[2,3]");
        println!("{:?}", result);
        assert!(result.is_ok());
    }
    #[test]
    fn test_basic_id(){
        let result = parse_line("key=*id-test:\"this-is-an-id\"");
        println!("{:?}", result);
        assert!(result.is_ok());
    }
    #[test]
    fn test_basic_string(){
        let result = parse_line("key = \"hello, world\"");
        println!("{:?}", result);
        assert!(result.is_ok());
    }
    #[test]
    fn test_array_string(){
        let result = parse_line("key=[\"hello, world\", \"second part\"]");
        println!("{:?}", result);
        assert!(result.is_ok());
    }
    #[test]
    fn test_array_id(){
        let result = parse_line("key=*[id-test1:\"hello, world\", id-test2:\"second part\"]");
        println!("{:?}", result);
        assert!(result.is_ok());
    }

}
