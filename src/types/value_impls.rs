use std::collections::HashMap;

use anyhow::anyhow;
use chrono::{DateTime, NaiveDate, Utc};

use crate::{Value, types::IdPair};

pub trait AsValue: Sized {
    fn into_value(self) -> Option<Value>;
    fn from_value(v: &Value) -> anyhow::Result<Self>;
    fn missing(key: &str) -> anyhow::Result<Self> {
        Err(anyhow::anyhow!("Missing field: {key}"))
    }
}

pub fn get<T: AsValue>(m: &HashMap<String, Value>, key: &str) -> anyhow::Result<T> {
    match m.get(key) {
        Some(v) => T::from_value(v),
        None => T::missing(key),
    }
}

pub fn put<T: AsValue>(m: &mut HashMap<String, Value>, key: &str, val: T) {
    if let Some(v) = val.into_value() {
        m.insert(key.to_string(), v);
    }
}

impl<T: AsValue> AsValue for Option<T> {
    fn into_value(self) -> Option<Value> {
        self.and_then(T::into_value)
    }
    fn from_value(v: &Value) -> anyhow::Result<Self> {
        match v {
            Value::Null => Ok(None),
            _ => T::from_value(v).map(Some),
        }
    }
    fn missing(_: &str) -> anyhow::Result<Self> {
        Ok(None)
    }
}

impl AsValue for String {
    fn into_value(self) -> Option<Value> {
        Some(Value::Str(self))
    }
    fn from_value(v: &Value) -> anyhow::Result<Self> {
        Ok(v.as_str().ok_or_else(|| anyhow!("Expected a String"))?.to_string())
    }
}

impl AsValue for i64 {
    fn into_value(self) -> Option<Value> {
        Some(Value::Int(self))
    }
    fn from_value(v: &Value) -> anyhow::Result<Self> {
        Ok(v.as_int().ok_or_else(|| anyhow!("Expected an Integer"))?)
    }
}

impl AsValue for f64 {
    fn into_value(self) -> Option<Value> {
        Some(Value::Float(self))
    }
    fn from_value(v: &Value) -> anyhow::Result<Self> {
        Ok(v.as_float().ok_or_else(|| anyhow!("Expected a Float"))?)
    }
}

impl AsValue for bool {
    fn into_value(self) -> Option<Value> {
        Some(Value::Bool(self))
    }
    fn from_value(v: &Value) -> anyhow::Result<Self> {
        Ok(v.as_bool().ok_or_else(|| anyhow!("Expected a Bool"))?)
    }
}

impl AsValue for IdPair {
    fn into_value(self) -> Option<Value> {
        Some(Value::Id(self.id, self.name))
    }
    fn from_value(v: &Value) -> anyhow::Result<Self> {
        Ok(v.as_id_pair().ok_or_else(|| anyhow!("Expected an Id Pair"))?)
    }
}

impl AsValue for NaiveDate {
    fn into_value(self) -> Option<Value> {
        Some(Value::Date(self.to_string()))
    }
    fn from_value(v: &Value) -> anyhow::Result<Self> {
        let s = v.as_date_str().ok_or_else(|| anyhow!("Expected a Date"))?;
        Ok(s.parse::<NaiveDate>()?)
    }
}

impl AsValue for DateTime<Utc> {
    fn into_value(self) -> Option<Value> {
        Some(Value::DateTime(self.to_rfc3339()))
    }
    fn from_value(v: &Value) -> anyhow::Result<Self> {
        Ok(DateTime::parse_from_rfc3339(v.as_date_str().ok_or_else(|| anyhow!("Expected a DateTime"))?)?.with_timezone(&Utc))
    }
}

impl<T: AsValue> AsValue for Vec<T> {
    fn into_value(self) -> Option<Value> {
        Some(Value::Array(
            self.into_iter().filter_map(T::into_value).collect(),
        ))
    }

    fn from_value(v: &Value) -> anyhow::Result<Self> {
        v.as_array()
            .ok_or_else(|| anyhow!("Expected an array"))?
            .iter()
            .map(T::from_value)
            .collect()
    }

