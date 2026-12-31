use anyhow::bail;

use crate::Value;
use crate::parse_val;
use crate::serialize_val;
use crate::types::LeafValue;

pub fn parse_line(line: &str) -> anyhow::Result<(String, Value)> {
    let Some((key, value)) = line.split_once('=') else {
        bail!("Missing '=' in line");
    };
    let key = key.trim().to_lowercase();
    let value = parse_val(value.trim())?;
    Ok((key, value))
}

pub fn serialize_line(key: String, value: Value) -> anyhow::Result<String> {
    let leaf = LeafValue::try_from(value)?;
    let right = serialize_val(leaf)?;

    Ok(format!("{} = {}", key, right))
}

mod parse;
mod serialize;
