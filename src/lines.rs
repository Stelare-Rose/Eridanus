use crate::Value;
use crate::parse_val;

pub fn parse_line(line: &str) -> Result<(String, Value), String> {
    let Some((key, value)) = line.split_once('=') else {
        return Err("Missing '=' in line".to_string());
    };
    let key = key.trim().to_lowercase();
    let value = parse_val(value.trim())?;
    Ok((key, value))
}

mod basic;
