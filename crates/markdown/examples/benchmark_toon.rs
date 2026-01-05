//! Benchmark TOON.md with DX Markdown compiler
//!
//! Run with: cargo run -p dx-markdown --example benchmark_toon

use dx_markdown::{compiler::DxMarkdown, types::CompilerConfig};
use std::fs;

fn main() {
    println!("=== DX Markdown Benchmark: TOON.md ===\n");

    // Read TOON.md
    let content = fs::read_to_string("TOON.md")
        .expect("Failed to read TOON.md");

    println!("Input: TOON.md");
    println!("Size: {} bytes ({:.1} KB)\n", content.len(), content.len() as f64 / 1024.0);

    // Create compiler with default config (safe 27% savings)
    let config = CompilerConfig::default();
    let compiler = DxMarkdown::new(config)
        .expect("Failed to create compiler");

    // Compile
    let result = compiler.compile(&content)
        .expect("Compilation failed");

    // Save output to DX_MARKDOWN.md
    fs::write("DX_MARKDOWN.md", &result.output)
        .expect("Failed to write DX_MARKDOWN.md");

    // Print results
    println!("=== Results ===\n");
    println!("Tokens before: {}", result.tokens_before);
    println!("Tokens after:  {}", result.tokens_after);
    println!("Tokens saved:  {}", result.tokens_before - result.tokens_after);
    println!("Savings:       {:.1}%", result.savings_percent());
    println!("\nOutput saved to: DX_MARKDOWN.md");
}
