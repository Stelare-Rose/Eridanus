use constellation_eridanus::Eri;

#[derive(Debug, Eri)]
#[eri(schema = "test:note", version = "v2.0.0")]
struct Note {
    title: String,
    body: Option<String>,
}

fn eri() -> Eri {
    Eri::from(Note { title: "hi".into(), body: None })
}

#[test]
fn writes_schema_and_version() {
    assert_eq!(eri().schema, "test:note");
    assert_eq!(eri().version, "v2.0.0");
}

#[test]
fn accepts_own_schema() {
    assert_eq!(Note::try_from(eri()).unwrap().title, "hi");
}

#[test]
fn rejects_other_schema() {
    let mut e = eri();
    e.schema = "test:other".into();
    assert!(Note::try_from(e).is_err());
}
