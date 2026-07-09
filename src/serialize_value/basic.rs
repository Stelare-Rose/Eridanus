use super::*; 

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_int() {
        assert_eq!(serialize_val(LeafValue::Int(42)), Ok("#42".to_string()));
    }

    #[test]
    fn test_serialize_negative_int() {
        assert_eq!(serialize_val(LeafValue::Int(-7)), Ok("#-7".to_string()));
    }

    #[test]
    fn test_serialize_zero_int() {
        assert_eq!(serialize_val(LeafValue::Int(0)), Ok("#0".to_string()));
    }

    #[test]
    fn test_serialize_float() {
        assert_eq!(serialize_val(LeafValue::Float(3.14)), Ok("%3.14".to_string()));
    }

    #[test]
    fn test_serialize_negative_float() {
        assert_eq!(serialize_val(LeafValue::Float(-1.5)), Ok("%-1.5".to_string()));
    }

    #[test]
    fn test_serialize_whole_float() {
        assert_eq!(serialize_val(LeafValue::Float(1.0)), Ok("%1".to_string()));
    }

    #[test]
    fn test_serialize_date() {
        assert_eq!(
            serialize_val(LeafValue::Date("2026-06-20".to_string())),
            Ok("@2026-06-20".to_string())
        );
    }

    #[test]
    fn test_serialize_datetime() {
        assert_eq!(
            serialize_val(LeafValue::DateTime("2026-06-20T09:00:00Z".to_string())),
            Ok("&2026-06-20T09:00:00Z".to_string())
        );
    }

    #[test]
    fn test_serialize_string() {
        assert_eq!(
            serialize_val(LeafValue::Str("hello".to_string())),
            Ok("\"hello\"".to_string())
        );
    }

    #[test]
    fn test_serialize_string_with_escaped_quote() {
        assert_eq!(
            serialize_val(LeafValue::Str("say \"hi\"".to_string())),
            Ok("\"say \\\"hi\\\"\"".to_string())
        );
    }

    #[test]
    fn test_serialize_string_with_escaped_backslash() {
        assert_eq!(
            serialize_val(LeafValue::Str("back\\slash".to_string())),
            Ok("\"back\\\\slash\"".to_string())
        );
    }

    #[test]
    fn test_serialize_empty_string() {
        assert_eq!(
            serialize_val(LeafValue::Str("".to_string())),
            Ok("\"\"".to_string())
        );
    }

    #[test]
    fn test_serialize_null() {
        assert_eq!(serialize_val(LeafValue::Null), Ok("!null".to_string()));
    }

    #[test]
    fn test_serialize_id() {
        assert_eq!(
            serialize_val(LeafValue::Id("thisisanid".to_string(), "this-is-the-name".to_string())),
            Ok("*thisisanid:\"this-is-the-name\"".to_string())
        );
    }

    #[test]
    fn test_serialize_id_empty_label() {
        assert_eq!(
            serialize_val(LeafValue::Id("thisisanid".to_string(), "".to_string())),
            Ok("*thisisanid:\"\"".to_string())
        );
    }

    #[test]
    fn test_serialize_id_label_with_escaped_quote() {
        assert_eq!(
            serialize_val(LeafValue::Id(
                "thisisanid".to_string(),
                "say \"hi\"".to_string()
            )),
            Ok("*thisisanid:\"say \\\"hi\\\"\"".to_string())
        );
    }

    #[test]
    fn test_serialize_int_array() {
        assert_eq!(
            serialize_val(LeafValue::Array(vec![
                LeafValue::Int(1),
                LeafValue::Int(2),
                LeafValue::Int(3),
            ])),
            Ok("#[1, 2, 3]".to_string())
        );
    }

    #[test]
    fn test_serialize_float_array() {
        assert_eq!(
            serialize_val(LeafValue::Array(vec![
                LeafValue::Float(1.5),
                LeafValue::Float(2.0),
            ])),
            Ok("%[1.5, 2]".to_string())
        );
    }

    #[test]
    fn test_serialize_string_array() {
        assert_eq!(
            serialize_val(LeafValue::Array(vec![
                LeafValue::Str("a".to_string()),
                LeafValue::Str("b".to_string()),
            ])),
            Ok("[\"a\", \"b\"]".to_string())
        );
    }

    #[test]
    fn test_serialize_id_array() {
        assert_eq!(
            serialize_val(LeafValue::Array(vec![
                LeafValue::Id("id1".to_string(), "label one".to_string()),
                LeafValue::Id("id2".to_string(), "label two".to_string()),
            ])),
            Ok("*[id1:\"label one\", id2:\"label two\"]".to_string())
        );
    }

    #[test]
    fn test_serialize_date_array() {
        assert_eq!(
            serialize_val(LeafValue::Array(vec![
                LeafValue::Date("2026-06-20".to_string()),
                LeafValue::Date("2026-06-21".to_string()),
            ])),
            Ok("@[2026-06-20, 2026-06-21]".to_string())
        );
    }

    #[test]
    fn test_serialize_datetime_array() {
        assert_eq!(
            serialize_val(LeafValue::Array(vec![
                LeafValue::DateTime("2026-06-20T09:00:00Z".to_string()),
                LeafValue::DateTime("2026-06-20T10:00:00Z".to_string()),
            ])),
            Ok("&[2026-06-20T09:00:00Z, 2026-06-20T10:00:00Z]".to_string())
        );
    }

    #[test]
    fn test_serialize_empty_array() {
        assert_eq!(
            serialize_val(LeafValue::Array(vec![])),
            Ok("[]".to_string())
        );
    }

    #[test]
    fn test_serialize_single_element_array() {
        assert_eq!(
            serialize_val(LeafValue::Array(vec![LeafValue::Int(42)])),
            Ok("#[42]".to_string())
        );
    }
}
