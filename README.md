# llm-json-extract

[![CI](https://github.com/matthiasnordwig/llm-json-extract/actions/workflows/ci.yml/badge.svg)](https://github.com/matthiasnordwig/llm-json-extract/actions)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-yellow.svg)](LICENSE-MIT)
[![Rust](https://img.shields.io/badge/rust-1.80%2B-orange.svg)](https://www.rust-lang.org)

**Extract valid JSON from messy LLM outputs in Rust.**  
Handles reasoning blocks, markdown fences, truncated payloads, and broken syntax.

> 🌐 **Author: Matthias Nordwig** · [programmiere.de](https://programmiere.de)

---

## 📦 Installation

```bash
cargo add llm-json-extract
```
*Note: All features (including Regex Rescue) are included by default. No optional cargo features required!*

---

## ⚡ Performance

**Designed for low-latency LLM pipelines (< 1 ms typical extraction).**  
Zero allocations where possible. Fast string scanning using `rfind` instead of heavy regex for structural fences.

---

## Why another JSON repair crate?

If you are dealing with local LLMs, reasoning models (like DeepSeek-R1 or Gemma), or just hallucinating APIs, you know that standard JSON parsing often fails.

| Feature | llm_json | llm-json-repair | **llm-json-extract** |
|---|---|---|---|
| Fix broken syntax | ✅ | ✅ | ✅ |
| Strip markdown fences | ❌ | ✅ | ✅ |
| Strip reasoning (`<think>`) | ❌ | ❌ | ✅ |
| Regex fallback for destroyed JSON | ❌ | ❌ | ✅ |
| Multi-shape deser (Object/Array) | ❌ | ❌ | ✅ |
| Battle-tested against 15+ LLMs | ❌ | ❌ | ✅ |

---

## 🤖 Supported Models

This library has been battle-tested against the quirks, reasoning tags, and markdown hallucinations of:

- **DeepSeek** (R1, V3) — *handles `<think>` blocks*
- **Gemma** (2, 3) — *handles `<thought>` blocks*
- **Llama** (3.1, 3.2, 3.3)
- **Mistral / Mixtral**
- **Qwen** (2.5)
- **OpenAI GPT** (o1, o3-mini, GPT-4o)
- **Anthropic Claude** (3.5 Sonnet / Haiku)

---

## ⚙️ How it works

The extraction pipeline runs in 5 configurable steps to salvage your data:

1. **Strip Reasoning:** Removes cognitive blocks like `<think>...</think>` (even if they are unclosed or appear multiple times).
2. **Strip Fences:** Removes standard ````json` markdown wrappers.
3. **Try JSON Parse:** Cascading structural parser that iterates and attempts to extract valid objects/arrays hidden inside surrounding prose text.
4. **Regex Fallback (Optional):** If the JSON is completely truncated mid-generation (e.g., hitting token limits), a parameterized Regex extracts all remaining key-value pairs it can find.
5. **Multi-Shape Deserialization:** Gracefully handles LLMs that hallucinate an `Object` when you asked for an `Array`, or an indexed map `{"0": {...}}`.

---

## Quick Start

```rust
use llm_json_extract::extract;

fn main() {
    let raw = r#"<think>Let me analyze...</think>
```json
{"name": "Rust", "year": 2015}
```"#;

    let value = extract(raw).unwrap();
    assert_eq!(value["name"], "Rust");
}
```

## 📚 Real-World Example

```rust
// Imagine you are using `reqwest` or an SDK to call an LLM
let response = llm_client.generate("Extract the user's name and age into a JSON object.");

// The LLM decides to wrap it in markdown and add some prose:
// "Sure! Here is your JSON:\n```json\n{\"name\": \"Alice\", \"age\": 30}\n```"

// You don't care. You just extract it.
let json = llm_json_extract::extract(&response)?;
println!("User name: {}", json["name"]);
```

## Extracting Typed Data

```rust
use llm_json_extract::extract_typed;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
struct Person {
    name: String,
}

fn main() {
    let output = "The result is {\"name\": \"Alice\"}.";
    let person: Person = extract_typed(output).unwrap();
    assert_eq!(person.name, "Alice");
}
```

## Rescue Destroyed / Truncated JSON

Sometimes an LLM hits its token limit and truncates the JSON mid-generation. The `Regex Fallback` can rescue the fields that were fully generated before the cut-off.

```rust
use llm_json_extract::{extract_with_options, ExtractOptions};

fn main() {
    // Missing closing braces and cut off mid-string!
    let broken_json = r#"
    <think>Generating profile...</think>
    {
      "name": "Alice",
      "age": 30,
      "locati
    "#;

    let opts = ExtractOptions {
        regex_fallback: true, // Turn on Regex Rescue
        required_keys: vec!["name".to_string()], // We only accept it if we at least got the name
        ..Default::default()
    };

    let rescued = extract_with_options(broken_json, &opts).unwrap();
    
    // It works! The parsed array will contain {"name": "Alice", "age": 30}
    println!("{}", rescued);
}
```

---

## License

Dual-licensed under MIT or Apache-2.0. © Matthias Nordwig

---

## Contact & Feedback

If you have any questions, feature requests, or just want to say hi, feel free to open an issue or reach out via my website:

- 🌐 [programmiere.de](https://programmiere.de)
- 🐙 [GitHub Issues](https://github.com/matthiasnordwig/llm-json-extract/issues)

---

## Support the Project

If this tool saved you time and you'd like to support its development, you can [buy me a coffee via PayPal](https://www.paypal.me/MatthiasNordwig). ☕
