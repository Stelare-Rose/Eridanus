use std::collections::HashMap;

pub mod value_impls;

use anyhow::bail;
use serde::{Deserialize, Serialize};

#[derive(Default)]
#[derive(Debug)]
pub struct Eri {
    pub schema: String,
    pub version: String,
    pub content: HashMap<String, Value>,
    pub body: Option<String>
}

#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IdPair {
    pub id: String,
    pub name: String
}

#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Int(i64),
    Float(f64),
    Date(String),
    DateTime(String),
    Str(String),
    Id(String, String),
    Bool(bool),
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
    Bool(bool),
    Null,
    Array(Vec<LeafValue>),
}

impl TryFrom<Value> for LeafValue {
    type Error = anyhow::Error;
    
    fn try_from(v: Value) -> anyhow::Result<LeafValue> {
        match v {
            Value::Int(n) => Ok(LeafValue::Int(n)),
            Value::Float(f) => Ok(LeafValue::Float(f)),
            Value::Date(s) => Ok(LeafValue::Date(s)),
            Value::DateTime(s) => Ok(LeafValue::DateTime(s)),
            Value::Str(s) => Ok(LeafValue::Str(s)),
            Value::Id(id, label) => Ok(LeafValue::Id(id, label)),
            Value::Bool(b) => Ok(LeafValue::Bool(b)),
            Value::Null => Ok(LeafValue::Null),
            Value::Array(arr) => {
                // need to convert each element too
                let converted = arr.into_iter()
                    .map(|v| LeafValue::try_from(v))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(LeafValue::Array(converted))
            }
            Value::Object(_) => bail!("Cannot convert Object to LeafValue — flatten first"),
        }
    }
}

impl Value {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s.as_str()),
            _ => None
        }
    }
    pub fn as_date_str(&self) -> Option<&str> {
        match self {
            Value::DateTime(s) | Value::Date(s) => Some(s.as_str()),
            _ => None,
        }
    }
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_float(&self) -> Option<f64> {
        match self {
            Value::Float(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool>{
        match self {
            Value::Bool(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_id_pair(&self) -> Option<IdPair>{
        match self {
            Value::Id(a, b) => Some(IdPair { id: a.to_string(), name: b.to_string() }),
            _ => None,
        }
    }
    pub fn as_id_tuple(&self) -> Option<(&str, &str)> {
        match self {
            Value::Id(a, b) => Some((a, b)),
            _ => None,
        }
    }
    pub fn as_id_ref(&self) -> Option<&str> {
        match self {
            Value::Id(a, _) => Some(a),
            _ => None,
        }
    }
    pub fn as_array(&self) -> Option<&Vec<Value>> {
        match self {
            Value::Array(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_object(&self) -> Option<&HashMap<String, Value>> {
        match self {
            Value::Object(m) => Some(m),
            _ => None,
        }
    }
}
