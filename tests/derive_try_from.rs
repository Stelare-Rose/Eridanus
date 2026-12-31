use constellation_eridanus::{Eri, Value};

#[derive(Debug, Clone, PartialEq, Eri)]
#[eri(schema = "test:note", version = "v2.0.0")]
struct Note {
    title: String,
    subtitle: Option<String>,
    body: Option<String>,
}

fn note() -> Note {
    Note { title: "hi".into(), subtitle: None, body: Some("text".into()) }
}

#[test]
fn round_trip() {
    assert_eq!(Note::try_from(Eri::from(note())).unwrap(), note());
}

#[test]
fn missing_required_field_fails() {
    let mut eri = Eri::from(note());
    eri.content.remove("title");
    assert!(Note::try_from(eri).is_err());
}

#[test]
fn wrong_type_fails() {
    let mut eri = Eri::from(note());
    eri.content.insert("title".into(), Value::Int(1));
    assert!(Note::try_from(eri).is_err());
}