    fn missing(_: &str) -> anyhow::Result<Self> {
        Ok(vec![])
    }
}

#[cfg(test)]
mod tests {
    use crate::types::IdPair;

    use super::*;
    use chrono::{DateTime, NaiveDate, TimeZone, Utc};
    use std::collections::HashMap;
    use std::fmt::Debug;

    fn round_trip<T: AsValue + Clone + PartialEq + Debug>(input: T, expected: Value) {
        let v = input.clone().into_value().unwrap();
        assert_eq!(v, expected);
        assert_eq!(T::from_value(&v).unwrap(), input);
    }

    fn rejects<T: AsValue>(v: Value) {
        assert!(T::from_value(&v).is_err());
    }

    fn s(v: &str) -> String {
        v.to_string()
    }

    fn pair() -> IdPair {
        IdPair { id: s("01"), name: s("work") }
    }

    #[test]
    fn string() {
        round_trip(s("hello"), Value::Str(s("hello")));
        rejects::<String>(Value::Int(1));
        assert!(String::missing("name").is_err());
    }

    #[test]
    fn int() {
        round_trip(-42i64, Value::Int(-42));
        rejects::<i64>(Value::Str(s("42")));
    }

    #[test]
    fn float() {
        round_trip(1.5f64, Value::Float(1.5));
        rejects::<f64>(Value::Str(s("1.5")));
    }

    #[test]
    fn boolean() {
        round_trip(true, Value::Bool(true));
        round_trip(false, Value::Bool(false));
        rejects::<bool>(Value::Str(s("true")));
    }

    #[test]
    fn date() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        round_trip(d, Value::Date(s("2026-12-31")));
        rejects::<NaiveDate>(Value::Date(s("not a date")));
        rejects::<NaiveDate>(Value::Int(1));
    }

    #[test]
    fn datetime() {
        let d = Utc.with_ymd_and_hms(2026, 12, 31, 10, 0, 0).unwrap();
        round_trip(d, Value::DateTime(d.to_rfc3339()));
        rejects::<DateTime<Utc>>(Value::DateTime(s("not a date")));
        rejects::<DateTime<Utc>>(Value::Int(1));
    }

    #[test]
    fn datetime_converts_offset_to_utc() {
        let v = Value::DateTime(s("2026-12-31T12:00:00+02:00"));
        let expected = Utc.with_ymd_and_hms(2026, 12, 31, 10, 0, 0).unwrap();
        assert_eq!(DateTime::<Utc>::from_value(&v).unwrap(), expected);
    }

    #[test]
    fn id_pair() {
        round_trip(pair(), Value::Id(s("01"), s("work")));
        rejects::<IdPair>(Value::Str(s("01")));
    }

    #[test]
    fn option() {
        round_trip(Some(s("hi")), Value::Str(s("hi")));
        assert!(None::<String>.into_value().is_none());
        assert_eq!(Option::<String>::from_value(&Value::Null).unwrap(), None);
        assert_eq!(Option::<String>::missing("name").unwrap(), None);
        rejects::<Option<String>>(Value::Int(1));
    }

    #[test]
    fn vec() {
        round_trip(vec![pair()], Value::Array(vec![Value::Id(s("01"), s("work"))]));
        round_trip(Vec::<String>::new(), Value::Array(vec![]));
        assert_eq!(Vec::<String>::missing("tags").unwrap(), Vec::<String>::new());
        rejects::<Vec<String>>(Value::Str(s("a")));
        rejects::<Vec<String>>(Value::Array(vec![Value::Str(s("a")), Value::Int(1)]));
    }

    #[test]
    fn get_and_put() {
        let mut m = HashMap::new();
        put(&mut m, "name", s("eri"));
        put(&mut m, "project", None::<IdPair>);

        assert_eq!(m.len(), 1);
        assert_eq!(get::<String>(&m, "name").unwrap(), "eri");
        assert_eq!(get::<Option<IdPair>>(&m, "project").unwrap(), None);
        assert!(get::<String>(&m, "nope").is_err());
    }
}
