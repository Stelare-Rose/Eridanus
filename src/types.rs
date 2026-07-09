use std::collections::HashMap;

#[derive(Default)]
#[derive(Debug)]
pub struct Eri {
    pub schema: String,
    pub version: String,
    pub content: HashMap<String, Value>,
    pub body: Option<String>
}

#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Int(i64),
    Float(f64),
    Date(String),
    DateTime(String),
    Str(String),
    Id(String, String),
    Null,
    Array(Vec<Value>),
    Object(HashMap<String, Value>),
}

pub enum LeafValue {
    Int(i64),
    Float(f64),
    Date(String),
    DateTime(String),
    Str(String),
    Id(String, String),
    Null,
    Array(Vec<LeafValue>),
}

impl TryFrom<Value> for LeafValue {
    type Error = String;
    
    fn try_from(v: Value) -> Result<LeafValue, String> {
        match v {
            Value::Int(n) => Ok(LeafValue::Int(n)),
            Value::Float(f) => Ok(LeafValue::Float(f)),
            Value::Date(s) => Ok(LeafValue::Date(s)),
            Value::DateTime(s) => Ok(LeafValue::DateTime(s)),
            Value::Str(s) => Ok(LeafValue::Str(s)),
            Value::Id(id, label) => Ok(LeafValue::Id(id, label)),
            Value::Null => Ok(LeafValue::Null),
            Value::Array(arr) => {
                // need to convert each element too
                let converted = arr.into_iter()
                    .map(|v| LeafValue::try_from(v))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(LeafValue::Array(converted))
            }
            Value::Object(_) => Err("Cannot convert Object to LeafValue — flatten first".to_string()),
        }
    }
}
