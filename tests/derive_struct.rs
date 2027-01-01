use constellation_eridanus::AsValue;

#[derive(Debug, Clone, PartialEq, AsValue)]
struct Point {
    x: i64,
    label: Option<String>,
}

#[test]
fn round_trips() {
    for label in [None, Some("home".to_string())] {
        let p = Point { x: 3, label };
        let v = p.clone().into_value().unwrap();
        assert_eq!(Point::from_value(&v).unwrap(), p);
    }
}
