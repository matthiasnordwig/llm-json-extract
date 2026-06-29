/// Extracts a valid JSON string from arbitrary LLM output.
///
/// Prioritized cascade:
/// 1. Last ` ```json ... ``` ` block (`rfind` is used to prefer the final block
///    if the model emits multiple ones, e.g., in a reasoning chain).
/// 2. Last ` ``` ... ``` ` block (if the content inside starts with `{` or `[`).
/// 3. Outermost JSON array `[...]` (validated via `serde_json`).
/// 4. Outermost JSON object `{...}` (iterative brace matching with validation).
/// 5. Fallback: The entire input (trimmed).
pub fn extract_json(content: &str) -> String {
    let s = content.trim();

    // Attempt 1: Last ```json block
    if let Some(start_pos) = s.rfind("```json") {
        let after = &s[start_pos + 7..];
        if let Some(end_pos) = after.find("```") {
            return after[..end_pos].trim().to_string();
        } else {
            return after.trim().to_string();
        }
    }

    // Attempt 2: Last ``` block (if any)
    if let Some(start_pos) = s.rfind("```") {
        let after = &s[start_pos + 3..];
        if let Some(end_pos) = after.find("```") {
            let candidate = after[..end_pos].trim();
            if candidate.starts_with('{') || candidate.starts_with('[') {
                return candidate.to_string();
            }
        }
    }

    // Attempt 3: Try array first, then object
    // 3a: Match outermost valid JSON array
    if let (Some(a), Some(b)) = (s.find('['), s.rfind(']')) {
        if b > a {
            let candidate = &s[a..=b];
            if serde_json::from_str::<serde_json::Value>(candidate).is_ok() {
                return candidate.to_string();
            }
        }
    }

    // 3b: Fallback to matching braces, finding the outermost valid JSON object
    if let (Some(a), Some(b)) = (s.find('{'), s.rfind('}')) {
        if b >= a {
            let mut search_start = a;
            while let Some(idx) = s[search_start..=b].find('{') {
                let current_a = search_start + idx;
                let candidate = &s[current_a..=b];
                if serde_json::from_str::<serde_json::Value>(candidate).is_ok() {
                    return candidate.to_string();
                }
                search_start = current_a + 1;
            }
            return s[a..=b].to_string();
        }
    }

    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_clean() {
        let input = r#"{"key": "value"}"#;
        assert_eq!(extract_json(input), input);
    }

    #[test]
    fn test_extract_json_fence() {
        let input = "Here is the response:\n```json\n{\"key\": \"value\"}\n```\nHope it helps!";
        assert_eq!(extract_json(input), "{\"key\": \"value\"}");
    }

    #[test]
    fn test_extract_generic_fence() {
        let input = "```\n{\"key\": \"value\"}\n```";
        assert_eq!(extract_json(input), "{\"key\": \"value\"}");
    }

    #[test]
    fn test_extract_prose_wrapping() {
        let input = "Here is the data: {\"key\": \"value\"}.";
        assert_eq!(extract_json(input), "{\"key\": \"value\"}");
    }

    #[test]
    fn test_extract_array() {
        let input = "Result: [1, 2, 3] end.";
        assert_eq!(extract_json(input), "[1, 2, 3]");
    }

    #[test]
    fn test_extract_multiple_json_blocks() {
        let input = "```json\n{\"bad\": 1}\n```\nWait, actually:\n```json\n{\"good\": 2}\n```";
        assert_eq!(extract_json(input), "{\"good\": 2}");
    }

    #[test]
    fn test_extract_truncated_fence() {
        let input = "```json\n{\"a\": 1}";
        assert_eq!(extract_json(input), "{\"a\": 1}");
    }

    #[test]
    fn test_extract_with_reasoning() {
        // Reasoning should ideally be stripped BEFORE extract_json, but if not:
        let input = "<think>We need JSON</think>```json\n{\"res\": 42}\n```";
        assert_eq!(extract_json(input), "{\"res\": 42}");
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(extract_json(""), "");
    }

    #[test]
    fn test_no_json() {
        assert_eq!(extract_json("Just prose"), "Just prose");
    }
}
