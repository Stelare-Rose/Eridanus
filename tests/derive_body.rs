use constellation_eridanus::Eri;

#[derive(Debug, Clone, PartialEq, Eri)]
#[eri(schema = "test:tag", version = "v1")]
struct Label {
    title: String,
}

#[test]
fn body_is_optional() {
    let label = Label { title: "hi".into() };
    let eri = Eri::from(label.clone());
    assert_eq!(eri.body, None);
    assert_eq!(Label::try_from(eri).unwrap(), label);
}
