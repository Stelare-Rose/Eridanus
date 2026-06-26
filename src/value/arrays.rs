use super::*; 

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_array() { 
        let result = parse_val("[\"this\", \"is\", \"an\", \"array\"]");
        assert!(result.is_ok());
    }
}
