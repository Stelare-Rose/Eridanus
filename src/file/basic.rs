use super::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_parse_file() {
        let content = fs::read_to_string("tests/sample-event.eri")
            .expect("Could not read test file");
        let result = parse(&content);
        println!("{:?}", result);
        assert!(result.is_ok());
    }
}
