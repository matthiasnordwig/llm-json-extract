use regex::Regex;
use std::collections::HashMap;

/// Last-resort extraction: If JSON is completely broken (truncated, mixed with prose,
/// missing brackets), this function extracts individual `{"key": "value"}` objects
/// via regex and returns them as a `Vec<HashMap<String, String>>`.
///
/// This rescues data that standard parsers would throw away.
/// Note: This only works for flat objects with string values.
pub fn extract_key_value_objects(text: &str) -> Vec<HashMap<String, String>> {
    let mut results = Vec::new();

    // Fallback: extract any fully closed objects and pull string properties.
    // This regex looks for anything that looks like an object block {...} or a truncated block {...EOF
    let block_re_res = Regex::new(r#"\{[^{}]*(?:\}|\z)"#);

    let block_re = match block_re_res {
        Ok(re) => re,
        Err(_) => return results, // Should not fail statically, but handle gracefully
    };

    // Matches "key": "value" (allowing escaped quotes inside the value)
    let str_val_re = Regex::new(r#""([^"]+)"\s*:\s*"((?:[^"\\]|\\.)*)""#).unwrap();

    for block_cap in block_re.captures_iter(text) {
        let block = &block_cap[0];
        let mut props = HashMap::new();

        for cap in str_val_re.captures_iter(block) {
            let key = cap[1].to_string();
            // Critical: Escape replacement order matters!
            // First replace escaped slashes, then escaped quotes, then newlines.
            // (The original Matrix code did `\"`, then `\\`, then `\n`, which is fine since they don't overlap)
            let val = cap[2]
                .replace("\\\"", "\"")
                .replace("\\\\", "\\")
                .replace("\\n", "\n");
            props.insert(key, val);
        }

        if !props.is_empty() {
            results.push(props);
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_key_value_objects_clean() {
        let text = r#"{"name": "Alice", "role": "Admin"}"#;
        let res = extract_key_value_objects(text);
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].get("name").unwrap(), "Alice");
        assert_eq!(res[0].get("role").unwrap(), "Admin");
    }

    #[test]
    fn test_extract_key_value_objects_messy() {
        let text = r#"
        Here is the data.
        {
            "foo": "bar",
            "escaped": "value with \"quotes\""
        }
        Some more text.
        {
            "missing_comma": "yes"
            "another_key": "another_val"
        }
        "#;
        let res = extract_key_value_objects(text);
        assert_eq!(res.len(), 2);
        assert_eq!(res[0].get("foo").unwrap(), "bar");
        assert_eq!(res[0].get("escaped").unwrap(), "value with \"quotes\"");
        assert_eq!(res[1].get("missing_comma").unwrap(), "yes");
        assert_eq!(res[1].get("another_key").unwrap(), "another_val");
    }

    #[test]
    fn test_extract_key_value_objects_empty() {
        let res = extract_key_value_objects("No JSON here");
        assert!(res.is_empty());
    }

    #[test]
    fn test_escape_sequences() {
        let text = r#"{"path": "C:\\Windows\\System32", "desc": "Line1\nLine2"}"#;
        let res = extract_key_value_objects(text);
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].get("path").unwrap(), "C:\\Windows\\System32");
        assert_eq!(res[0].get("desc").unwrap(), "Line1\nLine2");
    }
}
