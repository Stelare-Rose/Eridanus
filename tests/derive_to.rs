use constellation_eridanus::{Eri, Value};

#[derive(Eri)]
#[eri(schema = "test:note", version = "v2.0.0")]
struct Note {
    title: String,
    count: i64,
    body: Option<String>,
}

#[test]
fn note_to_eri() {
    let eri = Eri::from(Note { title: "hi".into(), count: 3, body: Some("text".to_string()) });
    assert_eq!(eri.content.get("title"), Some(&Value::Str("hi".into())));
    assert_eq!(eri.content.get("count"), Some(&Value::Int(3)));
    assert!(!eri.content.contains_key("body"));
}
