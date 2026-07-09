use std::collections::HashMap;

#[derive(Default)]
#[derive(Debug)]
pub struct Eri {
    pub schema: String,
    pub version: String,
    pub content: HashMap<String, Value>,
    pub body: Option<String>
}

#[derive(Debug)]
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
