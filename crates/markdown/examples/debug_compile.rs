//! Debug compilation to trace what's happening
//!
//! Run with: cargo run -p dx-markdown --example debug_compile

use dx_markdown::{compiler::DxMarkdown, types::CompilerConfig};

fn main() {
    let input = r#"![TOON logo](./.github/og.png)

# Token-Oriented Object Notation (TOON)

[![CI](https://github.com/toon-format/toon/actions/workflows/ci.yml/badge.svg)](https://github.com/toon-format/toon/actions)

**Token-Oriented Object Notation** is a compact format.

## Key Features

- 📊 **Token-Efficient:** TOON reaches 74% accuracy.
- 🔁 **JSON Data Model:** Encodes the same objects.
"#;

    println!("=== Input ===");
    println!("{}", input);
    println!("\n=== Output ===");

    let config = CompilerConfig::default();
    let compiler = DxMarkdown::new(config).expect("Failed to create compiler");
    let result = compiler.compile(input).expect("Compilation failed");

    println!("{}", result.output);
    println!("\n=== Stats ===");
    println!("Tokens before: {}", result.tokens_before);
    println!("Tokens after: {}", result.tokens_after);
    println!("Savings: {:.1}%", result.savings_percent());
}
