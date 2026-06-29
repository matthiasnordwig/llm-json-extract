/// Strips inline chain-of-thought blocks that some models emit in the message content,
/// such as `<think>...</think>`, `<thought>...</thought>` (gemma), `<thinking>...`,
/// or `<reasoning>...`.
///
/// It uses `rfind` to find the LAST closing tag. This is important because some models
/// emit multiple reasoning blocks. It returns only the content that follows the final
/// closing tag. If no closing tag is found, it returns the content unchanged.
pub fn strip_reasoning(content: &str) -> String {
    // Longest/most-specific first so e.g. </thinking> wins over a stray </think>.
    for tag in ["</thinking>", "</reasoning>", "</thought>", "</think>"] {
        if let Some(pos) = content.rfind(tag) {
            return content[pos + tag.len()..].trim().to_string();
        }
    }
    content.trim().to_string()
}

/// Strips markdown code fences from the beginning and end of the content, if they exist.
/// This does not validate JSON, it merely removes the wrapping ` ```json ` and ` ``` `.
pub fn strip_markdown_fences(content: &str) -> String {
    let mut s = content.trim();
    if s.starts_with("```") {
        if let Some(newline_pos) = s.find('\n') {
            s = &s[newline_pos + 1..];
        } else {
            // It's just a backtick line with nothing else?
            s = "";
        }
    }

    if s.ends_with("```") {
        // Find the last newline before the closing backticks
        if let Some(pos) = s.rfind("\n```") {
            s = &s[..pos];
        } else if s.len() >= 3 {
            s = &s[..s.len() - 3];
        }
    }

    s.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_reasoning_deepseek() {
        let input = "<think>Let's think step by step.\n1. ...\n</think>\n{\"foo\": \"bar\"}";
        assert_eq!(strip_reasoning(input), "{\"foo\": \"bar\"}");
    }

    #[test]
    fn test_strip_reasoning_gemma() {
        let input = "<thought>Thinking...</thought>{\"res\": 42}";
        assert_eq!(strip_reasoning(input), "{\"res\": 42}");
    }

    #[test]
    fn test_strip_reasoning_multiple() {
        let input = "<think>first</think> intermediate text <think>second</think> final output";
        assert_eq!(strip_reasoning(input), "final output");
    }

    #[test]
    fn test_strip_reasoning_no_opening_tag() {
        let input = "some thoughts </think> actual response";
        assert_eq!(strip_reasoning(input), "actual response");
    }

    #[test]
    fn test_strip_reasoning_none() {
        let input = "just a normal response";
        assert_eq!(strip_reasoning(input), "just a normal response");
    }

    #[test]
    fn test_strip_reasoning_empty_after() {
        let input = "<think>hmm</think>";
        assert_eq!(strip_reasoning(input), "");
    }

    #[test]
    fn test_strip_markdown_fences() {
        let input = "```json\n{\"a\": 1}\n```";
        assert_eq!(strip_markdown_fences(input), "{\"a\": 1}");

        let input2 = "```\n{\"b\": 2}\n```";
        assert_eq!(strip_markdown_fences(input2), "{\"b\": 2}");

        let input3 = "```json\n{\"c\": 3}"; // Missing closing fence
                                            // strip_markdown_fences doesn't handle completely broken fences, but it strips the top.
        assert_eq!(strip_markdown_fences(input3), "{\"c\": 3}");
    }
}
