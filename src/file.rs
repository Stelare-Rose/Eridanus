use std::collections::HashMap;
use crate::lines::serialize_line;
use crate::parse_line;
use crate::types::*;

pub fn parse(content: &str) -> Result<Eri, String> {
    let mut out: Eri = Eri::default();
    let Some((envelope_text, rest)) = content.split_once("===content===") else {
        return Err("Missing ===content=== marker".to_string());
    };

    let (content_text, body) = match rest.split_once("===body===") {
        Some((content_part, body_part)) => (content_part, Some(body_part.trim().to_string())),
        None => (rest, None),
    };

    let envelope_sec = envelope_text.trim();
    let content_sec = content_text.trim();
    out.body = body;

    for line in envelope_sec.lines(){
        let (key, value) = parse_envelope(line)?;
        match key.as_str(){
            "schema" => {
                out.schema = value;
            }
            "version" => {
                out.version = value;
            }
            _ => {
                return Err("Invalid Value in Envelope".to_string());
            }
        }       
    }

    let content_map: HashMap<String, Value> = content_sec
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with(';'))
        .map(|l| parse_line(l))
        .collect::<Result<HashMap<_, _>, _>>()?;

    let content: HashMap<String, Value> = convert_objects(content_map)?;

    out.content = content;

    return Ok(out);
}

pub fn serialize(content: &Eri) -> Result<String, String> {
    let mut output = String::new();

    output.push_str(&format!("schema = {}\n", content.schema));
    output.push_str(&format!("version = {}\n", content.version));
    output.push_str("===content===\n");

    let mut entries: Vec<(&String, &Value)> = content.content.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    for (key, value) in entries {
        match value {
            Value::Object(_) => {
                let mut flat: Vec<(String, Value)> = Vec::new();
                flatten(&key, value.clone(), &mut flat);
                flat.sort_by(|a, b| a.0.cmp(&b.0));
                for (fkey, fval) in flat {
                    output.push_str(&serialize_line(fkey, fval)?);
                    output.push('\n');
                }
            }
            _ => {
                output.push_str(&serialize_line(key.to_string(), value.clone())?);
                output.push('\n');
            }
        }
    }

    if let Some(body) = &content.body{
        output.push_str("===body===\n");
        output.push_str(&body);
    }
    Ok(output)
}

fn flatten(prefix: &str, value: Value, output: &mut Vec<(String, Value)>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                let full_key = format!("{}.{}", prefix, k);
                flatten(&full_key, v, output);
            }
        }
        other => {
            output.push((prefix.to_string(), other));
        }
    }
}

fn convert_objects(content: HashMap<String, Value>) -> Result<HashMap<String, Value>, String>{
    let mut out: HashMap<String, Value> = HashMap::new();
    for (key, value) in content {
        let parts: Vec<&str> = key.split('.').collect();
        if parts.len() == 1 {
            if out.contains_key(&key) {
                return Err("Leaf Key used in Object Key".to_string());
            } else {
                out.insert(key, value);
            }
        } else {
            let mut curr: &mut HashMap<String, Value> = &mut out;
            for part in &parts[..parts.len() - 1] {
                let entry = out.entry(part.to_string()).or_insert_with(|| Value::Object(HashMap::new()));
                let Value::Object(inner_map) = entry else {
                    return Err("Key is both a Leaf and a Object".to_string());
                };

                curr = inner_map;
            }

            let leaf = parts.last().expect("Split always outputs at least 1 part, and if it's exactly 1 part it'll go to the other if branch").to_string();

            if curr.contains_key(&leaf) {
                return Err("Duplicate Leaf Key".to_string());
            } else {
                curr.insert(leaf, value);
            }
        }
    }
    return Ok(out);
}

fn parse_envelope(content: &str) -> Result<(String, String), String> {
    let Some((key, value)) = content.split_once('=') else {
        return Err("Missing '=' in line".to_string());
    };
    let key = key.trim().to_lowercase();
    let value = value.trim();
    Ok((key, value.to_string()))
}

mod basic;
