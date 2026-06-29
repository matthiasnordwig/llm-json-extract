use llm_json_extract::{extract, extract_with_options, ExtractOptions};

struct Scenario {
    name: &'static str,
    input: &'static str,
}

fn main() {
    let scenarios = vec![
        Scenario {
            name: "1. DeepSeek-R1 (Reasoning block + Markdown fences)",
            input: "<think>\nUser wants JSON. I will wrap it in markdown.\n</think>\n```json\n{\"status\": \"success\", \"code\": 200}\n```",
        },
        Scenario {
            name: "2. Gemma 3 (Alternative reasoning tag + Prose text)",
            input: "<thought>Thinking process...</thought>\nHere is the data you requested:\n{\"user\": \"Alice\", \"role\": \"admin\"}",
        },
        Scenario {
            name: "3. Multiple JSON blocks (Model self-correction)",
            input: "First attempt:\n```json\n{\"draft\": true}\n```\nWait, I made a mistake. Here is the final version:\n```json\n{\"draft\": false, \"final\": true}\n```",
        },
        Scenario {
            name: "4. Missing code fences and wrapped in text",
            input: "I extracted the entities for you. The result is [{\"entity\": \"Rust\"}, {\"entity\": \"Cargo\"}]. Let me know if you need more details.",
        },
        Scenario {
            name: "5. Ollama / Llama 3 (Truncated markdown fence)",
            input: "```json\n{\"key\": \"value\", \"done\": true}",
        },
    ];

    for s in scenarios {
        println!("==================================================================");
        println!("🧪 SCENARIO: {}", s.name);
        println!("------------------------------------------------------------------");
        println!("🔻 FAULTY INPUT:\n{}", s.input.trim());
        println!("------------------------------------------------------------------");
        println!("✅ CORRECTED OUTPUT:");
        match extract(s.input) {
            Ok(val) => {
                let formatted = serde_json::to_string_pretty(&val).unwrap();
                println!("{}", formatted);
            }
            Err(e) => println!("❌ Extraction failed: {}", e),
        }
        println!("\n");
    }

    // Special scenario for regex fallback with parameters
    let broken = Scenario {
        name: "6. COMPLETELY DESTROYED / TRUNCATED JSON (Regex Fallback Rescue)",
        input: "Here is the data:\n{\n  \"name\": \"Bob\",\n  \"role\": \"Admin\",\n  \"description\": \"He is th",
    };
    
    println!("==================================================================");
    println!("🚑 SCENARIO: {}", broken.name);
    println!("------------------------------------------------------------------");
    println!("🔻 FAULTY INPUT:\n{}", broken.input.trim());
    println!("------------------------------------------------------------------");
    
    // First, try standard extraction (will fail loudly)
    println!("Standard extraction (regex fallback disabled):");
    match extract(broken.input) {
        Ok(_) => println!("✅ Extracted (Unexpected!)"),
        Err(e) => println!("❌ Loud Error: {}", e),
    }
    
    // Now, try with Regex Fallback enabled and required parameters
    println!("\nRegex extraction (enabled, requiring 'name' and 'role'):");
    let opts = ExtractOptions {
        strip_reasoning: true,
        regex_fallback: true,
        required_keys: vec!["name".to_string(), "role".to_string()],
    };
    
    match extract_with_options(broken.input, &opts) {
        Ok(val) => {
            println!("✅ RESCUED DATA:");
            let formatted = serde_json::to_string_pretty(&val).unwrap();
            println!("{}", formatted);
        }
        Err(e) => println!("❌ Rescue failed: {}", e),
    }
    
    // What if we require a key that doesn't exist?
    println!("\nRegex extraction (enabled, requiring 'missing_key'):");
    let bad_opts = ExtractOptions {
        strip_reasoning: true,
        regex_fallback: true,
        required_keys: vec!["missing_key".to_string()],
    };
    match extract_with_options(broken.input, &bad_opts) {
        Ok(_) => println!("✅ Extracted (Unexpected!)"),
        Err(e) => println!("❌ Loud Error: {}", e),
    }
    
    println!("==================================================================\n");
}
