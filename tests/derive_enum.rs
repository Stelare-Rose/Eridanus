use constellation_eridanus::{AsValue, Value};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, AsValue)]
enum Event {
    Active { name: String, tags: Vec<String> },
    Inactive { name: Option<String> },
    Paused,
}

fn tagged(tag: &str) -> Value {
    Value::Object(HashMap::from([("enum".to_string(), Value::Str(tag.into()))]))
}

#[test]
fn round_trips() {
    for event in [
        Event::Active { name: "code".into(), tags: vec!["rust".into()] },
        Event::Inactive { name: None },
        Event::Paused,
    ] {
        let v = event.clone().into_value().unwrap();
        assert_eq!(Event::from_value(&v).unwrap(), event);
    }
}

#[test]
fn writes_lowercase_tag() {
    assert_eq!(Event::Paused.into_value(), Some(tagged("paused")));
}

#[test]
fn rejects_bad_input() {
    assert!(Event::from_value(&tagged("nope")).is_err());
    assert!(Event::from_value(&tagged("active")).is_err());
    assert!(Event::from_value(&Value::Object(HashMap::new())).is_err());
    assert!(Event::from_value(&Value::Int(1)).is_err());
}
