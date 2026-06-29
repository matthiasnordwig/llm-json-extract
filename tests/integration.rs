use llm_json_extract::{extract, extract_items, extract_key_value_objects};
use serde::Deserialize;

const DEEPSEEK_OUTPUT: &str = r#"<think>
We need to return a JSON object with the user's name and age.
Let's construct it carefully.
</think>
```json
{
  "name": "John Doe",
  "age": 30
}
```
Hope this helps!
"#;

const TRUNCATED_OUTPUT: &str = r#"
Here is the data:
{
    "name": "Alice",
    "role": "Admin",
    "loc
"#;

#[derive(Deserialize, Debug, PartialEq)]
struct User {
    name: String,
    age: Option<u32>,
}

#[test]
fn test_deepseek_full_pipeline() {
    let val = extract(DEEPSEEK_OUTPUT).expect("Should extract valid JSON");
    assert_eq!(val["name"], "John Doe");
    assert_eq!(val["age"], 30);
}

#[test]
fn test_truncated_regex_fallback() {
    // Normal extraction fails because it's truncated
    let res = extract(TRUNCATED_OUTPUT);
    assert!(res.is_err());

    // But regex fallback rescues the valid key-value pairs
    let rescued = extract_key_value_objects(TRUNCATED_OUTPUT);
    assert_eq!(rescued.len(), 1);
    assert_eq!(rescued[0].get("name").unwrap(), "Alice");
    assert_eq!(rescued[0].get("role").unwrap(), "Admin");
}

#[test]
fn test_ollama_array_fallback() {
    let output = r#"
    [
        {"name": "Bob", "age": 25},
        {"name": "Charlie", "age": 40}
    ]
    "#;

    let users: Vec<User> = extract_items(output).unwrap();
    assert_eq!(users.len(), 2);
    assert_eq!(users[0].name, "Bob");
    assert_eq!(users[1].name, "Charlie");
}
