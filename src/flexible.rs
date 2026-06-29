use crate::error::ExtractionError;
use crate::extract::extract_json;
use crate::repair::extract_key_value_objects;
use crate::strip::strip_reasoning;
use serde::de::DeserializeOwned;

/// Options for the extraction pipeline.
pub struct ExtractOptions {
    /// Whether to strip reasoning blocks (`<think>`, etc.) before searching for JSON.
    pub strip_reasoning: bool,
    /// Whether to use the regex fallback if standard extraction fails.
    pub regex_fallback: bool,
    /// If regex fallback is enabled, only return objects containing ALL of these keys.
    /// If empty, returns whatever key-value pairs are found.
    pub required_keys: Vec<String>,
}

impl Default for ExtractOptions {
    fn default() -> Self {
        Self {
            strip_reasoning: true,
            regex_fallback: false,
            required_keys: Vec::new(),
        }
    }
}

fn rescue_with_regex(raw: &str, required_keys: &[String]) -> Result<serde_json::Value, ExtractionError> {
    let rescued = extract_key_value_objects(raw);
    if rescued.is_empty() {
        return Err(ExtractionError::RegexFallbackFailed("No usable key-value pairs found".to_string()));
    }
    
    let filtered: Vec<_> = if required_keys.is_empty() {
        rescued
    } else {
        rescued.into_iter().filter(|obj| {
            required_keys.iter().all(|k| obj.contains_key(k))
        }).collect()
    };
    
    if filtered.is_empty() {
        return Err(ExtractionError::RegexFallbackFailed(format!("Found objects, but none contained all required keys: {:?}", required_keys)));
    }
    
    let mut array = Vec::new();
    for map in filtered {
        let mut obj = serde_json::Map::new();
        for (k, v) in map {
            obj.insert(k, serde_json::Value::String(v));
        }
        array.push(serde_json::Value::Object(obj));
    }
    
    Ok(serde_json::Value::Array(array))
}

/// Applies the extraction pipeline and parses the result into a `serde_json::Value`.
pub fn extract_with_options(
    raw: &str,
    opts: &ExtractOptions,
) -> Result<serde_json::Value, ExtractionError> {
    let stripped = if opts.strip_reasoning {
        strip_reasoning(raw)
    } else {
        raw.to_string()
    };

    let json_str = extract_json(&stripped);
    if json_str.is_empty() {
        if opts.regex_fallback {
            return rescue_with_regex(raw, &opts.required_keys);
        }
        return Err(ExtractionError::NoJsonFound);
    }

    match serde_json::from_str(&json_str) {
        Ok(v) => Ok(v),
        Err(e) => {
            if opts.regex_fallback {
                rescue_with_regex(raw, &opts.required_keys)
            } else {
                Err(ExtractionError::ParseError(e))
            }
        }
    }
}

/// Extracts a dynamic `serde_json::Value` using default options.
pub fn extract(raw: &str) -> Result<serde_json::Value, ExtractionError> {
    extract_with_options(raw, &ExtractOptions::default())
}

/// Extracts and strongly types the JSON into `T`.
pub fn extract_typed<T: DeserializeOwned>(raw: &str) -> Result<T, ExtractionError> {
    let stripped = strip_reasoning(raw);
    let json_str = extract_json(&stripped);

    if json_str.is_empty() {
        return Err(ExtractionError::NoJsonFound);
    }

    serde_json::from_str(&json_str).map_err(ExtractionError::ParseError)
}

/// Flexible multi-shape extractor specifically designed for lists of items.
/// LLMs frequently hallucinate the shape of arrays. This function attempts to extract a `Vec<T>` from:
/// 1. A JSON array `[...]`
/// 2. A single JSON object `{...}` (returns a Vec with 1 element)
/// 3. An indexed map `{"0": {...}, "1": {...}}`
pub fn extract_items<T: DeserializeOwned>(raw: &str) -> Result<Vec<T>, ExtractionError> {
    let value = extract(raw)?;

    // Shape 1: Standard Array
    if let Some(arr) = value.as_array() {
        let mut results = Vec::new();
        for item in arr {
            if let Ok(parsed) = serde_json::from_value::<T>(item.clone()) {
                results.push(parsed);
            }
        }
        return Ok(results);
    }

    // Shape 2 & 3: Object
    if let Some(obj) = value.as_object() {
        // Try parsing the whole object as a single item first
        if let Ok(single) = serde_json::from_value::<T>(value.clone()) {
            return Ok(vec![single]);
        }

        // Otherwise, treat it as a map of items
        let mut results = Vec::new();
        for (_, item) in obj {
            if let Ok(parsed) = serde_json::from_value::<T>(item.clone()) {
                results.push(parsed);
            }
        }
        return Ok(results);
    }

    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize, Debug, PartialEq)]
    struct Person {
        name: String,
    }

    #[test]
    fn test_extract_typed() {
        let input = "<think>Hmm</think>```json\n{\"name\": \"Alice\"}\n```";
        let res: Person = extract_typed(input).unwrap();
        assert_eq!(res.name, "Alice");
    }

    #[test]
    fn test_extract_items_array() {
        let input = r#"[{"name": "Alice"}, {"name": "Bob"}]"#;
        let res: Vec<Person> = extract_items(input).unwrap();
        assert_eq!(res.len(), 2);
    }

    #[test]
    fn test_extract_items_single_object() {
        let input = r#"{"name": "Alice"}"#;
        let res: Vec<Person> = extract_items(input).unwrap();
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].name, "Alice");
    }

    #[test]
    fn test_extract_items_indexed_map() {
        let input = r#"{"0": {"name": "Alice"}, "result2": {"name": "Bob"}}"#;
        let res: Vec<Person> = extract_items(input).unwrap();
        assert_eq!(res.len(), 2);
    }
}
