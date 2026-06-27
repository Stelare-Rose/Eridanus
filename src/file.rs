use std::collections::HashMap;

use crate::value::*;
use crate::lines::*;

#[derive(Default)]
#[derive(Debug)]
pub struct EriFile {
    schema: String,
    version: String,
    content: HashMap<String, Value>,
    body: Option<String>
}

pub fn parse(content: &str) -> Result<EriFile, String> {
    let mut out: EriFile = EriFile::default();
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_parse_file() {
        let content = fs::read_to_string("tests/sample-event.eri")
            .expect("Could not read test file");
        let result = parse(&content);
        println!("{:?}", result);
        assert!(result.is_ok());
    }
}
