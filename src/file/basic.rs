use super::*;

#[cfg(test)]
mod tests {
    use super::*;


    fn full_sample_text() -> String {
        r#"schema = horologium:event
version = v1
===content===
; This is a sample event for testing the parser
id = "01h2xcejqtozjrnm5p4hxxlzjr"
title = "Standup meeting"
description = "Discuss \"sprint\" progress; align on blockers"
priority = #2
hourly-rate = %15.5
is-billable = !null
date.start = &2026-06-20T09:00:00Z
date.end = &2026-06-20T09:30:00Z
tags = *[tag-01h2xa1:"work", tag-01h2xa2:"recurring", tag-01h2xa3:"team"]
attendee-ids = #[101, 102, 103]
ratings = %[4.5, 3.0, 5.0]
===body===
## Notes

Discussed the **Eridanus** spec finalization.
Action items:
- Lock sigil table
- Start Rust crate

; this line is just markdown text, not a comment, since we're past ===body===
"#.to_string()
    }

    #[test]
    fn test_parse_full_sample() {
        let result = parse(&full_sample_text());
        println!("{:?}", result);
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_sets_schema_and_version() {
        let file = parse(&full_sample_text()).unwrap();
        assert_eq!(file.schema, "horologium:event");
        assert_eq!(file.version, "v1");
    }

    #[test]
    fn test_parse_reassembles_date_object() {
        let file = parse(&full_sample_text()).unwrap();
        let Some(Value::Object(date)) = file.content.get("date") else {
            panic!("Expected date to be an Object");
        };
        assert_eq!(date.len(), 2);
        assert!(date.contains_key("start"));
        assert!(date.contains_key("end"));
    }

    #[test]
    fn test_parse_captures_body() {
        let file = parse(&full_sample_text()).unwrap();
        let Some(body) = file.body else {
            panic!("Expected body to be present");
        };
        assert!(body.contains("## Notes"));
        assert!(body.contains("; this line is just markdown text"));
    }

    #[test]
    fn test_parse_skips_comment_line() {
        let file = parse(&full_sample_text()).unwrap();
        // the comment line shouldn't produce a bogus key
        assert!(!file.content.contains_key(""));
        assert_eq!(file.content.len(), 10); // id, title, description, priority, hourly-rate, is-billable, date, tags, attendee-ids, ratings
    }

    #[test]
    fn test_parse_missing_content_marker_errors() {
        let bad = "schema = a:b\nversion = v1\nno_content_marker_here";
        let result = parse(bad);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_no_body_is_none() {
        let text = "schema = a:b\nversion = v1\n===content===\nkey = \"value\"\n";
        let file = parse(text).unwrap();
        assert_eq!(file.body, None);
    }

    #[test]
    fn test_round_trip_full_sample() {
        let original = parse(&full_sample_text()).unwrap();
        let written = serialize(&original).unwrap();
        let reparsed = parse(&written).unwrap();

        assert_eq!(original.schema, reparsed.schema);
        assert_eq!(original.version, reparsed.version);
        assert_eq!(original.body, reparsed.body);
        assert_eq!(original.content.len(), reparsed.content.len());

        // spot check a few fields survived intact through write -> parse
        assert_eq!(original.content.get("title"), reparsed.content.get("title"));
        assert_eq!(original.content.get("priority"), reparsed.content.get("priority"));
        assert_eq!(original.content.get("date"), reparsed.content.get("date"));
        assert_eq!(original.content.get("tags"), reparsed.content.get("tags"));
    }

    #[test]
    fn test_write_then_parse_twice_is_stable() {
        // write -> parse -> write again should produce identical text,
        // now that ordering is deterministic (alphabetical)
        let original = parse(&full_sample_text()).unwrap();
        let written_once = serialize(&original).unwrap();
        let reparsed = parse(&written_once).unwrap();
        let written_twice = serialize(&reparsed).unwrap();
        assert_eq!(written_once, written_twice);
    }

    #[test]
    fn test_leaf_ancestor_collision_errors() {
        let text = "schema = a:b\nversion = v1\n===content===\ndate = @2026-01-01\ndate.start = @2026-01-02\n";
        let result = parse(text);
        assert!(result.is_err());
    }
}
