use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_line_int() {
        let result = serialize_line("priority".to_string(), Value::Int(2));
        assert_eq!(result.unwrap(), "priority = #2".to_string());
    }

    #[test]
    fn test_serialize_line_string() {
        let result = serialize_line("title".to_string(), Value::Str("Standup meeting".to_string()));
        assert_eq!(result.unwrap(), "title = \"Standup meeting\"".to_string());
    }

    #[test]
    fn test_serialize_line_null() {
        let result = serialize_line("is-billable".to_string(), Value::Null);
        assert_eq!(result.unwrap(), "is-billable = !null".to_string());
    }

    #[test]
    fn test_serialize_line_object_errors() {
        use std::collections::HashMap;
        let result = serialize_line("date".to_string(), Value::Object(HashMap::new()));
        assert!(result.is_err());
    }
}
